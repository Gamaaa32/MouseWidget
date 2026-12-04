//! Notice instantly when you pick up a different mouse, via Windows Raw Input.
//!
//! A hidden message-only window receives WM_INPUT for every mouse. Each message carries the
//! device handle, so a change of handle = you switched mice -> `on_switch` runs (an immediate poll).
//! An 8 kHz mouse sends 8000 reports/s, so to keep CPU at ~0 we stop listening after each sample
//! and start again PAUSE_MS later: roughly one message per second instead of thousands.
//!
//! Only one window per process can own raw mouse input, so main.rs turns off Tauri's own
//! device events (DeviceEventFilter::Never).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK,
    RIDEV_REMOVE, RID_HEADER,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer, RegisterClassW, SetTimer,
    TranslateMessage, HWND_MESSAGE, MSG, WM_INPUT, WM_TIMER, WNDCLASSW,
};

const PAUSE_MS: u32 = 1000;
const TIMER_ID: usize = 1;

static LAST_DEVICE: AtomicUsize = AtomicUsize::new(0);
static ON_SWITCH: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

pub fn spawn(on_switch: impl Fn() + Send + Sync + 'static) {
    if ON_SWITCH.set(Box::new(on_switch)).is_err() {
        return;
    }
    std::thread::spawn(|| unsafe { run() });
}

/// Start (on = true) or stop receiving raw mouse input (usage page 1, usage 2 = mouse).
unsafe fn listen(hwnd: HWND, on: bool) {
    let dev = RAWINPUTDEVICE {
        usUsagePage: 0x01,
        usUsage: 0x02,
        dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if on { hwnd } else { std::ptr::null_mut() },
    };
    RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            let mut hdr: RAWINPUTHEADER = std::mem::zeroed();
            let mut size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
            let n = GetRawInputData(
                lp as HRAWINPUT,
                RID_HEADER,
                &mut hdr as *mut RAWINPUTHEADER as *mut _,
                &mut size,
                std::mem::size_of::<RAWINPUTHEADER>() as u32,
            );
            // hDevice is 0 for synthetic input (SendInput, remote tools): ignore those.
            let dev = hdr.hDevice as usize;
            if n != u32::MAX && dev != 0 && LAST_DEVICE.swap(dev, Ordering::Relaxed) != dev {
                if let Some(f) = ON_SWITCH.get() {
                    f();
                }
            }
            listen(hwnd, false);
            SetTimer(hwnd, TIMER_ID, PAUSE_MS, None);
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_TIMER if wp == TIMER_ID => {
            KillTimer(hwnd, TIMER_ID);
            listen(hwnd, true);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn run() {
    let class: Vec<u16> = "MouseGlassRawInput\0".encode_utf16().collect();
    let hinst = GetModuleHandleW(std::ptr::null());
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(wndproc);
    wc.hInstance = hinst;
    wc.lpszClassName = class.as_ptr();
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        class.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        std::ptr::null_mut(),
        hinst,
        std::ptr::null(),
    );
    if hwnd.is_null() {
        eprintln!("rawinput: could not create message window");
        return;
    }
    listen(hwnd, true);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}
