//! Limit form filling to a foreground window owned by the signed Riot UI.
//! No title matching, process memory access or Riot session file access.
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    mem::size_of,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    ptr::null,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, HWND, INVALID_HANDLE_VALUE},
    Security::{
        Cryptography::{CertGetNameStringW, CERT_NAME_SIMPLE_DISPLAY_TYPE},
        WinTrust::*,
    },
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    },
};

pub struct Client {
    pub window: HWND,
    pub pid: u32,
    _image: File,
    _process: Process,
}
struct Process(HANDLE);
impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: Process owns the non-null handle returned by OpenProcess.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

fn expected_location(image: &Path, services: &Path) -> bool {
    let Some(base) = services.parent() else {
        return false;
    };
    if !services.is_absolute()
        || !services
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("RiotClientServices.exe"))
    {
        return false;
    }
    [
        base.join("UX").join("RiotClientUx.exe"),
        base.join("RiotClientUx.exe"),
        base.join("RiotClientElectron").join("Riot Client.exe"),
    ]
    .iter()
    // Riot metadata can use '/' where Windows reports '\\'.
    .any(|p| {
        p.components()
            .map(|c| c.as_os_str().to_ascii_lowercase())
            .eq(image
                .components()
                .map(|c| c.as_os_str().to_ascii_lowercase()))
    })
}

fn is_publisher(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "riot games, inc." | "riot games, inc" | "riot games inc." | "riot games inc"
    )
}

fn verified_publisher(state: HANDLE) -> bool {
    if state.is_null() {
        return false;
    }
    // SAFETY: called only with the live state of a successful WinVerifyTrust.
    // The certificate and chain remain owned by the provider until CLOSE.
    unsafe {
        let data = WTHelperProvDataFromStateData(state);
        if data.is_null() {
            return false;
        }
        let signer = WTHelperGetProvSignerFromChain(data, 0, 0, 0);
        if signer.is_null() {
            return false;
        }
        let Some(cert) = WTHelperGetProvCertFromChain(signer, 0).as_ref() else {
            return false;
        };
        if cert.pCert.is_null() || cert.fTestCert != 0 || cert.fSelfSigned != 0 {
            return false;
        }
        let mut name = [0u16; 256];
        let count = CertGetNameStringW(
            cert.pCert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            null(),
            name.as_mut_ptr(),
            name.len() as u32,
        ) as usize;
        count > 1
            && count < name.len()
            && is_publisher(&String::from_utf16_lossy(&name[..count - 1]))
    }
}

fn signed_by_riot(path: &Path, file: &File) -> bool {
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: wide.as_ptr(),
        hFile: file.as_raw_handle(),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_DISABLE_MD2_MD4,
        ..Default::default()
    };
    let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: file, path, policy and the WINTRUST structures outlive both calls.
    unsafe {
        let status = WinVerifyTrust(
            INVALID_HANDLE_VALUE,
            &mut policy,
            std::ptr::addr_of_mut!(trust).cast(),
        );
        let valid = status == 0 && verified_publisher(trust.hWVTStateData);
        trust.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(
            INVALID_HANDLE_VALUE,
            &mut policy,
            std::ptr::addr_of_mut!(trust).cast(),
        );
        valid
    }
}

fn foreground() -> Option<(HWND, u32)> {
    // SAFETY: foreground HWND is borrowed. Stale handles fail the checks.
    unsafe {
        let window = GetForegroundWindow();
        let mut pid = 0;
        if window.is_null() || IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
            return None;
        }
        GetWindowThreadProcessId(window, &mut pid);
        (pid != 0).then_some((window, pid))
    }
}
impl Client {
    pub fn active(&self) -> bool {
        foreground() == Some((self.window, self.pid))
    }
    pub fn find(services: &Path) -> Result<Option<Self>, &'static str> {
        let Some((window, pid)) = foreground() else {
            return Ok(None);
        };
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        // SAFETY: the OS writes at most len UTF-16 units. No VM access rights.
        let process = unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return Ok(None);
            }
            let process = Process(handle);
            if QueryFullProcessImageNameW(process.0, 0, buf.as_mut_ptr(), &mut len) == 0 {
                return Ok(None);
            }
            process
        };
        let path = PathBuf::from(OsString::from_wide(&buf[..len as usize]));
        if !expected_location(&path, services) {
            return Ok(None);
        }
        let image = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .map_err(|_| "Cannot verify Riot Client. Fill the fields manually.")?;
        if !signed_by_riot(&path, &image) {
            return Err("Riot publisher verification failed. Autofill stopped.");
        }
        let client = Self {
            window,
            pid,
            _image: image,
            _process: process,
        };
        Ok(client.active().then_some(client))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_other_publishers() {
        assert!(is_publisher("Riot Games, Inc."));
        assert!(!is_publisher("Riot Games, Inc. Tools"));
        assert!(!is_publisher("Microsoft Windows"));
        assert!(!is_publisher(""));
    }
    #[test]
    fn restricts_to_selected_installation() {
        let path = Path::new(r"D:\Games\Riot Client\RiotClientServices.exe");
        assert!(expected_location(
            Path::new(r"D:\Games\Riot Client\UX\RiotClientUx.exe"),
            path
        ));
        assert!(expected_location(
            Path::new(r"D:\Games\Riot Client\RiotClientElectron\Riot Client.exe"),
            path
        ));
        assert!(expected_location(
            Path::new(r"D:\Games\Riot Client\RiotClientElectron\Riot Client.exe"),
            Path::new("D:/Games/Riot Client/RiotClientServices.exe")
        ));
        for file in [
            r"D:\Games\Riot Client\Riot Client.exe",
            r"D:\Games\Riot Client\RiotClientElectron\RiotClientServices.exe",
            r"E:\Games\Riot Client\RiotClientElectron\Riot Client.exe",
            r"D:\Games\Riot Client\UX\Other.exe",
            r"E:\Games\Riot Client\UX\RiotClientUx.exe",
            r"C:\Temp\RiotClientUx.exe",
        ] {
            assert!(!expected_location(Path::new(file), path));
        }
    }
    #[test]
    #[ignore = "requires an installed Riot Electron client, no launch or sign-in"]
    fn installed_electron_client_is_recognized() {
        let path = crate::launcher::discover().expect("Client installation required");
        let services = Path::new(&path);
        let image = services
            .parent()
            .unwrap()
            .join("RiotClientElectron")
            .join("Riot Client.exe");
        let file = File::open(&image).expect("Electron client required");
        assert!(expected_location(&image, services));
        assert!(signed_by_riot(&image, &file));
    }
    #[test]
    fn our_test_executable_is_not_a_signed_riot_client() {
        let path = std::env::current_exe().unwrap();
        assert!(!signed_by_riot(&path, &File::open(&path).unwrap()));
    }
}
