//! User-requested desktop shortcut to the local account picker.
use std::{
    env,
    ffi::OsString,
    fs,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    core::{w, Interface, HSTRING},
    Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::MoveFileW,
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{
            FOLDERID_Desktop, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
        },
    },
};

const NAME: &str = "League Desk - Play.lnk";
const DESKTOP_ERROR: &str = "Could not locate the Windows desktop.";
const EXE_ERROR: &str = "Could not locate League Desk.";
const EXISTS: &str = "A file named League Desk - Play.lnk already exists on your desktop.";
const CREATE_ERROR: &str = "Could not create the desktop shortcut.";

pub fn create() -> Result<PathBuf, String> {
    // The calling UI or worker thread may already use a different apartment.
    std::thread::Builder::new()
        .name("League Desk shortcut".into())
        .spawn(|| {
            let _com = Apartment::new()?;
            create_in(&desktop()?)
        })
        .map_err(|_| CREATE_ERROR)?
        .join()
        .map_err(|_| CREATE_ERROR)?
}

struct Apartment;

impl Apartment {
    fn new() -> Result<Self, String> {
        // SAFETY: the matching guard is dropped on this thread after all COM objects.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|_| CREATE_ERROR)?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn desktop() -> Result<PathBuf, String> {
    // SAFETY: the known-folder path belongs to the current user, including
    // redirected desktops. Copy the UTF-16 data before freeing the shell allocation.
    unsafe {
        let value = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, HANDLE::default())
            .map_err(|_| DESKTOP_ERROR)?;
        let path = PathBuf::from(OsString::from_wide(value.as_wide()));
        CoTaskMemFree(Some(value.0.cast()));
        if !path.is_absolute() {
            return Err(DESKTOP_ERROR.into());
        }
        Ok(path)
    }
}

fn save_link(file: &Path, exe: &Path) -> windows::core::Result<()> {
    let target = HSTRING::from(exe);
    // SAFETY: this thread has an active apartment. All strings remain valid
    // during their calls. The shell objects are released before publishing.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&target)?;
        link.SetArguments(w!("--play"))?;
        link.SetIconLocation(&target, 0)?;
        if let Some(parent) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(parent))?;
        }
        let persist: IPersistFile = link.cast()?;
        persist.Save(&HSTRING::from(file), true)
    }
}

fn create_in(folder: &Path) -> Result<PathBuf, String> {
    let target = env::current_exe().map_err(|_| EXE_ERROR)?;
    let destination = folder.join(NAME);
    // IPersistFile::Save can replace existing files. Save inside a fresh directory
    // on the same volume, then use a non-replacing move even for simultaneous clicks.
    let staging = folder.join(format!(".league-desk-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&staging).map_err(|_| CREATE_ERROR)?;
    let file = staging.join(NAME);
    let result = save_link(&file, &target).and_then(|_| {
        // SAFETY: both owned paths are valid UTF-16 strings for the call.
        unsafe {
            MoveFileW(
                &HSTRING::from(file.as_path()),
                &HSTRING::from(destination.as_path()),
            )
        }
    });
    if result.is_err() {
        let _ = fs::remove_file(&file);
    }
    let _ = fs::remove_dir(&staging);
    match result {
        Ok(()) => Ok(destination),
        Err(_) if destination.symlink_metadata().is_ok() => Err(EXISTS.into()),
        Err(_) => Err(CREATE_ERROR.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::STGM_READ;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let folder = env::temp_dir().join(format!("Bureau été 遊 {}", uuid::Uuid::new_v4()));
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_file(self.0.join(NAME));
            let _ = fs::remove_dir(&self.0);
        }
    }

    fn decode(value: &[u16]) -> OsString {
        OsString::from_wide(value.split(|&v| v == 0).next().unwrap())
    }

    #[test]
    fn saved_link_targets_current_executable_and_opens_picker() {
        let _com = Apartment::new().unwrap();
        let folder = Scratch::new();
        let path = create_in(&folder.0).unwrap();
        assert_eq!(path, folder.0.join(NAME));
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
        let exe = env::current_exe().unwrap();
        // Read the file back via ShellLink, without ever executing it.
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let persist: IPersistFile = link.cast().unwrap();
            persist
                .Load(&HSTRING::from(path.as_path()), STGM_READ)
                .unwrap();
            let mut buffer = vec![0; 32768];
            link.GetPath(&mut buffer, std::ptr::null_mut(), 0).unwrap();
            assert_eq!(
                Path::new(&decode(&buffer)).canonicalize().unwrap(),
                exe.canonicalize().unwrap()
            );
            link.GetArguments(&mut buffer).unwrap();
            assert_eq!(decode(&buffer), "--play");
            let mut index = -1;
            link.GetIconLocation(&mut buffer, &mut index).unwrap();
            assert_eq!(index, 0);
            assert_eq!(
                Path::new(&decode(&buffer)).canonicalize().unwrap(),
                exe.canonicalize().unwrap()
            );
        }
    }

    #[test]
    fn existing_file_survives_collision() {
        let _com = Apartment::new().unwrap();
        let folder = Scratch::new();
        let original = folder.0.join(NAME);
        fs::write(&original, b"preserve me").unwrap();
        assert_eq!(create_in(&folder.0).unwrap_err(), EXISTS);
        assert_eq!(fs::read(original).unwrap(), b"preserve me");
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }
}
