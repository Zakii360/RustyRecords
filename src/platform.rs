use anyhow::{Result, bail};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetCursorPos, GetWindowRect, GetWindowThreadProcessId,
    IsWindowVisible, SetWindowDisplayAffinity,
};
use windows_capture::monitor::Monitor;

pub fn monitor_for_point(x: i32, y: i32) -> Result<Monitor> {
    let handle = unsafe {
        MonitorFromPoint(
            POINT { x, y },
            MONITOR_DEFAULTTONEAREST,
        )
    };

    if handle.is_null() {
        bail!("Windows could not find a display for the selected area");
    }

    Ok(Monitor::from_raw_hmonitor(handle.cast()))
}

/// Returns whether the pointer is currently over the RustyRecords toolbar.
/// This is polled while the toolbar is in mouse-pass-through mode so it can
/// become interactive again without requiring an initial mouse-move event.
pub fn cursor_over_app_window() -> bool {
    let title: Vec<u16> = "RustyRecords\0".encode_utf16().collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd.is_null() {
        return false;
    }

    let mut cursor = POINT { x: 0, y: 0 };
    let mut bounds: RECT = unsafe { std::mem::zeroed() };

    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        return false;
    }
    if unsafe { GetWindowRect(hwnd, &mut bounds) } == 0 {
        return false;
    }

    cursor.x >= bounds.left
        && cursor.x < bounds.right
        && cursor.y >= bounds.top
        && cursor.y < bounds.bottom
}

struct WindowList {
    process_id: u32,
    windows: Vec<HWND>,
}

unsafe extern "system" fn collect_process_windows(hwnd: HWND, parameter: isize) -> i32 {
    let state = unsafe { &mut *(parameter as *mut WindowList) };
    let mut process_id = 0;

    unsafe {
        GetWindowThreadProcessId(hwnd, &mut process_id);
    }

    if process_id == state.process_id && unsafe { IsWindowVisible(hwnd) } != 0 {
        state.windows.push(hwnd);
    }

    1
}

/// Request Windows to exclude all visible RustyRecords windows from screen capture.
/// WDA_EXCLUDEFROMCAPTURE is supported on Windows 10 version 2004 and newer.
pub fn exclude_app_windows_from_capture() -> bool {
    let mut state = WindowList {
        process_id: unsafe { GetCurrentProcessId() },
        windows: Vec::new(),
    };

    unsafe {
        EnumWindows(
            Some(collect_process_windows),
            &mut state as *mut WindowList as isize,
        );
    }

    if state.windows.is_empty() {
        return false;
    }

    state
        .windows
        .into_iter()
        .all(|hwnd| unsafe { SetWindowDisplayAffinity(hwnd, 0x0000_0011) } != 0)
}
