use anyhow::{Context, Result, anyhow, bail};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_capture::capture::{Context as CaptureContext, GraphicsCaptureApiHandler};
use windows_capture::encoder::{
    AudioSettingsBuilder, ContainerSettingsBuilder, VideoEncoder, VideoSettingsBuilder,
    VideoSettingsSubType,
};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

const FRAME_RATE: u32 = 60;
const BITRATE: u32 = 14_000_000;

#[derive(Clone)]
struct CaptureFlags {
    stop_requested: Arc<AtomicBool>,
    output_path: PathBuf,
    crop_x: u32,
    crop_y: u32,
    width: u32,
    height: u32,
}

pub struct RecordingSession {
    stop_requested: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    worker: Option<JoinHandle<()>>,
    output_path: PathBuf,
}

impl RecordingSession {
    pub fn stop(&self) {
        self.stop_requested.store(true, Ordering::Release);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn output_path(&self) -> &PathBuf {
        &self.output_path
    }

    pub fn finish(&mut self) -> Option<String> {
        if self.is_running() {
            return None;
        }

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }

        self.error.lock().ok().and_then(|mut error| error.take())
    }
}

pub fn start_recording(
    monitor: Monitor,
    crop_x: u32,
    crop_y: u32,
    width: u32,
    height: u32,
    output_path: PathBuf,
) -> Result<RecordingSession> {
    if width < 2 || height < 2 {
        bail!("Choose a recording region at least 2 pixels wide and high");
    }

    let stop_requested = Arc::new(AtomicBool::new(false));
    let running = Arc::new(AtomicBool::new(true));
    let error = Arc::new(Mutex::new(None));

    let flags = CaptureFlags {
        stop_requested: Arc::clone(&stop_requested),
        output_path: output_path.clone(),
        crop_x,
        crop_y,
        width,
        height,
    };

    let settings = Settings::new(
        monitor,
        CursorCaptureSettings::WithCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Exclude,
        MinimumUpdateIntervalSettings::Custom(Duration::from_millis(16)),
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        flags,
    );

    let worker_error = Arc::clone(&error);
    let worker_running = Arc::clone(&running);
    let worker = thread::Builder::new()
        .name("rustyrecords-capture".to_owned())
        .spawn(move || {
            // Let the selection window leave the desktop before the first frame.
            thread::sleep(Duration::from_millis(140));

            if let Err(capture_error) = RegionCapture::start(settings) {
                if let Ok(mut message) = worker_error.lock() {
                    *message = Some(format!("{capture_error:#}"));
                }
            }

            worker_running.store(false, Ordering::Release);
        })
        .context("Could not start the recording thread")?;

    Ok(RecordingSession {
        stop_requested,
        running,
        error,
        worker: Some(worker),
        output_path,
    })
}

struct RegionCapture {
    encoder: Option<VideoEncoder>,
    started: Instant,
    flags: CaptureFlags,
}

impl GraphicsCaptureApiHandler for RegionCapture {
    type Flags = CaptureFlags;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(context: CaptureContext<Self::Flags>) -> Result<Self, Self::Error> {
        let flags = context.flags;
        let video = VideoSettingsBuilder::new(flags.width, flags.height)
            .frame_rate(FRAME_RATE)
            .bitrate(BITRATE)
            .sub_type(VideoSettingsSubType::H264);

        let encoder = VideoEncoder::new(
            video,
            AudioSettingsBuilder::default().disabled(true),
            ContainerSettingsBuilder::default(),
            &flags.output_path,
        )?;

        Ok(Self {
            encoder: Some(encoder),
            started: Instant::now(),
            flags,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame<'_>,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let left = self.flags.crop_x.min(frame.width());
        let top = self.flags.crop_y.min(frame.height());
        let right = left.saturating_add(self.flags.width).min(frame.width());
        let bottom = top.saturating_add(self.flags.height).min(frame.height());

        if right <= left || bottom <= top {
            return Err(anyhow!("The display changed size during recording").into());
        }

        let packed_pixels = {
            let buffer = frame.buffer_crop(left, top, right, bottom)?;
            let mut scratch = Vec::new();
            let source = buffer.as_nopadding_buffer(&mut scratch);
            let row_bytes = buffer.width() as usize * 4;
            let expected = row_bytes * buffer.height() as usize;

            if source.len() < expected {
                return Err(anyhow!("The capture API returned an incomplete frame").into());
            }

            // Media Foundation's raw-buffer path expects bottom-to-top BGRA.
            let mut bottom_up = Vec::with_capacity(expected);
            for row in (0..buffer.height() as usize).rev() {
                let start = row * row_bytes;
                bottom_up.extend_from_slice(&source[start..start + row_bytes]);
            }
            bottom_up
        };

        let timestamp = (self.started.elapsed().as_nanos() / 100) as i64;
        self.encoder
            .as_mut()
            .context("The video encoder is no longer available")?
            .send_frame_buffer(&packed_pixels, timestamp)?;

        if self.flags.stop_requested.load(Ordering::Acquire) {
            if let Some(encoder) = self.encoder.take() {
                encoder.finish()?;
            }
            capture_control.stop();
        }

        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        if let Some(encoder) = self.encoder.take() {
            encoder.finish()?;
        }
        self.flags.stop_requested.store(true, Ordering::Release);
        Ok(())
    }
}
