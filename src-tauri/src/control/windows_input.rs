use super::{Focus, Motion, Sample};
use std::{
    ffi::OsString,
    mem::size_of,
    os::windows::ffi::OsStringExt,
    path::Path,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT,
            VK_LBUTTON, VK_RBUTTON, VK_SCROLL,
        },
        WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    },
};

#[derive(Default)]
pub(super) struct Input {
    cached: Option<(usize, u32, Instant, Focus)>,
}

impl Input {
    pub(super) fn sample(&mut self) -> Sample {
        Sample {
            left: key_down(VK_LBUTTON),
            right: key_down(VK_RBUTTON),
            scroll_lock: key_down(VK_SCROLL),
            focus: self.focus(),
        }
    }

    fn focus(&mut self) -> Focus {
        // Solo se consulta el ejecutable asociado a la ventana en primer plano.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return Focus::Other;
        }
        let mut process_id = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) };
        if process_id == std::process::id() {
            return Focus::Manager;
        }
        let window = hwnd as usize;
        if let Some((old_window, old_pid, checked, focus)) = self.cached {
            if old_window == window
                && old_pid == process_id
                && checked.elapsed() < Duration::from_secs(1)
            {
                return focus;
            }
        }
        let focus = if is_game_process(process_id) {
            Focus::Game(window)
        } else {
            Focus::Other
        };
        self.cached = Some((window, process_id, Instant::now(), focus));
        focus
    }

    pub(super) fn move_mouse(&self, motion: Motion) -> bool {
        if unsafe { GetForegroundWindow() } != motion.window as HWND
            || !key_down(VK_LBUTTON)
            || !key_down(VK_RBUTTON)
        {
            return true;
        }
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: motion.dy,
                    dwFlags: MOUSEEVENTF_MOVE,
                    ..Default::default()
                },
            },
        };
        unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) == 1 }
    }
}

fn key_down(key: u16) -> bool {
    // Solo el bit que indica que la tecla está presionada.
    unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
}

fn is_game_process(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // El permiso limitado permite obtener el nombre sin leer memoria del proceso.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let read = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut length) };
    unsafe { CloseHandle(handle) };
    read != 0 && is_game_path(&buffer[..length as usize])
}

pub(super) fn is_game_path(raw: &[u16]) -> bool {
    let path = OsString::from_wide(raw);
    Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("ROB RUN.exe"))
}
