//! Windows launcher integration. Account selection stays local. The Riot client
//! owns authentication and is launched with product arguments only.
use std::{
    env, fs,
    path::{Component, Path, PathBuf, Prefix},
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, LPARAM},
    System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    },
    UI::{
        Shell::ShellExecuteW,
        WindowsAndMessaging::{
            EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
            SetForegroundWindow, ShowWindowAsync, SW_RESTORE, SW_SHOWNORMAL,
        },
    },
};

const CLIENT: &str = "RiotClientServices.exe";
const LAUNCH_ARGS: [&str; 2] = [
    "--launch-product=league_of_legends",
    "--launch-patchline=live",
];

fn client_path(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    let path = Path::new(
        value
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(value),
    );
    // Neither a command line nor a network share is a local executable path.
    if !path.is_absolute()
        || !matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        || !path.file_name()?.to_str()?.eq_ignore_ascii_case(CLIENT)
    {
        return None;
    }
    Some(path.to_owned())
}

fn metadata_paths(contents: &str) -> Vec<PathBuf> {
    let Ok(data) =
        serde_json::from_str::<serde_json::Value>(contents.trim_start_matches('\u{feff}'))
    else {
        return vec![];
    };
    ["rc_live", "rc_default", "KeystoneLocationLiveWin"]
        .into_iter()
        .filter_map(|field| client_path(data.get(field)?.as_str()?))
        .collect()
}

pub fn discover() -> Option<String> {
    let metadata =
        PathBuf::from(env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into()))
            .join(r"Riot Games\RiotClientInstalls.json");
    let mut candidates = fs::read_to_string(metadata)
        .map(|s| metadata_paths(&s))
        .unwrap_or_default();
    for drive in ['C', 'D', 'E'] {
        candidates.push(PathBuf::from(format!(
            r"{drive}:\Riot Games\Riot Client\{CLIENT}"
        )));
    }
    for root in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(dir) = env::var_os(root) {
            candidates.push(
                PathBuf::from(dir)
                    .join(r"Riot Games\Riot Client")
                    .join(CLIENT),
            );
        }
    }
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .map(|path| path.display().to_string())
}

pub fn launch(path: &str) -> Result<(), String> {
    let discovered;
    let path = if path.trim().is_empty() {
        discovered = discover().ok_or(
            "Riot Client was not found. Set the path to RiotClientServices.exe in Settings.",
        )?;
        discovered.as_str()
    } else {
        path
    };
    let path = client_path(path)
        .filter(|file| file.is_file())
        .ok_or("Choose the full path to RiotClientServices.exe in Settings.")?;
    let mut command = Command::new(&path);
    if let Some(parent) = path.parent() {
        command.current_dir(parent);
    }
    command
        .args(LAUNCH_ARGS)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not launch Riot Client. {error}"))
}

pub fn portal() -> Result<(), String> {
    let url: Vec<u16> = "https://developer.riotgames.com/\0"
        .encode_utf16()
        .collect();
    // SAFETY: the URI is a static, null-terminated UTF-16 string for the duration of this call.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            url.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err("Could not open your browser. Go to https://developer.riotgames.com/".into())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Client {
    Riot,
    League,
    LeagueUx,
}

fn classify(name: &str) -> Option<Client> {
    if name.eq_ignore_ascii_case("LeagueClientUx.exe") {
        Some(Client::LeagueUx)
    } else if name.eq_ignore_ascii_case("LeagueClient.exe") {
        Some(Client::League)
    } else if name.eq_ignore_ascii_case("RiotClientUx.exe")
        || name.eq_ignore_ascii_case("Riot Client.exe")
        || name.eq_ignore_ascii_case(CLIENT)
    {
        Some(Client::Riot)
    } else {
        None
    }
}

fn clients() -> Vec<(u32, Client)> {
    let mut clients = Vec::new();
    // SAFETY: PROCESSENTRY32W is a plain C record with its required size initialized.
    // The snapshot is released on both empty and successful enumerations.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return clients;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            let name = entry
                .szExeFile
                .split(|&ch| ch == 0)
                .next()
                .unwrap_or_default();
            if let Some(client) = classify(&String::from_utf16_lossy(name)) {
                clients.push((entry.th32ProcessID, client));
            }
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    clients
}

/// A shared Riot process alone can indicate Valorant or a background update.
pub fn is_running() -> bool {
    clients().iter().any(|(_, client)| *client != Client::Riot)
}

struct Windows {
    clients: Vec<(u32, Client)>,
    best: Option<(Client, HWND)>,
}

unsafe extern "system" fn collect_window(hwnd: HWND, param: LPARAM) -> i32 {
    // SAFETY: EnumWindows runs synchronously with a pointer to a live Windows value.
    unsafe {
        let state = &mut *(param as *mut Windows);
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if let Some(&(_, client)) = state.clients.iter().find(|(id, _)| *id == pid) {
            if state.best.is_none_or(|(priority, _)| client > priority)
                && IsWindowVisible(hwnd) != 0
                && GetWindowTextLengthW(hwnd) > 0
            {
                state.best = Some((client, hwnd));
            }
        }
    }
    1
}

pub fn focus_client() -> bool {
    let mut state = Windows {
        clients: clients(),
        best: None,
    };
    // SAFETY: the callback borrows the state only until enumeration returns.
    // Windows may deny foreground activation, which we report to the caller.
    unsafe {
        EnumWindows(Some(collect_window), (&mut state as *mut Windows) as LPARAM);
        let Some((_, hwnd)) = state.best else {
            return false;
        };
        if IsIconic(hwnd) != 0 {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_league_triggers_the_picker() {
        for name in ["leagueclient.EXE", "LeagueClientUx.exe"] {
            assert!(matches!(
                classify(name),
                Some(Client::League | Client::LeagueUx)
            ));
        }
        assert!(matches!(classify("Riot Client.exe"), Some(Client::Riot)));
        for name in [
            CLIENT,
            "RiotClientUx.exe",
            "VALORANT.exe",
            "League of Legends.exe",
            "LeagueClientUxRender.exe",
        ] {
            assert!(matches!(classify(name), None | Some(Client::Riot)));
        }
    }

    #[test]
    fn metadata_prefers_live_and_handles_nonstandard_drives() {
        let paths = metadata_paths(
            r#"{
            "rc_default": "C:\\Riot Games\\Riot Client\\RiotClientServices.exe",
            "rc_live": "F:/Jeux/Riot Client/RiotClientServices.exe",
            "KeystoneLocationLiveWin": "C:/Riot Games/LeagueClient.exe"
        }"#,
        );
        assert_eq!(paths.len(), 2);
        assert_eq!(
            paths[0],
            Path::new("F:/Jeux/Riot Client/RiotClientServices.exe")
        );
        assert!(metadata_paths("invalid").is_empty());
    }

    #[test]
    fn explicit_paths_allow_spaces_but_not_commands() {
        assert!(client_path(r#""D:\Riot Games\Riot Client\RiotClientServices.exe""#).is_some());
        for path in [
            "RiotClientServices.exe",
            r"\\server\shared\RiotClientServices.exe",
            r"C:\RiotClientServices.exe --other",
            r"C:\SomethingElse.exe",
        ] {
            assert!(client_path(path).is_none());
        }
    }
}
