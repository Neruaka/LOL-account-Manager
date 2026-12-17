use std::{
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::Duration,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{GlobalFree, HWND},
        System::{
            DataExchange::{
                CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard,
                RegisterClipboardFormatW, SetClipboardData,
            },
            Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE},
        },
        UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    },
};
use zeroize::{Zeroize, Zeroizing};

const CF_UNICODETEXT: u32 = 13;
static LAST_COPY: AtomicU32 = AtomicU32::new(0);

struct Clipboard;

impl Clipboard {
    fn open(owner: HWND) -> Result<Self, String> {
        for _ in 0..8 {
            if unsafe { OpenClipboard(owner) } != 0 {
                return Ok(Self);
            }
            thread::sleep(Duration::from_millis(10));
        }
        Err("Clipboard is busy. Please try again.".into())
    }

    fn put(&self, format: u32, words: &[u16]) -> Result<(), String> {
        const ERROR: &str = "Windows could not copy the selected field.";
        // SetClipboardData takes ownership of a movable allocation only on success.
        unsafe {
            let handle = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of_val(words));
            if handle.is_null() {
                return Err(ERROR.into());
            }
            let ptr = GlobalLock(handle).cast::<u16>();
            if ptr.is_null() {
                GlobalFree(handle);
                return Err(ERROR.into());
            }
            ptr.copy_from_nonoverlapping(words.as_ptr(), words.len());
            GlobalUnlock(handle);
            if SetClipboardData(format, handle).is_null() {
                let ptr = GlobalLock(handle).cast::<u16>();
                if !ptr.is_null() {
                    std::slice::from_raw_parts_mut(ptr, words.len()).zeroize();
                    GlobalUnlock(handle);
                }
                GlobalFree(handle);
                return Err(ERROR.into());
            }
        }
        Ok(())
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

pub fn copy(value: &str) -> Result<(), String> {
    if value.is_empty() || value.contains('\0') {
        return Err("Select a nonempty field without null characters.".into());
    }
    let mut pid = 0;
    let owner = unsafe { GetForegroundWindow() };
    unsafe { GetWindowThreadProcessId(owner, &mut pid) };
    if pid != std::process::id() {
        return Err("Bring League Desk to the front before copying.".into());
    }
    // This Windows format opts the entire item out of both history and cloud sync.
    let private =
        unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
    if private == 0 {
        return Err("Windows could not exclude this item from clipboard history.".into());
    }
    let sequence = {
        let clipboard = Clipboard::open(owner)?;
        if unsafe { EmptyClipboard() } == 0 {
            return Err("Windows could not prepare the clipboard.".into());
        }
        clipboard.put(private, &[0, 0])?;
        let text = Zeroizing::new(value.encode_utf16().chain([0]).collect::<Vec<_>>());
        clipboard.put(CF_UNICODETEXT, &text)?;
        let sequence = unsafe { GetClipboardSequenceNumber() };
        if sequence == 0 {
            unsafe { EmptyClipboard() };
            return Err("Windows could not track this clipboard item.".into());
        }
        LAST_COPY.store(sequence, Ordering::SeqCst);
        sequence
    };
    // The timer only keeps the sequence number, never a copy of the account field.
    thread::Builder::new()
        .spawn(move || {
            thread::sleep(Duration::from_secs(30));
            while !clear_if_current(sequence) {
                thread::sleep(Duration::from_millis(250));
            }
        })
        .map_err(|_| {
            clear_if_current(sequence);
            "Windows could not start the clipboard timer.".to_string()
        })?;
    Ok(())
}

pub fn clear() {
    clear_if_current(LAST_COPY.load(Ordering::SeqCst));
}

fn clear_if_current(expected: u32) -> bool {
    if expected == 0 || LAST_COPY.load(Ordering::SeqCst) != expected {
        return true;
    }
    let Ok(_clipboard) = Clipboard::open(null_mut()) else {
        return false;
    };
    // Check under the clipboard lock to exclude a copy between check and clear.
    let actual = unsafe { GetClipboardSequenceNumber() };
    if actual == expected && unsafe { EmptyClipboard() } == 0 {
        return false;
    }
    let _ = LAST_COPY.compare_exchange(expected, 0, Ordering::SeqCst, Ordering::SeqCst);
    true
}
