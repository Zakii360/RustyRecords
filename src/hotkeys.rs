use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows_sys::Win32::Foundation::{GetLastError, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, MSG, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const VK_SNAPSHOT: u32 = 0x2C;
const VK_R: u32 = 0x52;
const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LSHIFT: u32 = 0xA0;
const VK_RSHIFT: u32 = 0xA1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeyAction {
    Screenshot,
    Recording,
}

static EVENT_SENDER: OnceLock<Sender<HotkeyAction>> = OnceLock::new();
static PRINT_SCREEN_DOWN: AtomicBool = AtomicBool::new(false);
static PRINT_SCREEN_CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING_KEY_DOWN: AtomicBool = AtomicBool::new(false);
static SCREENSHOT_ENABLED: AtomicBool = AtomicBool::new(false);
static RECORDING_ENABLED: AtomicBool = AtomicBool::new(false);
static LEFT_CONTROL_DOWN: AtomicBool = AtomicBool::new(false);
static RIGHT_CONTROL_DOWN: AtomicBool = AtomicBool::new(false);
static LEFT_SHIFT_DOWN: AtomicBool = AtomicBool::new(false);
static RIGHT_SHIFT_DOWN: AtomicBool = AtomicBool::new(false);

pub struct HotkeyListener {
    receiver: Receiver<HotkeyAction>,
    thread_id: u32,
    worker: Option<JoinHandle<()>>,
}

impl HotkeyListener {
    pub fn start() -> Result<Self, String> {
        let (event_sender, receiver) = mpsc::channel();
        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);

        EVENT_SENDER
            .set(event_sender)
            .map_err(|_| "The keyboard shortcut listener is already running".to_owned())?;

        let worker = thread::Builder::new()
            .name("rustyrecords-keyboard-hook".to_owned())
            .spawn(move || run_hook_thread(ready_sender))
            .map_err(|error| format!("Could not start the keyboard listener: {error}"))?;

        let thread_id = match ready_receiver.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(thread_id)) => thread_id,
            Ok(Err(error)) => {
                let _ = worker.join();
                return Err(error);
            }
            Err(error) => {
                return Err(format!(
                    "Windows did not start the keyboard shortcut listener: {error}"
                ));
            }
        };

        Self::set_enabled(true, true);

        Ok(Self {
            receiver,
            thread_id,
            worker: Some(worker),
        })
    }

    pub fn set_enabled(screenshot: bool, recording: bool) {
        SCREENSHOT_ENABLED.store(screenshot, Ordering::Release);
        RECORDING_ENABLED.store(recording, Ordering::Release);
    }

    pub fn drain(&self) -> Vec<HotkeyAction> {
        let mut events = Vec::new();

        while let Ok(event) = self.receiver.try_recv() {
            events.push(event);
        }

        events
    }
}

impl Drop for HotkeyListener {
    fn drop(&mut self) {
        unsafe {
            PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
        }

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run_hook_thread(ready_sender: mpsc::SyncSender<Result<u32, String>>) {
    let mut message: MSG = unsafe { std::mem::zeroed() };

    unsafe {
        PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }

    let thread_id = unsafe { GetCurrentThreadId() };
    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(low_level_keyboard_proc),
            std::ptr::null_mut(),
            0,
        )
    };

    if hook.is_null() {
        let error = unsafe { GetLastError() };
        let _ = ready_sender.send(Err(format!(
            "Windows could not install the keyboard hook (error {error})"
        )));
        return;
    }

    if ready_sender.send(Ok(thread_id)).is_err() {
        unsafe {
            UnhookWindowsHookEx(hook);
        }
        return;
    }

    loop {
        let result = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };

        if result <= 0 || message.message == WM_QUIT {
            break;
        }

        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    unsafe {
        UnhookWindowsHookEx(hook);
    }
}

unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 || lparam == 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let message = wparam as u32;
    let is_down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
    let is_up = message == WM_KEYUP || message == WM_SYSKEYUP;

    if !is_down && !is_up {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };

    match key.vkCode {
        VK_LCONTROL => LEFT_CONTROL_DOWN.store(is_down, Ordering::Release),
        VK_RCONTROL => RIGHT_CONTROL_DOWN.store(is_down, Ordering::Release),
        VK_LSHIFT => LEFT_SHIFT_DOWN.store(is_down, Ordering::Release),
        VK_RSHIFT => RIGHT_SHIFT_DOWN.store(is_down, Ordering::Release),
        VK_SNAPSHOT => {
            if is_down {
                let first_press = !PRINT_SCREEN_DOWN.swap(true, Ordering::AcqRel);
                if SCREENSHOT_ENABLED.load(Ordering::Acquire) {
                    PRINT_SCREEN_CAPTURE_ACTIVE.store(true, Ordering::Release);
                    if first_press {
                        if let Some(sender) = EVENT_SENDER.get() {
                            let _ = sender.send(HotkeyAction::Screenshot);
                        }
                    }
                    return 1;
                }
            } else if is_up {
                PRINT_SCREEN_DOWN.store(false, Ordering::Release);
                if PRINT_SCREEN_CAPTURE_ACTIVE.swap(false, Ordering::AcqRel) {
                    return 1;
                }
            }
        }
        VK_R if is_down
            && RECORDING_ENABLED.load(Ordering::Acquire)
            && (LEFT_CONTROL_DOWN.load(Ordering::Acquire)
                || RIGHT_CONTROL_DOWN.load(Ordering::Acquire))
            && (LEFT_SHIFT_DOWN.load(Ordering::Acquire)
                || RIGHT_SHIFT_DOWN.load(Ordering::Acquire)) =>
        {
            if !RECORDING_KEY_DOWN.swap(true, Ordering::AcqRel) {
                if let Some(sender) = EVENT_SENDER.get() {
                    let _ = sender.send(HotkeyAction::Recording);
                }
            }

            return 1;
        }
        VK_R if is_up && RECORDING_KEY_DOWN.swap(false, Ordering::AcqRel) => {
            return 1;
        }
        _ => {}
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}
