//! Public Data Dragon images for background workers. Only the numeric catalogue
//! ID or an allowlisted tier is used. This client never receives a Riot token.
use reqwest::{blocking::Client, redirect::Policy, StatusCode};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Duration,
};

const CDN: &str = "https://ddragon.leagueoflegends.com";
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_SIDE: u32 = 1024;
const CACHE_TTL: Duration = Duration::from_secs(30 * 24 * 3600);

static CLIENT: LazyLock<Option<Client>> = LazyLock::new(|| {
    Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(6))
        .build()
        .ok()
});

fn read_limited(reader: impl Read, max: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(max as u64 + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() <= max).then_some(bytes)
}

fn download(path: &str, max: usize) -> Option<Vec<u8>> {
    get(&format!("{CDN}/{path}"), max, 6)
}
fn get(url: &str, max: usize, timeout: u64) -> Option<Vec<u8>> {
    let response = CLIENT
        .as_ref()?
        .get(url)
        .timeout(Duration::from_secs(timeout))
        .send()
        .ok()?;
    if response.status() != StatusCode::OK
        || response
            .content_length()
            .is_some_and(|len| len > max as u64)
    {
        return None;
    }
    read_limited(response, max)
}

fn valid_patch(s: &str) -> bool {
    s.split('.').count() == 3
        && s.split('.')
            .all(|part| (1..=4).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit()))
}

fn current_patch() -> &'static str {
    // The pinned patch is a known public release for a failed versions request.
    static PATCH: LazyLock<Option<String>> = LazyLock::new(|| {
        let json = download("api/versions.json", 128 * 1024)?;
        serde_json::from_slice::<Vec<String>>(&json)
            .ok()?
            .into_iter()
            .find(|p| valid_patch(p))
    });
    PATCH.as_deref().unwrap_or("16.24.1")
}

fn plausible_png(bytes: &[u8]) -> bool {
    if !(45..=MAX_BYTES).contains(&bytes.len())
        || !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
        || !bytes.ends_with(b"\0\0\0\0IEND\xaeB\x60\x82")
    {
        return false;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (1..=MAX_SIDE).contains(&width) && (1..=MAX_SIDE).contains(&height)
}

fn from_disk(path: &Path) -> Option<(Vec<u8>, bool)> {
    let file = File::open(path).ok()?;
    let age = file.metadata().ok()?.modified().ok()?.elapsed().ok()?;
    let bytes = read_limited(file, MAX_BYTES)?;
    plausible_png(&bytes).then_some((bytes, age < CACHE_TTL))
}

fn cached(name: &str, fetch: impl FnOnce() -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let path = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .map(|root| root.join("LeagueDesk").join("art").join(name));
    let stale = match path.as_deref().and_then(from_disk) {
        Some((bytes, true)) => return Some(bytes),
        Some((bytes, false)) => Some(bytes),
        None => None,
    };
    let Some(bytes) = fetch().filter(|b| plausible_png(b)) else {
        return stale;
    };
    if let Some(path) = path {
        let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        if fs::create_dir_all(path.parent()?).is_ok()
            && fs::write(&temp, &bytes)
                .and_then(|_| fs::rename(&temp, &path))
                .is_err()
        {
            let _ = fs::remove_file(temp);
        }
    }
    Some(bytes)
}

/// Public profile icon IDs come from the Summoner v4 response.
pub fn profile(id: u32) -> Option<Vec<u8>> {
    cached(&format!("profile-{id}.png"), || {
        download(
            &format!("cdn/{}/img/profileicon/{id}.png", current_patch()),
            MAX_BYTES,
        )
    })
}

fn tier(rank: &str) -> Option<&'static str> {
    let name = rank.split_whitespace().next()?;
    [
        "Iron",
        "Bronze",
        "Silver",
        "Gold",
        "Platinum",
        "Emerald",
        "Diamond",
        "Master",
        "Grandmaster",
        "Challenger",
    ]
    .into_iter()
    .find(|tier| tier.eq_ignore_ascii_case(name))
}

// Read only bounded PNG entries in memory, never extract file paths to disk.
// Riot publishes the League tier artwork as a single archive.
fn league_emblems() -> std::collections::HashMap<&'static str, Vec<u8>> {
    use std::io::Cursor;
    let mut icons = std::collections::HashMap::new();
    let Some(bytes) = get(
        "https://static.developer.riotgames.com/docs/lol/ranked-emblems-latest.zip",
        32 * 1024 * 1024,
        25,
    ) else {
        return icons;
    };
    let Ok(mut zip) = zip::ZipArchive::new(Cursor::new(bytes)) else {
        return icons;
    };
    for i in 0..zip.len().min(128) {
        let Ok(file) = zip.by_index(i) else { continue };
        if file.name().contains("__MACOSX") || file.size() > 8 * 1024 * 1024 {
            continue;
        }
        let Some(path) = file.enclosed_name() else {
            continue;
        };
        if !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("png"))
        {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(rank) = stem
            .split(|c: char| !c.is_ascii_alphabetic())
            .find_map(tier)
        else {
            continue;
        };
        if icons.contains_key(rank) {
            continue;
        }
        let Some(data) = read_limited(file, 8 * 1024 * 1024) else {
            continue;
        };
        let Ok((w, h)) =
            image::io::Reader::with_format(Cursor::new(&data), image::ImageFormat::Png)
                .into_dimensions()
        else {
            continue;
        };
        if w == 0 || h == 0 || w > 4096 || h > 4096 {
            continue;
        }
        let Ok(img) = image::load_from_memory_with_format(&data, image::ImageFormat::Png) else {
            continue;
        };
        let mut png = Cursor::new(Vec::new());
        if img
            .thumbnail(160, 160)
            .write_to(&mut png, image::ImageOutputFormat::Png)
            .is_ok()
        {
            icons.insert(rank, png.into_inner());
        }
    }
    icons
}

fn emblem(rank: &'static str) -> Option<Vec<u8>> {
    static ICONS: LazyLock<std::collections::HashMap<&'static str, Vec<u8>>> =
        LazyLock::new(league_emblems);
    cached(&format!("league-{rank}.png"), || ICONS.get(rank).cloned())
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Asset {
    Profile(u32),
    Tier(&'static str),
}
impl Asset {
    pub fn rank(a: &crate::Account) -> Option<Self> {
        tier(&a.rank).map(Self::Tier)
    }
    pub fn for_account(a: &crate::Account) -> impl Iterator<Item = Self> {
        a.icon_id
            .map(Self::Profile)
            .into_iter()
            .chain(Self::rank(a))
    }
}

pub fn worker(tx: std::sync::mpsc::Sender<crate::ResultMsg>) -> std::sync::mpsc::Sender<Asset> {
    let (send, recv) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        while let Ok(asset) = recv.recv() {
            let bytes = match asset {
                Asset::Profile(id) => profile(id),
                Asset::Tier(rank) => emblem(rank),
            };
            let handle = bytes.and_then(|data| {
                let img = image::load_from_memory_with_format(&data, image::ImageFormat::Png)
                    .ok()?
                    .thumbnail(160, 160)
                    .into_rgba8();
                Some(iced::widget::image::Handle::from_rgba(
                    img.width(),
                    img.height(),
                    img.into_raw(),
                ))
            });
            if tx.send(crate::ResultMsg::Artwork(asset, handle)).is_err() {
                break;
            }
        }
    });
    send
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_tiers_and_numeric_patches_are_used() {
        assert_eq!(tier("Diamond II"), Some("Diamond"));
        assert_eq!(tier(" GRANDMASTER "), Some("Grandmaster"));
        assert_eq!(tier("Challenger"), Some("Challenger"));
        assert_eq!(tier("Unranked"), None);
        assert_eq!(tier("Gold/../x"), None);
        assert!(valid_patch("16.24.1"));
        assert!(!valid_patch("16.24/../1"));
        assert!(!valid_patch("16..1"));
    }

    #[test]
    fn invalid_or_oversized_images_are_rejected() {
        assert!(read_limited(&[0_u8; 100][..], 99).is_none());
        assert!(!plausible_png(b"<html>404</html>"));
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend_from_slice(&128_u32.to_be_bytes());
        bytes.extend_from_slice(&128_u32.to_be_bytes());
        bytes.resize(50, 0);
        bytes.extend_from_slice(b"\0\0\0\0IEND\xaeB\x60\x82");
        assert!(plausible_png(&bytes));
        bytes[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(!plausible_png(&bytes));
        assert!(!plausible_png(&bytes[..22]));
    }
}
