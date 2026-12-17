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
// The official ZIP includes additional large artwork. The 2026-12 archive
// is 64,478,096 bytes. Keep individual file and decoded image limits separate.
const MAX_ARCHIVE: usize = 96 * 1024 * 1024;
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
    // A fixed buffer avoids a large allocation spike when checking the final byte.
    let mut reader = reader.take(max as u64 + 1);
    let mut chunk = [0u8; 16384];
    loop {
        let n = reader.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        if n > max - bytes.len() {
            return None;
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
    Some(bytes)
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
        save_png(&path, &bytes);
    }
    Some(bytes)
}

fn save_png(path: &Path, bytes: &[u8]) {
    let Some(parent) = path.parent() else { return };
    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    if fs::create_dir_all(parent).is_ok()
        && fs::write(&temp, bytes)
            .and_then(|_| fs::rename(&temp, path))
            .is_err()
    {
        let _ = fs::remove_file(temp);
    }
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

fn emblem_tier(stem: &str) -> Option<&'static str> {
    let name = stem.strip_prefix("Rank=")?;
    tier(name).filter(|tier| tier.eq_ignore_ascii_case(name))
}

// Read only bounded PNG entries in memory, never extract file paths to disk.
// Riot publishes the League tier artwork as a single archive.
fn league_emblems() -> std::collections::HashMap<&'static str, Vec<u8>> {
    use std::io::Cursor;
    let mut icons = std::collections::HashMap::new();
    let Some(bytes) = get(
        "https://static.developer.riotgames.com/docs/lol/ranked-emblems-latest.zip",
        MAX_ARCHIVE,
        60,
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
        // Do not mistake Tier Wings/Gold.png for the actual Rank=Gold.png.
        let Some(rank) = emblem_tier(stem) else {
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
            let bytes = png.into_inner();
            if !plausible_png(&bytes) {
                continue;
            }
            // One successful archive fetch supplies all ten ranks on subsequent launches.
            if let Some(dir) = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
            {
                save_png(
                    &dir.join("LeagueDesk")
                        .join("art")
                        .join(format!("league-{rank}.png")),
                    &bytes,
                );
            }
            icons.insert(rank, bytes);
        }
    }
    icons
}

fn emblem(rank: &'static str) -> Option<Vec<u8>> {
    static ICONS: LazyLock<std::collections::HashMap<&'static str, Vec<u8>>> =
        LazyLock::new(league_emblems);
    cached(&format!("league-{rank}.png"), || ICONS.get(rank).cloned())
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Asset {
    Profile(u32),
    Champion(String),
    Spell(&'static str),
    Tier(&'static str),
}
fn champion_icon(key: &str) -> Option<Vec<u8>> {
    if key.is_empty() || key.len() > 60 || !key.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    cached(&format!("champion-{key}.png"), || {
        static NAMES: LazyLock<Option<std::collections::HashMap<String, String>>> =
            LazyLock::new(|| {
                let bytes = download(
                    &format!("cdn/{}/data/en_US/champion.json", current_patch()),
                    2 * 1024 * 1024,
                )?;
                let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
                let mut names = std::collections::HashMap::new();
                for (id, info) in json["data"].as_object()? {
                    if !id.bytes().all(|c| c.is_ascii_alphanumeric()) {
                        continue;
                    }
                    for name in [id.as_str(), info["name"].as_str().unwrap_or(id)] {
                        names.insert(crate::stats::key(name), id.to_owned());
                    }
                }
                Some(names)
            });
        let id = NAMES.as_ref()?.get(key)?;
        download(
            &format!("cdn/{}/img/champion/{id}.png", current_patch()),
            MAX_BYTES,
        )
    })
}

pub fn spell_asset(name: &str) -> Option<Asset> {
    Some(Asset::Spell(match name {
        "Flash" => "SummonerFlash",
        "Exhaust" => "SummonerExhaust",
        "Heal" => "SummonerHeal",
        "Smite" => "SummonerSmite",
        "Barrier" => "SummonerBarrier",
        "Teleport" => "SummonerTeleport",
        "Ignite" => "SummonerDot",
        "Cleanse" => "SummonerBoost",
        "Ghost" => "SummonerHaste",
        "Mark" => "SummonerSnowball",
        _ => return None,
    }))
}
impl crate::Desk {
    pub(crate) fn spell(&self, name: &str, size: f32) -> iced::Element<'static, crate::Msg> {
        if let Some(icon) = spell_asset(name).and_then(|id| self.images.get(&id)) {
            return iced::widget::image(icon.clone())
                .width(size)
                .height(size)
                .into();
        }
        iced::widget::container(
            iced::widget::text(name.chars().take(1).collect::<String>()).size(12),
        )
        .center_x(size)
        .center_y(size)
        .into()
    }

    pub(crate) fn portrait(&self, name: &str, size: f32) -> iced::Element<'static, crate::Msg> {
        if let Some(icon) = self.images.get(&Asset::champion(name)) {
            return iced::widget::image(icon.clone())
                .width(size)
                .height(size)
                .into();
        }
        iced::widget::container(
            iced::widget::text(name.chars().take(2).collect::<String>().to_uppercase())
                .size((size * 0.36).min(16.)),
        )
        .center_x(size)
        .center_y(size)
        .into()
    }
}
impl Asset {
    pub fn champion(name: &str) -> Self {
        Self::Champion(crate::stats::key(name))
    }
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
                Asset::Spell(code) => cached(&format!("spell-{code}.png"), || {
                    download(
                        &format!("cdn/{}/img/spell/{code}.png", current_patch()),
                        MAX_BYTES,
                    )
                }),
                Asset::Champion(ref key) => champion_icon(key),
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
    fn league_archive_allows_large_download_but_only_rank_artwork() {
        assert!(MAX_ARCHIVE >= 64_478_096);
        assert!(MAX_ARCHIVE <= 96 * 1024 * 1024);
        assert_eq!(emblem_tier("Rank=Grandmaster"), Some("Grandmaster"));
        assert_eq!(emblem_tier("Rank=Gold"), Some("Gold"));
        assert_eq!(emblem_tier("Gold"), None);
        assert_eq!(emblem_tier("Rank=Gold Wings"), None);
        assert_eq!(read_limited(&[1, 2, 3][..], 3), Some(vec![1, 2, 3]));
        assert!(read_limited(&[1, 2, 3][..], 2).is_none());
    }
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
    fn champion_keys_are_normalized_and_reject_paths() {
        assert!(Asset::champion("Kai’Sa") == Asset::champion("Kaisa"));
        assert!(Asset::champion("MonkeyKing") == Asset::champion("Wukong"));
        assert!(champion_icon("../outside").is_none());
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
