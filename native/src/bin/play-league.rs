#![windows_subsystem = "windows"]
// A portable shortcut. Keep this file and league-desk.exe together.
fn main() {
    let result = std::env::current_exe().and_then(|path| {
        std::process::Command::new(path.with_file_name("league-desk.exe"))
            .arg("--play")
            .spawn()
    });
    if result.is_err() {
        use windows_sys::{w, Win32::UI::WindowsAndMessaging::*};
        // SAFETY: both UTF-16 literals live until the process exits.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                w!("Placez Play League.exe et league-desk.exe dans le même dossier.\nKeep Play League.exe in the same folder as league-desk.exe."),
                w!("League Desk"),
                MB_ICONERROR,
            );
        }
    }
}
