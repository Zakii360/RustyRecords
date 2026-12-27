use crate::capture::{ScreenCapture, capture_virtual_desktop};
use crate::editor::{self, EditTool};
use crate::geometry::{RectI, snap_point};
use crate::platform::{exclude_app_windows_from_capture, monitor_for_point};
use crate::recorder::{self, RecordingSession};
use crate::storage;
use anyhow::{Context, Result};
use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, pos2, vec2,
};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaptureIntent {
    Screenshot,
    Recording,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Home,
    Preparing(CaptureIntent),
    Selecting(CaptureIntent),
    Editing,
    Recording,
    Finishing,
}

pub struct RustyRecordsApp {
    _hotkey_manager: Option<GlobalHotKeyManager>,
    screenshot_hotkey_id: Option<u32>,
    recording_hotkey_id: Option<u32>,
    hotkey_status: String,
    mode: Mode,
    prepare_receiver: Option<Receiver<Result<ScreenCapture, String>>>,
    screen: Option<ScreenCapture>,
    screen_texture: Option<TextureHandle>,
    selection_start: Option<Pos2>,
    selection_end: Option<Pos2>,
    editor_image: Option<RgbaImage>,
    editor_texture: Option<TextureHandle>,
    editor_tool: EditTool,
    editor_drag_start: Option<Pos2>,
    editor_drag_end: Option<Pos2>,
    editor_undo: Vec<RgbaImage>,
    recording: Option<RecordingSession>,
    recording_started: Option<Instant>,
    toolbar_hovered: bool,
    last_file: Option<PathBuf>,
    status: String,
    dark_mode: bool,
    icons: crate::icons::AnimatedIcons,
    reduce_motion: bool,
}

impl RustyRecordsApp {
    pub fn new(_context: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            _hotkey_manager: None,
            screenshot_hotkey_id: None,
            recording_hotkey_id: None,
            hotkey_status: String::new(),
            mode: Mode::Home,
            prepare_receiver: None,
            screen: None,
            screen_texture: None,
            selection_start: None,
            selection_end: None,
            editor_image: None,
            editor_texture: None,
            editor_tool: EditTool::Pen,
            editor_drag_start: None,
            editor_drag_end: None,
            editor_undo: Vec::new(),
            recording: None,
            recording_started: None,
            toolbar_hovered: false,
            last_file: None,
            status: "Ready".to_owned(),
            dark_mode: true,
            icons: crate::icons::AnimatedIcons::default(),
            reduce_motion: false,
        };

        egui_extras::install_image_loaders(&_context.egui_ctx);
        apply_theme(&_context.egui_ctx, app.dark_mode);

        app.register_hotkeys();
        app
    }

    fn register_hotkeys(&mut self) {
        let manager = match GlobalHotKeyManager::new() {
            Ok(manager) => manager,
            Err(error) => {
                self.hotkey_status = format!("Global shortcuts could not be started: {error}");
                return;
            }
        };

        let screenshot = HotKey::new(None, Code::PrintScreen);
        let recording = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyR);
        let screenshot_id = screenshot.id();
        let recording_id = recording.id();

        match manager.register(screenshot) {
            Ok(()) => {
                self.screenshot_hotkey_id = Some(screenshot_id);
                self.hotkey_status = "Print Screen is ready".to_owned();
            }
            Err(error) => {
                self.hotkey_status = format!(
                    "Print Screen could not be registered. Disable the Windows Snipping Tool shortcut and try again. ({error})"
                );
            }
        }

        match manager.register(recording) {
            Ok(()) => self.recording_hotkey_id = Some(recording_id),
            Err(error) => {
                self.hotkey_status = format!(
                    "{}  Ctrl+Shift+R could not be registered: {error}",
                    self.hotkey_status
                );
            }
        }

        self._hotkey_manager = Some(manager);
    }

    fn poll_hotkeys(&mut self, context: &egui::Context) {
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }

            if Some(event.id) == self.screenshot_hotkey_id {
                if self.mode == Mode::Home {
                    self.begin_selection(context, CaptureIntent::Screenshot);
                }
            } else if Some(event.id) == self.recording_hotkey_id {
                match self.mode {
                    Mode::Home => self.begin_selection(context, CaptureIntent::Recording),
                    Mode::Recording => self.request_stop(context),
                    _ => {}
                }
            }
        }
    }

    fn begin_selection(&mut self, context: &egui::Context, intent: CaptureIntent) {
        if self.mode != Mode::Home {
            return;
        }

        self.mode = Mode::Preparing(intent);
        self.status = "Preparing displays…".to_owned();
        self.selection_start = None;
        self.selection_end = None;
        context.send_viewport_cmd(egui::ViewportCommand::Visible(false));

        let (sender, receiver) = mpsc::sync_channel(1);
        self.prepare_receiver = Some(receiver);
        let repaint_context = context.clone();

        thread::spawn(move || {
            thread::sleep(Duration::from_millis(120));
            let result = capture_virtual_desktop().map_err(|error| format!("{error:#}"));
            let _ = sender.send(result);
            repaint_context.request_repaint();
        });
    }

    fn poll_preparation(&mut self, context: &egui::Context) {
        let Some(receiver) = self.prepare_receiver.as_ref() else {
            return;
        };

        match receiver.try_recv() {
            Ok(Ok(screen)) => {
                self.prepare_receiver = None;
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [
                        screen.image.width() as usize,
                        screen.image.height() as usize,
                    ],
                    screen.image.as_raw(),
                );
                self.screen_texture = Some(context.load_texture(
                    "rustyrecords-desktop",
                    image,
                    TextureOptions::NEAREST,
                ));

                if let Mode::Preparing(intent) = self.mode {
                    self.mode = Mode::Selecting(intent);
                }
                self.screen = Some(screen);
                self.show_selection_viewport(context);
            }
            Ok(Err(error)) => {
                self.prepare_receiver = None;
                self.status = error;
                self.mode = Mode::Home;
                self.restore_home_viewport(context);
            }
            Err(TryRecvError::Disconnected) => {
                self.prepare_receiver = None;
                self.status = "The desktop capture worker stopped unexpectedly".to_owned();
                self.mode = Mode::Home;
                self.restore_home_viewport(context);
            }
            Err(TryRecvError::Empty) => {}
        }
    }

    fn show_selection_viewport(&self, context: &egui::Context) {
        let Some(screen) = self.screen.as_ref() else {
            return;
        };

        let scale = context.pixels_per_point().max(1.0);
        context.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        context.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
        context.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(
            screen.bounds.left as f32 / scale,
            screen.bounds.top as f32 / scale,
        )));
        context.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(
            screen.bounds.width() as f32 / scale,
            screen.bounds.height() as f32 / scale,
        )));
        context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        context.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn restore_home_viewport(&self, context: &egui::Context) {
        context.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
        context.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
        context.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));
        context.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(90.0, 90.0)));
        context.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(720.0, 500.0)));
        context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        context.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn clear_selection(&mut self) {
        self.screen = None;
        self.screen_texture = None;
        self.selection_start = None;
        self.selection_end = None;
    }

    fn cancel_selection(&mut self, context: &egui::Context) {
        self.clear_selection();
        self.mode = Mode::Home;
        self.status = "Selection cancelled".to_owned();
        self.restore_home_viewport(context);
    }

    fn finish_selection(&mut self, context: &egui::Context, overlay_rect: Rect) {
        let (Some(start), Some(end), Some(screen)) = (
            self.selection_start,
            self.selection_end,
            self.screen.as_ref(),
        ) else {
            self.status = "Drag to select the area you want to capture".to_owned();
            return;
        };

        let selected = Rect::from_two_pos(start, end).intersect(overlay_rect);
        if selected.width() < 3.0 || selected.height() < 3.0 {
            self.status = "The selected area was too small".to_owned();
            return;
        }

        let scale_x = screen.image.width() as f32 / overlay_rect.width().max(1.0);
        let scale_y = screen.image.height() as f32 / overlay_rect.height().max(1.0);
        let region = RectI {
            left: screen.bounds.left
                + ((selected.left() - overlay_rect.left()) * scale_x).floor() as i32,
            top: screen.bounds.top
                + ((selected.top() - overlay_rect.top()) * scale_y).floor() as i32,
            right: (screen.bounds.left
                + ((selected.right() - overlay_rect.left()) * scale_x).ceil() as i32)
                .min(screen.bounds.right),
            bottom: (screen.bounds.top
                + ((selected.bottom() - overlay_rect.top()) * scale_y).ceil() as i32)
                .min(screen.bounds.bottom),
        };

        if !region.is_valid() {
            self.status = "The selected area is not valid".to_owned();
            return;
        }

        let intent = match self.mode {
            Mode::Selecting(intent) => intent,
            _ => return,
        };

        match intent {
            CaptureIntent::Screenshot => self.open_editor(context, region),
            CaptureIntent::Recording => self.start_recording(context, region),
        }
    }

    fn open_editor(&mut self, context: &egui::Context, region: RectI) {
        let result = (|| -> Result<(RgbaImage, PathBuf)> {
            let screen = self
                .screen
                .as_ref()
                .context("The desktop image is missing")?;
            let cropped = screen.crop(region)?;
            let path = storage::save_png(&cropped)?;
            Ok((cropped, path))
        })();

        match result {
            Ok((image, path)) => {
                self.last_file = Some(path.clone());
                self.editor_image = Some(image);
                self.editor_undo.clear();
                self.editor_tool = EditTool::Pen;
                self.refresh_editor_texture(context);
                match self.editor_image.as_ref().map(storage::copy_to_clipboard) {
                    Some(Ok(())) => self.status = format!("Saved and copied: {}", path.display()),
                    Some(Err(error)) => {
                        self.status = format!("Saved: {}. Clipboard: {error:#}", path.display());
                    }
                    None => {}
                }
                self.mode = Mode::Editing;
            }
            Err(error) => {
                self.status = format!("Capture failed: {error:#}");
                self.mode = Mode::Home;
                self.restore_home_viewport(context);
            }
        }

        self.clear_selection();
        if self.mode == Mode::Editing {
            self.restore_editor_viewport(context);
        }
    }

    fn restore_editor_viewport(&self, context: &egui::Context) {
        context.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
        context.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));
        context.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(1000.0, 720.0)));
        context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        context.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn refresh_editor_texture(&mut self, context: &egui::Context) {
        let Some(image) = self.editor_image.as_ref() else {
            self.editor_texture = None;
            return;
        };

        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        );
        self.editor_texture =
            Some(context.load_texture("rustyrecords-editor", color_image, TextureOptions::LINEAR));
    }

    fn push_editor_undo(&mut self) {
        if let Some(image) = self.editor_image.as_ref() {
            self.editor_undo.push(image.clone());
            if self.editor_undo.len() > 30 {
                self.editor_undo.remove(0);
            }
        }
    }

    fn start_recording(&mut self, context: &egui::Context, region: RectI) {
        let Some(screen) = self.screen.as_ref() else {
            self.status = "The desktop image is missing".to_owned();
            self.cancel_selection(context);
            return;
        };

        let Some(monitor_rect) = screen.monitor_containing(region) else {
            self.status =
                "A recording must fit on one display. Screenshots can span multiple displays."
                    .to_owned();
            self.cancel_selection(context);
            return;
        };

        let center_x = region.left + (region.width() / 2) as i32;
        let center_y = region.top + (region.height() / 2) as i32;
        let monitor = match monitor_for_point(center_x, center_y) {
            Ok(monitor) => monitor,
            Err(error) => {
                self.status = format!("Could not select the recording display: {error:#}");
                self.cancel_selection(context);
                return;
            }
        };

        if !exclude_app_windows_from_capture() {
            self.status =
                "Windows could not exclude the recording controls from capture. Recording was not started."
                    .to_owned();
            self.cancel_selection(context);
            return;
        }

        let output_path = match storage::output_path("mp4") {
            Ok(path) => path,
            Err(error) => {
                self.status = format!("Could not create the output path: {error:#}");
                self.cancel_selection(context);
                return;
            }
        };

        let crop_x = (region.left - monitor_rect.left) as u32;
        let crop_y = (region.top - monitor_rect.top) as u32;

        match recorder::start_recording(
            monitor,
            crop_x,
            crop_y,
            region.width(),
            region.height(),
            output_path.clone(),
        ) {
            Ok(session) => {
                self.recording = Some(session);
                self.recording_started = Some(Instant::now());
                self.last_file = Some(output_path);
                self.status = "Recording. The toolbar is excluded from capture.".to_owned();
                self.mode = Mode::Recording;
                context.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                context.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                    egui::WindowLevel::AlwaysOnTop,
                ));
                context.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(310.0, 96.0)));
                context.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(70.0, 70.0)));
                context.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(true));
                context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            }
            Err(error) => {
                self.status = format!("Could not start recording: {error:#}");
                self.mode = Mode::Home;
                self.restore_home_viewport(context);
            }
        }

        self.clear_selection();
    }

    fn request_stop(&mut self, context: &egui::Context) {
        if let Some(recording) = self.recording.as_ref() {
            recording.stop();
            self.mode = Mode::Finishing;
            self.status = "Finishing the MP4 file…".to_owned();
            context.request_repaint();
        }
    }

    fn poll_recording(&mut self, context: &egui::Context) {
        if self.mode == Mode::Recording
            && self
                .recording
                .as_ref()
                .is_some_and(|recording| !recording.is_running())
        {
            self.mode = Mode::Finishing;
        }

        if self.mode != Mode::Finishing {
            return;
        }

        let Some(recording) = self.recording.as_mut() else {
            self.mode = Mode::Home;
            self.restore_home_viewport(context);
            return;
        };

        if recording.is_running() {
            return;
        }

        let output_path = recording.output_path().clone();
        let error = recording.finish();
        self.recording = None;
        self.recording_started = None;
        self.toolbar_hovered = false;
        self.mode = Mode::Home;
        self.status = match error {
            Some(message) => format!("Recording stopped with an error: {message}"),
            None => format!("Recording saved: {}", output_path.display()),
        };
        self.restore_home_viewport(context);
    }

    fn draw_icon_for_response(
        &mut self,
        context: &egui::Context,
        ui: &mut egui::Ui,
        response: &egui::Response,
        instance: &'static str,
        icon: &'static str,
        active: Option<bool>,
    ) {
        let center = pos2(response.rect.left() + 18.0, response.rect.center().y);
        let icon_rect = Rect::from_center_size(center, vec2(18.0, 18.0));
        let color = if response.hovered() {
            ui.visuals().widgets.hovered.fg_stroke.color
        } else {
            ui.visuals().widgets.inactive.fg_stroke.color
        };

        self.icons.draw(
            context,
            ui,
            instance,
            icon,
            icon_rect,
            response.hovered(),
            response.clicked(),
            active,
            color,
            self.reduce_motion,
        );
    }

    fn icon_button(
        &mut self,
        context: &egui::Context,
        ui: &mut egui::Ui,
        width: f32,
        height: f32,
        instance: &'static str,
        icon: &'static str,
        label: &str,
        active: Option<bool>,
    ) -> egui::Response {
        let response = ui.add_sized(
            [width, height],
            egui::Button::new(format!("       {label}")),
        );
        self.draw_icon_for_response(context, ui, &response, instance, icon, active);
        response
    }

    fn show_home(&mut self, context: &egui::Context) {
        let (navigation_fill, panel_fill, card_fill, border, accent) = if self.dark_mode {
            (
                Color32::from_rgb(29, 34, 42),
                Color32::from_rgb(24, 29, 36),
                Color32::from_rgb(36, 43, 52),
                Color32::from_rgb(54, 63, 74),
                Color32::from_rgb(140, 196, 216),
            )
        } else {
            (
                Color32::from_rgb(242, 245, 247),
                Color32::from_rgb(250, 251, 252),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(220, 226, 231),
                Color32::from_rgb(48, 105, 127),
            )
        };

        egui::SidePanel::left("navigation")
            .exact_width(190.0)
            .resizable(false)
            .frame(
                egui::Frame::default()
                    .fill(navigation_fill)
                    .inner_margin(16.0),
            )
            .show(context, |ui| {
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    egui::Frame::default().inner_margin(0.0).show(ui, |ui| {
                        ui.add_sized(
                            [34.0, 34.0],
                            egui::Image::new(egui::include_image!(
                                "../assets/brand/rustyrecords.svg"
                            ))
                            .fit_to_exact_size(vec2(34.0, 34.0)),
                        );
                    });
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("RustyRecords").strong());
                        ui.label(
                            egui::RichText::new("CAPTURE WORKSPACE")
                                .size(9.0)
                                .color(Color32::GRAY),
                        );
                    });
                });

                ui.add_space(28.0);
                ui.label(
                    egui::RichText::new("CAPTURE")
                        .size(10.0)
                        .strong()
                        .color(Color32::GRAY),
                );
                ui.add_space(7.0);

                let capture_width = ui.available_width();
                let screenshot = self.icon_button(
                    context,
                    ui,
                    capture_width,
                    38.0,
                    "navigation_screenshot",
                    "camera",
                    "Screenshot",
                    None,
                );
                if screenshot.clicked() {
                    self.begin_selection(context, CaptureIntent::Screenshot);
                }

                let recording_width = ui.available_width();
                let record = self.icon_button(
                    context,
                    ui,
                    recording_width,
                    38.0,
                    "navigation_record",
                    "video",
                    "Screen recording",
                    Some(self.mode == Mode::Recording),
                );
                if record.clicked() {
                    self.begin_selection(context, CaptureIntent::Recording);
                }

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("SHORTCUTS")
                        .size(10.0)
                        .strong()
                        .color(Color32::GRAY),
                );
                ui.add_space(7.0);
                shortcut_row(ui, "Print Screen", "Screenshot");
                shortcut_row(ui, "Ctrl + Shift + R", "Record / stop");

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(8.0);
                    let appearance_button_width = ui.available_width();
                    let appearance_icon = if self.dark_mode { "sun" } else { "moon" };
                    let appearance = self.icon_button(
                        context,
                        ui,
                        appearance_button_width,
                        34.0,
                        "appearance_toggle",
                        appearance_icon,
                        if self.dark_mode {
                            "Switch to light appearance"
                        } else {
                            "Switch to dark appearance"
                        },
                        None,
                    );
                    if appearance.clicked() {
                        self.dark_mode = !self.dark_mode;
                        apply_theme(context, self.dark_mode);
                    }
                    ui.checkbox(&mut self.reduce_motion, "Reduce motion");
                    ui.label(
                        egui::RichText::new("Windows · Native Rust")
                            .size(10.0)
                            .color(Color32::GRAY),
                    );
                });
            });

        egui::TopBottomPanel::top("workspace_header")
            .frame(
                egui::Frame::default()
                    .fill(panel_fill)
                    .inner_margin(egui::Margin::symmetric(22, 14))
                    .stroke(Stroke::new(1.0, border)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Capture").size(20.0).strong());
                        ui.label(
                            egui::RichText::new("Screenshots and recordings")
                                .size(11.0)
                                .color(Color32::GRAY),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("0.1.0")
                                .monospace()
                                .size(11.0)
                                .color(Color32::GRAY),
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(panel_fill)
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(context, |ui| {
                ui.add_space(3.0);
                ui.label(egui::RichText::new("Create a capture").size(23.0).strong());
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "Choose a mode. The selection overlay appears directly over the desktop.",
                    )
                    .size(12.0)
                    .color(Color32::GRAY),
                );

                ui.add_space(22.0);
                ui.columns(2, |columns| {
                    columns[0].scope(|ui| {
                        egui::Frame::default()
                            .fill(card_fill)
                            .stroke(Stroke::new(1.0, border))
                            .inner_margin(egui::Margin::same(18))
                            .show(ui, |ui| {
                                ui.set_min_height(176.0);
                                ui.label(
                                    egui::RichText::new("01")
                                        .size(11.0)
                                        .monospace()
                                        .color(accent),
                                );
                                ui.add_space(12.0);
                                ui.label(egui::RichText::new("Screenshot").size(18.0).strong());
                                ui.label(
                                    egui::RichText::new(
                                        "Select any region, including areas across displays.",
                                    )
                                    .size(11.0)
                                    .color(Color32::GRAY),
                                );
                                ui.add_space(15.0);
                                let button_width = ui.available_width();
                                let response = self.icon_button(
                                    context,
                                    ui,
                                    button_width,
                                    36.0,
                                    "home_capture",
                                    "camera",
                                    "Capture region",
                                    None,
                                );
                                if response.clicked() {
                                    self.begin_selection(context, CaptureIntent::Screenshot);
                                }
                            });
                    });

                    columns[1].scope(|ui| {
                        egui::Frame::default()
                            .fill(card_fill)
                            .stroke(Stroke::new(1.0, border))
                            .inner_margin(egui::Margin::same(18))
                            .show(ui, |ui| {
                                ui.set_min_height(176.0);
                                ui.label(
                                    egui::RichText::new("02")
                                        .size(11.0)
                                        .monospace()
                                        .color(accent),
                                );
                                ui.add_space(12.0);
                                ui.label(
                                    egui::RichText::new("Screen recording").size(18.0).strong(),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Record a selected area to an H.264 MP4 file.",
                                    )
                                    .size(11.0)
                                    .color(Color32::GRAY),
                                );
                                ui.add_space(15.0);
                                let button_width = ui.available_width();
                                let response = self.icon_button(
                                    context,
                                    ui,
                                    button_width,
                                    36.0,
                                    "home_record",
                                    "video",
                                    "Record region",
                                    Some(self.mode == Mode::Recording),
                                );
                                if response.clicked() {
                                    self.begin_selection(context, CaptureIntent::Recording);
                                }
                            });
                    });
                });

                ui.add_space(23.0);
                ui.label(
                    egui::RichText::new("ACTIVITY")
                        .size(10.0)
                        .strong()
                        .color(Color32::GRAY),
                );
                ui.add_space(8.0);
                egui::Frame::default()
                    .fill(card_fill)
                    .stroke(Stroke::new(1.0, border))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let status_lower = self.status.to_ascii_lowercase();
                            let (status_icon, status_color) = if status_lower.contains("error")
                                || status_lower.contains("failed")
                            {
                                ("xSquare", Color32::from_rgb(210, 105, 100))
                            } else {
                                ("checkCircle", ui.visuals().text_color())
                            };
                            let (icon_rect, _) =
                                ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                            self.icons.draw(
                                context,
                                ui,
                                "activity_status",
                                status_icon,
                                icon_rect,
                                false,
                                false,
                                None,
                                status_color,
                                self.reduce_motion,
                            );
                            ui.label(egui::RichText::new(&self.status).size(12.0));
                        });
                        if let Some(path) = self.last_file.as_ref() {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(path.display().to_string())
                                    .size(10.0)
                                    .monospace()
                                    .color(Color32::GRAY),
                            );
                        }
                    });

                if !self.hotkey_status.is_empty() {
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(&self.hotkey_status)
                            .size(10.0)
                            .color(Color32::GRAY),
                    );
                }
            });
    }

    fn show_selection(&mut self, context: &egui::Context, intent: CaptureIntent) {
        let Some(screen) = self.screen.as_ref() else {
            self.cancel_selection(context);
            return;
        };
        let Some(texture) = self.screen_texture.as_ref() else {
            self.cancel_selection(context);
            return;
        };

        let bounds = screen.bounds;
        let image_width = screen.image.width() as f32;
        let image_height = screen.image.height() as f32;
        let snap_targets = screen.snap_targets.clone();
        let texture = texture.clone();

        let mut next_start = self.selection_start;
        let mut next_end = self.selection_end;
        let mut finish = false;
        let mut cancel = false;
        let mut selection_canvas = Rect::NOTHING;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(Color32::BLACK)
                    .inner_margin(0.0),
            )
            .show(context, |ui| {
                let (canvas, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                selection_canvas = canvas;
                let painter = ui.painter_at(canvas);
                painter.image(
                    texture.id(),
                    canvas,
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                painter.rect_filled(canvas, 0.0, Color32::from_black_alpha(72));

                let to_desktop = |position: Pos2| {
                    let x_scale = image_width / canvas.width().max(1.0);
                    let y_scale = image_height / canvas.height().max(1.0);
                    (
                        bounds.left + ((position.x - canvas.left()) * x_scale).round() as i32,
                        bounds.top + ((position.y - canvas.top()) * y_scale).round() as i32,
                    )
                };
                let from_desktop = |x: i32, y: i32| {
                    pos2(
                        canvas.left() + (x - bounds.left) as f32 * canvas.width() / image_width,
                        canvas.top() + (y - bounds.top) as f32 * canvas.height() / image_height,
                    )
                };

                if response.drag_started() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        let (x, y) = to_desktop(pointer);
                        let snapped = snap_point(x, y, &snap_targets, 10);
                        let start = from_desktop(snapped.x, snapped.y);
                        next_start = Some(start);
                        next_end = Some(start);
                    }
                }

                if response.dragged() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        let (x, y) = to_desktop(pointer);
                        let snapped = snap_point(x, y, &snap_targets, 10);
                        next_end = Some(from_desktop(snapped.x, snapped.y));
                    }
                }

                if response.drag_stopped() {
                    finish = true;
                }

                if let Some((start, end)) = next_start.zip(next_end) {
                    let selected = Rect::from_two_pos(start, end).intersect(canvas);
                    if selected.is_positive() {
                        painter.rect_filled(
                            selected,
                            0.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                        );
                        painter.rect_stroke(
                            selected,
                            0.0,
                            Stroke::new(1.5, Color32::from_rgb(75, 169, 245)),
                            StrokeKind::Inside,
                        );

                        let width =
                            (selected.width() * image_width / canvas.width()).round() as u32;
                        let height =
                            (selected.height() * image_height / canvas.height()).round() as u32;
                        painter.text(
                            pos2(selected.left(), selected.bottom() + 18.0),
                            Align2::LEFT_CENTER,
                            format!("{width} × {height} px"),
                            FontId::proportional(13.0),
                            Color32::WHITE,
                        );
                    }
                }

                if let Some(pointer) = response.hover_pos() {
                    draw_magnifier(
                        &painter,
                        &texture,
                        canvas,
                        pointer,
                        image_width,
                        image_height,
                    );
                }

                let hint = Rect::from_min_size(canvas.min + vec2(18.0, 18.0), vec2(340.0, 34.0));
                painter.rect_filled(hint, 5.0, Color32::from_black_alpha(195));
                painter.text(
                    hint.center(),
                    Align2::CENTER_CENTER,
                    "Drag to select  ·  Enter to confirm  ·  Esc to cancel",
                    FontId::proportional(14.0),
                    Color32::WHITE,
                );

                cancel = context.input(|input| input.key_pressed(egui::Key::Escape));
                if context.input(|input| input.key_pressed(egui::Key::Enter)) {
                    finish = true;
                }
            });

        self.selection_start = next_start;
        self.selection_end = next_end;

        if cancel {
            self.cancel_selection(context);
        } else if finish {
            self.finish_selection(context, selection_canvas);
        }
    }

    fn show_editor(&mut self, context: &egui::Context) {
        let Some(texture) = self.editor_texture.clone() else {
            self.mode = Mode::Home;
            self.restore_home_viewport(context);
            return;
        };

        egui::TopBottomPanel::top("editor_toolbar")
            .frame(egui::Frame::default().fill(Color32::from_rgb(30, 34, 40)))
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    let response = self.icon_button(
                        context,
                        ui,
                        76.0,
                        30.0,
                        "editor_save",
                        "save",
                        "Save",
                        None,
                    );
                    if response.clicked() {
                        self.save_edited_image();
                    }
                    let response = self.icon_button(
                        context,
                        ui,
                        76.0,
                        30.0,
                        "editor_copy",
                        "copy",
                        "Copy",
                        None,
                    );
                    if response.clicked() {
                        self.copy_edited_image();
                    }
                    let response = self.icon_button(
                        context,
                        ui,
                        76.0,
                        30.0,
                        "editor_undo",
                        "refresh",
                        "Undo",
                        None,
                    );
                    if response.clicked() {
                        self.undo_editor(context);
                    }
                    ui.separator();
                    for (tool, label, icon) in [
                        (EditTool::Pen, "Pen", "penTool"),
                        (EditTool::Blur, "Blur", "image"),
                        (EditTool::Pixelate, "Pixelate", "grid"),
                        (EditTool::Crop, "Crop", "crop"),
                    ] {
                        let response = ui
                            .selectable_label(self.editor_tool == tool, format!("       {label}"));
                        self.draw_icon_for_response(
                            context,
                            ui,
                            &response,
                            match tool {
                                EditTool::Pen => "tool_pen",
                                EditTool::Blur => "tool_blur",
                                EditTool::Pixelate => "tool_pixelate",
                                EditTool::Crop => "tool_crop",
                            },
                            icon,
                            None,
                        );
                        if response.clicked() {
                            self.editor_tool = tool;
                        }
                    }
                    ui.separator();
                    let response = self.icon_button(
                        context,
                        ui,
                        78.0,
                        30.0,
                        "editor_done",
                        "checkCircle",
                        "Done",
                        None,
                    );
                    if response.clicked() {
                        self.mode = Mode::Home;
                        self.restore_home_viewport(context);
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::from_rgb(20, 23, 27)))
            .show(context, |ui| {
                ui.add_space(8.0);
                if let Some(image) = self.editor_image.as_ref() {
                    ui.label(format!("{} × {} px", image.width(), image.height()));
                }
                let available = ui.available_size();
                let image_size = texture.size_vec2();
                let scale = (available.x / image_size.x)
                    .min(available.y / image_size.y)
                    .min(1.0);
                let display_size = image_size * scale;
                let (canvas, response) =
                    ui.allocate_exact_size(display_size, Sense::click_and_drag());
                let painter = ui.painter_at(canvas);
                painter.image(
                    texture.id(),
                    canvas,
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );

                if response.drag_started() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        self.editor_drag_start = Some(pointer);
                        self.editor_drag_end = Some(pointer);
                        if self.editor_tool == EditTool::Pen {
                            self.push_editor_undo();
                        }
                    }
                }

                if response.dragged() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        self.editor_drag_end = Some(pointer);
                        if self.editor_tool == EditTool::Pen {
                            if let (Some(start), Some(image)) =
                                (self.editor_drag_start, self.editor_image.as_mut())
                            {
                                let from = editor::canvas_to_image(
                                    start,
                                    canvas,
                                    image.width(),
                                    image.height(),
                                );
                                let to = editor::canvas_to_image(
                                    pointer,
                                    canvas,
                                    image.width(),
                                    image.height(),
                                );
                                editor::draw_line(image, from, to, [238, 82, 76, 255], 3);
                                self.editor_drag_start = Some(pointer);
                                self.refresh_editor_texture(context);
                            }
                        }
                    }
                }

                if response.drag_stopped() {
                    if self.editor_tool != EditTool::Pen {
                        if let (Some(start), Some(end)) =
                            (self.editor_drag_start.take(), self.editor_drag_end.take())
                        {
                            if let Some(image) = self.editor_image.as_ref() {
                                let start = editor::canvas_to_image(
                                    start,
                                    canvas,
                                    image.width(),
                                    image.height(),
                                );
                                let end = editor::canvas_to_image(
                                    end,
                                    canvas,
                                    image.width(),
                                    image.height(),
                                );
                                let region = RectI {
                                    left: start.0.min(end.0),
                                    top: start.1.min(end.1),
                                    right: start.0.max(end.0),
                                    bottom: start.1.max(end.1),
                                };
                                if region.width() >= 2 && region.height() >= 2 {
                                    self.push_editor_undo();
                                    if let Some(image) = self.editor_image.as_mut() {
                                        match self.editor_tool {
                                            EditTool::Blur => {
                                                editor::blur_region(image, region, 7.0)
                                            }
                                            EditTool::Pixelate => {
                                                editor::pixelate_region(image, region, 12)
                                            }
                                            EditTool::Crop => editor::crop_to_region(image, region),
                                            EditTool::Pen => {}
                                        }
                                    }
                                    self.refresh_editor_texture(context);
                                }
                            }
                        }
                    } else {
                        self.editor_drag_start = None;
                        self.editor_drag_end = None;
                    }
                }

                if let (Some(start), Some(end)) = (self.editor_drag_start, self.editor_drag_end) {
                    let selection = Rect::from_two_pos(start, end);
                    painter.rect_stroke(
                        selection,
                        0.0,
                        Stroke::new(1.0, Color32::from_rgb(80, 170, 245)),
                        StrokeKind::Inside,
                    );
                }
            });
    }

    fn save_edited_image(&mut self) {
        let Some(image) = self.editor_image.as_ref() else {
            return;
        };

        match storage::save_png(image) {
            Ok(path) => {
                self.last_file = Some(path.clone());
                self.status = format!("Saved: {}", path.display());
            }
            Err(error) => self.status = format!("Could not save image: {error:#}"),
        }
    }

    fn copy_edited_image(&mut self) {
        if let Some(image) = self.editor_image.as_ref() {
            self.status = match storage::copy_to_clipboard(image) {
                Ok(()) => "Copied image to clipboard".to_owned(),
                Err(error) => format!("Clipboard error: {error:#}"),
            };
        }
    }

    fn undo_editor(&mut self, context: &egui::Context) {
        if let Some(previous) = self.editor_undo.pop() {
            self.editor_image = Some(previous);
            self.refresh_editor_texture(context);
        }
    }

    fn show_recording_toolbar(&mut self, context: &egui::Context) {
        let elapsed = self
            .recording_started
            .map(|start| start.elapsed())
            .unwrap_or_default();

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::from_rgba_unmultiplied(
                28,
                31,
                36,
                if self.toolbar_hovered { 245 } else { 135 },
            )))
            .show(context, |ui| {
                let text_alpha = if self.toolbar_hovered { 255 } else { 165 };
                ui.visuals_mut().override_text_color = Some(Color32::from_white_alpha(text_alpha));
                ui.visuals_mut().widgets.inactive.weak_bg_fill =
                    Color32::from_white_alpha(if self.toolbar_hovered { 35 } else { 12 });
                ui.horizontal(|ui| {
                    let (record_icon_rect, _) =
                        ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    self.icons.draw(
                        context,
                        ui,
                        "recording_status",
                        "video",
                        record_icon_rect,
                        false,
                        false,
                        Some(true),
                        Color32::from_rgb(238, 82, 76),
                        self.reduce_motion,
                    );
                    ui.label(
                        egui::RichText::new("REC")
                            .strong()
                            .color(Color32::from_rgb(238, 82, 76)),
                    );
                    ui.label(format!(
                        "{:02}:{:02}",
                        elapsed.as_secs() / 60,
                        elapsed.as_secs() % 60
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let stop = self.icon_button(
                            context,
                            ui,
                            78.0,
                            30.0,
                            "recording_stop",
                            "stopCircle",
                            "Stop",
                            Some(false),
                        );
                        if stop.clicked() {
                            self.request_stop(context);
                        }
                    });
                });
                ui.label(
                    egui::RichText::new("Ctrl + Shift + R to stop")
                        .small()
                        .color(Color32::from_rgb(188, 196, 205)),
                );
            });
    }
}

fn draw_magnifier(
    painter: &egui::Painter,
    texture: &TextureHandle,
    canvas: Rect,
    pointer: Pos2,
    image_width: f32,
    image_height: f32,
) {
    let center_x = ((pointer.x - canvas.left()) / canvas.width()).clamp(0.0, 1.0);
    let center_y = ((pointer.y - canvas.top()) / canvas.height()).clamp(0.0, 1.0);
    let source_width = (96.0 / image_width.max(1.0)).min(1.0);
    let source_height = (72.0 / image_height.max(1.0)).min(1.0);
    let uv_min = pos2(
        (center_x - source_width / 2.0).clamp(0.0, 1.0 - source_width),
        (center_y - source_height / 2.0).clamp(0.0, 1.0 - source_height),
    );
    let uv_max = pos2(
        (uv_min.x + source_width).min(1.0),
        (uv_min.y + source_height).min(1.0),
    );

    let size = vec2(220.0, 164.0);
    let mut origin = pointer + vec2(28.0, 28.0);
    if origin.x + size.x > canvas.right() {
        origin.x = pointer.x - size.x - 28.0;
    }
    if origin.y + size.y > canvas.bottom() {
        origin.y = pointer.y - size.y - 28.0;
    }

    let lens = Rect::from_min_size(origin, size).intersect(canvas);
    if !lens.is_positive() {
        return;
    }

    painter.rect_filled(lens, 5.0, Color32::from_black_alpha(238));
    let inner = lens.shrink(3.0);
    painter.image(
        texture.id(),
        inner,
        Rect::from_min_max(uv_min, uv_max),
        Color32::WHITE,
    );
    painter.rect_stroke(
        lens,
        5.0,
        Stroke::new(1.0, Color32::WHITE),
        StrokeKind::Inside,
    );

    let center = inner.center();
    painter.line_segment(
        [pos2(center.x, inner.top()), pos2(center.x, inner.bottom())],
        Stroke::new(1.0, Color32::from_rgb(255, 90, 82)),
    );
    painter.line_segment(
        [pos2(inner.left(), center.y), pos2(inner.right(), center.y)],
        Stroke::new(1.0, Color32::from_rgb(255, 90, 82)),
    );
}

fn shortcut_row(ui: &mut egui::Ui, shortcut: &str, description: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(shortcut).size(10.0).monospace());
    });
    ui.label(
        egui::RichText::new(description)
            .size(10.0)
            .color(Color32::GRAY),
    );
    ui.add_space(5.0);
}

fn apply_theme(context: &egui::Context, dark_mode: bool) {
    let mut visuals = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    let (panel, window, text, muted, accent, border) = if dark_mode {
        (
            Color32::from_rgb(24, 29, 36),
            Color32::from_rgb(29, 34, 42),
            Color32::from_rgb(232, 237, 241),
            Color32::from_rgb(151, 163, 174),
            Color32::from_rgb(140, 196, 216),
            Color32::from_rgb(54, 63, 74),
        )
    } else {
        (
            Color32::from_rgb(250, 251, 252),
            Color32::from_rgb(242, 245, 247),
            Color32::from_rgb(36, 43, 50),
            Color32::from_rgb(102, 114, 125),
            Color32::from_rgb(48, 105, 127),
            Color32::from_rgb(220, 226, 231),
        )
    };

    visuals.panel_fill = panel;
    visuals.window_fill = window;
    visuals.extreme_bg_color = if dark_mode {
        Color32::from_rgb(17, 21, 27)
    } else {
        Color32::WHITE
    };
    visuals.faint_bg_color = if dark_mode {
        Color32::from_rgb(31, 37, 45)
    } else {
        Color32::from_rgb(245, 247, 249)
    };
    visuals.selection.bg_fill = accent.gamma_multiply(0.32);
    visuals.selection.stroke.color = text;
    visuals.window_stroke = Stroke::new(1.0, border);
    visuals.widgets.noninteractive.fg_stroke.color = text;
    visuals.widgets.inactive.fg_stroke.color = text;
    visuals.widgets.hovered.fg_stroke.color = text;
    visuals.widgets.active.fg_stroke.color = text;
    visuals.widgets.noninteractive.bg_fill = panel;
    visuals.widgets.inactive.bg_fill = window;
    visuals.widgets.hovered.bg_fill = accent.gamma_multiply(0.18);
    visuals.widgets.active.bg_fill = accent.gamma_multiply(0.30);
    visuals.widgets.noninteractive.weak_bg_fill = muted.gamma_multiply(0.08);
    visuals.widgets.inactive.weak_bg_fill = muted.gamma_multiply(0.12);
    visuals.widgets.hovered.weak_bg_fill = accent.gamma_multiply(0.18);
    visuals.widgets.active.weak_bg_fill = accent.gamma_multiply(0.28);

    context.set_visuals(visuals);
}

impl eframe::App for RustyRecordsApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_hotkeys(context);
        self.poll_preparation(context);
        self.poll_recording(context);

        if self.mode == Mode::Recording {
            self.toolbar_hovered = crate::platform::cursor_over_app_window();
            context.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                !self.toolbar_hovered,
            ));
        }

        match self.mode {
            Mode::Home => self.show_home(context),
            Mode::Preparing(_) => {}
            Mode::Selecting(intent) => self.show_selection(context, intent),
            Mode::Editing => self.show_editor(context),
            Mode::Recording | Mode::Finishing => self.show_recording_toolbar(context),
        }

        if self.mode == Mode::Editing {
            if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::S)) {
                self.save_edited_image();
            }
            if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::C)) {
                self.copy_edited_image();
            }
            if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::Z)) {
                self.undo_editor(context);
            }
            if context.input(|input| input.key_pressed(egui::Key::Escape)) {
                self.mode = Mode::Home;
                self.restore_home_viewport(context);
            }
        }

        context.request_repaint_after(Duration::from_millis(33));
    }
}
