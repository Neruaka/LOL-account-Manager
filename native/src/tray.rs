//! A hidden Win32 window owns the notification icon and receives second launches.
//! Only the enum crosses into the UI, never a pointer or a user-supplied command.
use std::{
    cell::{Cell, OnceCell},
    ffi::c_void,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicPtr, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};
use windows_sys::{
    w,
    Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, POINT,
            WPARAM,
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{
            Shell::{
                Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
                NOTIFYICONDATAW,
            },
            WindowsAndMessaging::*,
        },
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Open,
    Play,
    Quit,
}

#[cfg(not(test))]
const CLASS: *const u16 = w!("LeagueDesk.Tray.77B98E74");
#[cfg(test)]
const CLASS: *const u16 = w!("LeagueDesk.Tray.Test.77B98E74");
#[cfg(not(test))]
const INSTANCE_NAME: *const u16 = w!("Local\\LeagueDesk.Tray.77B98E74");
#[cfg(test)]
const INSTANCE_NAME: *const u16 = w!("Local\\LeagueDesk.Tray.Test.77B98E74");
const ICON_MESSAGE: u32 = WM_APP + 1;
const OPEN_MESSAGE: u32 = WM_APP + 2;
const PLAY_MESSAGE: u32 = WM_APP + 3;
const LANGUAGE_MESSAGE: u32 = WM_APP + 4;
static FRENCH: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
thread_local! {
    static EVENTS: OnceCell<Sender<Event>> = const { OnceCell::new() };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

struct Instance(HANDLE);

/// Refresh the existing icon on its owning thread without disturbing the tray menu.
pub fn set_french(enabled: bool) {
    if FRENCH.swap(enabled, Ordering::AcqRel) == enabled {
        return;
    }
    let hwnd = WINDOW.load(Ordering::Acquire);
    if !hwnd.is_null() {
        // SAFETY: this is a notification only. The owner reads the current flag.
        unsafe { PostMessageW(hwnd, LANGUAGE_MESSAGE, 0, 0) };
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        // SAFETY: this is the one handle returned by a successful CreateMutexW.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

/// A secondary instance exits with Err("") after delivering its request.
pub fn start(play: bool) -> Result<Receiver<Event>, String> {
    let (events, receiver) = mpsc::channel();
    let (ready, status) = mpsc::channel();
    thread::Builder::new()
        .name("League Desk tray".to_owned())
        .spawn(move || {
            let (_instance, hwnd) = match setup(play, events) {
                Ok(pair) => pair,
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            WINDOW.store(hwnd, Ordering::Release);
            // SAFETY: this thread created the window and owns its message queue.
            unsafe {
                if ready.send(Ok(())).is_ok() {
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                if !WINDOW.swap(null_mut(), Ordering::AcqRel).is_null() {
                    DestroyWindow(hwnd);
                }
                UnregisterClassW(CLASS, GetModuleHandleW(null()));
            }
        })
        .map_err(|error| format!("Could not start the notification area worker. {error}"))?;
    status
        .recv()
        .map_err(|_| "The notification area worker stopped unexpectedly.")??;
    Ok(receiver)
}

fn setup(play: bool, events: Sender<Event>) -> Result<(Instance, HWND), String> {
    // SAFETY: all names are null-terminated constants. The process module owns
    // the registered class and the returned handle lives on this thread only.
    unsafe {
        let handle = CreateMutexW(null(), 0, INSTANCE_NAME);
        if handle.is_null() {
            return Err(format!(
                "Could not check for another instance. {}",
                std::io::Error::last_os_error()
            ));
        }
        let instance = Instance(handle);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err(relay(play));
        }
        let _ = EVENTS.with(|slot| slot.set(events));
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let module = GetModuleHandleW(null());
        let class = WNDCLASSW {
            hInstance: module,
            lpszClassName: CLASS,
            lpfnWndProc: Some(window_proc),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(format!(
                "Could not register the tray window. {}",
                std::io::Error::last_os_error()
            ));
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS,
            CLASS,
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            let error = std::io::Error::last_os_error();
            UnregisterClassW(CLASS, module);
            return Err(format!("Could not create the tray window. {error}"));
        }
        if !icon(hwnd, NIM_ADD) {
            DestroyWindow(hwnd);
            UnregisterClassW(CLASS, module);
            return Err("Windows could not add League Desk to the notification area.".into());
        }
        Ok((instance, hwnd))
    }
}

fn relay(play: bool) -> String {
    let action = if play { PLAY_MESSAGE } else { OPEN_MESSAGE };
    // A concurrent first launch may have claimed the mutex but not yet created its window.
    for _ in 0..40 {
        // SAFETY: the message contains no pointers or payload and the window is looked up afresh.
        unsafe {
            let hwnd = FindWindowW(CLASS, CLASS);
            if !hwnd.is_null() {
                let mut pid = 0;
                if GetWindowThreadProcessId(hwnd, &mut pid) != 0 && pid != 0 {
                    AllowSetForegroundWindow(pid);
                }
                if PostMessageW(hwnd, action, 0, 0) != 0 {
                    return String::new();
                }
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    "League Desk is already running but could not be reached.".into()
}

fn icon(hwnd: HWND, operation: u32) -> bool {
    let mut tooltip = [0u16; 128];
    let hint = if FRENCH.load(Ordering::Acquire) {
        "League Desk · Clic droit pour choisir un compte"
    } else {
        "League Desk · Right-click to choose an account"
    };
    for (out, ch) in tooltip.iter_mut().zip(hint.encode_utf16()) {
        *out = ch;
    }
    // SAFETY: resource 1 is the executable's icon. LoadIconW returns shared handles.
    unsafe {
        let mut image = LoadIconW(GetModuleHandleW(null()), 1usize as *const u16);
        if image.is_null() {
            image = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: ICON_MESSAGE,
            hIcon: image,
            szTip: tooltip,
            ..Default::default()
        };
        Shell_NotifyIconW(operation, &data) != 0
    }
}

fn emit(command: Event) {
    EVENTS.with(|slot| {
        if let Some(events) = slot.get() {
            let _ = events.send(command);
        }
    });
}

fn menu(hwnd: HWND) {
    // SAFETY: all menu labels live for the duration of TrackPopupMenu, and the menu
    // is destroyed after the selected command is returned, including cancellation.
    unsafe {
        let mut point = POINT::default();
        if GetCursorPos(&mut point) == 0 {
            return;
        }
        let popup = CreatePopupMenu();
        if popup.is_null() {
            return;
        }
        let [choose, open, quit] = if FRENCH.load(Ordering::Acquire) {
            [
                w!("Choisir un compte"),
                w!("Ouvrir le gestionnaire"),
                w!("Quitter League Desk"),
            ]
        } else {
            [
                w!("Choose account"),
                w!("Open manager"),
                w!("Quit League Desk"),
            ]
        };
        AppendMenuW(popup, MF_STRING, 1, choose);
        AppendMenuW(popup, MF_STRING, 2, open);
        AppendMenuW(popup, MF_SEPARATOR, 0, null());
        AppendMenuW(popup, MF_STRING, 3, quit);
        SetForegroundWindow(hwnd);
        let action = TrackPopupMenu(
            popup,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            point.x,
            point.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(popup);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        match action {
            1 => emit(Event::Play),
            2 => emit(Event::Open),
            3 => emit(Event::Quit),
            _ => {}
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        OPEN_MESSAGE => emit(Event::Open),
        PLAY_MESSAGE => emit(Event::Play),
        LANGUAGE_MESSAGE => {
            icon(hwnd, NIM_MODIFY);
        }
        ICON_MESSAGE => match lp as u32 {
            WM_LBUTTONUP => emit(Event::Open),
            WM_RBUTTONUP => menu(hwnd),
            _ => {}
        },
        WM_DESTROY => {
            icon(hwnd, NIM_DELETE);
            WINDOW.store(null_mut(), Ordering::Release);
            unsafe {
                PostQuitMessage(0);
            }
        }
        id if id != 0 && id == TASKBAR_CREATED.get() => {
            // Explorer restarted. Its previous icon list no longer exists.
            icon(hwnd, NIM_ADD);
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    0
}

/// Wait briefly for the owner thread to remove the icon before the process exits.
pub fn stop() {
    let hwnd = WINDOW.load(Ordering::Acquire);
    if !hwnd.is_null() {
        // SAFETY: WM_CLOSE carries no pointers. This is a bounded cross-thread send.
        unsafe {
            SendMessageTimeoutW(hwnd, WM_CLOSE, 0, 0, SMTO_ABORTIFHUNG, 1500, null_mut());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a Windows desktop with Explorer and briefly adds a tray icon"]
    fn secondary_launch_relays_both_commands_and_stop_removes_icon() {
        let receiver = start(false).unwrap();
        for (play, expected) in [(true, Event::Play), (false, Event::Open)] {
            assert!(start(play).unwrap_err().is_empty());
            assert_eq!(receiver.recv_timeout(Duration::from_secs(2)), Ok(expected));
        }
        stop();
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(2)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
    }
}
