//! Blocking Riot requests. Call only from the background worker.
use crate::model::{Account, Live, LivePlayer, Match};
use crate::scout::Standing;
use crate::stats::{self, Cursor, Mastery, Record};
use chrono::{DateTime, Utc};
use reqwest::{blocking::Client, header::HeaderValue, redirect::Policy, StatusCode};
use serde::{de::DeserializeOwned, Deserialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicU64, Ordering},
        LazyLock, Mutex,
    },
    time::{Duration, Instant},
};
use urlencoding::encode;

pub const DENIED: &str = "Riot denied access. Check your API key, expiration and permissions.";

struct Routes {
    platform: String,
    regional: &'static str,
}

impl Routes {
    fn new(region: &str) -> Result<Self, String> {
        // Never put an arbitrary user-supplied hostname next to an API token.
        let platform = region.trim().to_ascii_lowercase();
        let regional = match platform.as_str() {
            "euw1" | "eun1" | "tr1" | "ru" | "me1" => "europe",
            "na1" | "br1" | "la1" | "la2" => "americas",
            "kr" | "jp1" => "asia",
            "oc1" | "sg2" | "tw2" | "vn2" | "ph2" | "th2" => "sea",
            _ => return Err("Choose a supported League region.".into()),
        };
        Ok(Self { platform, regional })
    }
}

#[derive(Default)]
struct Limit {
    calls: VecDeque<Instant>,
    pause: Option<Instant>,
}

impl Limit {
    fn blocked_for(&self, now: Instant) -> Duration {
        let server = self.pause.unwrap_or(now);
        let local = if self.calls.len() >= 100 {
            self.calls[0] + Duration::from_secs(120)
        } else {
            now
        };
        server.max(local).saturating_duration_since(now)
    }

    fn reserve(&mut self, now: Instant) -> Result<Duration, String> {
        if let Some(until) = self.pause.filter(|until| *until > now) {
            return Err(cooldown(until - now));
        }
        let window = Duration::from_secs(120);
        while self
            .calls
            .front()
            .is_some_and(|t| now.duration_since(*t) >= window)
        {
            self.calls.pop_front();
        }
        if self.calls.len() >= 100 {
            return Err(cooldown(self.calls[0] + window - now));
        }
        if let Some(t) = self.calls.iter().rev().nth(19) {
            let delay = (*t + Duration::from_secs(1)).saturating_duration_since(now);
            if !delay.is_zero() {
                return Ok(delay);
            }
        }
        self.calls.push_back(now);
        Ok(Duration::ZERO)
    }
}

fn request_failure(
    status: StatusCode,
    retry_after: Option<&HeaderValue>,
    limits: &Mutex<Limit>,
    now: Instant,
) -> String {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => DENIED.into(),
        StatusCode::TOO_MANY_REQUESTS => {
            let seconds = retry_after
                .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
                .unwrap_or(120)
                .clamp(1, 86_400);
            let delay = Duration::from_secs(seconds);
            let Ok(mut limit) = limits.lock() else {
                return "Rate limiter unavailable.".into();
            };
            limit.pause = limit.pause.max(Some(now + delay));
            cooldown(limit.blocked_for(now))
        }
        _ => format!(
            "Riot service returned HTTP {}. Try again later.",
            status.as_u16()
        ),
    }
}

fn cooldown(delay: Duration) -> String {
    format!(
        "Riot request limit reached. Retry in {} s.",
        delay.as_secs_f64().ceil() as u64
    )
}

static LIMIT: LazyLock<Mutex<Limit>> = LazyLock::new(Default::default);
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn cancel_sync() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

pub fn sync_wait() -> u64 {
    LIMIT
        .lock()
        .map(|limit| limit.blocked_for(Instant::now()).as_secs_f64().ceil() as u64)
        .unwrap_or_default()
}
static HTTP: LazyLock<Result<Client, String>> = LazyLock::new(|| {
    Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| "Unable to initialize the network client.".into())
});

struct Api {
    generation: Option<u64>,
    key: HeaderValue,
    routes: Routes,
    client: &'static Client,
}

impl Api {
    fn new(key: &str, region: &str) -> Result<Self, String> {
        if key.trim().is_empty() {
            return Err("Add a Riot API key in Settings first.".into());
        }
        let mut key =
            HeaderValue::from_str(key.trim()).map_err(|_| "Invalid Riot API key format.")?;
        key.set_sensitive(true);
        Ok(Self {
            generation: None,
            key,
            routes: Routes::new(region)?,
            client: HTTP.as_ref().map_err(Clone::clone)?,
        })
    }

    fn queued(key: &str, region: &str) -> Result<Self, String> {
        let mut api = Self::new(key, region)?;
        api.generation = Some(GENERATION.load(Ordering::SeqCst));
        Ok(api)
    }

    fn get<T: DeserializeOwned>(&self, host: &str, path: &str) -> Result<Option<T>, String> {
        // Wait inside the background worker and retry just the interrupted
        // request. Live roster and key checks still return immediately on 429.
        for retry in 0..=3 {
            let result = self.request(host, path);
            if retry == 3
                || self.generation.is_none()
                || !result
                    .as_ref()
                    .is_err_and(|e| e.starts_with("Riot request limit reached."))
            {
                return result;
            }
        }
        unreachable!()
    }

    fn request<T: DeserializeOwned>(&self, host: &str, path: &str) -> Result<Option<T>, String> {
        loop {
            if self
                .generation
                .is_some_and(|g| g != GENERATION.load(Ordering::SeqCst))
            {
                return Err("Sync cancelled.".into());
            }
            let delay = {
                let mut limit = LIMIT.lock().map_err(|_| "Rate limiter unavailable.")?;
                let now = Instant::now();
                let wait = limit.blocked_for(now);
                if self.generation.is_some() && !wait.is_zero() {
                    wait.min(Duration::from_secs(1))
                } else {
                    limit.reserve(now)?
                }
            };
            if delay.is_zero() {
                break;
            }
            std::thread::sleep(delay);
        }
        let response = self
            .client
            .get(format!("https://{host}.api.riotgames.com/{path}"))
            .header("X-Riot-Token", self.key.clone())
            .send()
            .map_err(|_| "Could not reach Riot. Check your connection and try again.")?;
        match response.status() {
            StatusCode::OK => response
                .json()
                .map(Some)
                .map_err(|_| "Riot returned data in an unexpected format.".into()),
            StatusCode::NOT_FOUND => Ok(None),
            status => Err(request_failure(
                status,
                response.headers().get("Retry-After"),
                &LIMIT,
                Instant::now(),
            )),
        }
    }

    fn rank(&self, puuid: &str) -> Result<(Standing, i32), String> {
        let entries = self
            .get::<Vec<LeagueEntry>>(
                &self.routes.platform,
                &format!("lol/league/v4/entries/by-puuid/{}", encode(puuid)),
            )?
            .ok_or("Rank unavailable. Verify the account region.")?;
        Ok(solo_rank(entries))
    }
}

pub fn validate(key: &str, region: &str) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Platform {
        id: String,
    }
    let api = Api::new(key, region)?;
    api.get::<Platform>(&api.routes.platform, "lol/status/v4/platform-data")?
        .filter(|status| !status.id.is_empty())
        .map(|_| ())
        .ok_or_else(|| "Unable to validate this key for the selected region.".into())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LeagueEntry {
    queue_type: String,
    tier: String,
    rank: String,
    league_points: i32,
    wins: Option<u32>,
    losses: Option<u32>,
}

fn solo_rank(entries: Vec<LeagueEntry>) -> (Standing, i32) {
    let Some(solo) = entries
        .into_iter()
        .find(|e| e.queue_type == "RANKED_SOLO_5x5")
    else {
        return (
            Standing {
                rank: "Unranked".into(),
                solo: None,
            },
            0,
        );
    };
    let mut label = solo.tier.to_ascii_lowercase();
    if let Some(first) = label.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    if !matches!(label.as_str(), "Master" | "Grandmaster" | "Challenger") {
        label.push(' ');
        label.push_str(&solo.rank);
    }
    (
        Standing {
            rank: label,
            solo: solo.wins.zip(solo.losses),
        },
        solo.league_points,
    )
}

pub(crate) fn queue(id: i32) -> String {
    match id {
        400 => "Normal Draft",
        420 => "Ranked Solo/Duo",
        430 => "Normal Blind",
        440 => "Ranked Flex",
        450 => "ARAM",
        0 => "Custom",
        480 => "Swiftplay",
        490 => "Quickplay",
        700 => "Clash",
        720 => "ARAM Clash",
        800 | 810 | 820 | 830 | 840 | 850 | 870 | 880 | 890 => "Co-op vs AI",
        900 => "ARURF",
        910 => "Ascension",
        920 => "Poro King",
        940 => "Nexus Siege",
        950 | 960 => "Doom Bots",
        1020 => "One for All",
        1200 | 1300 => "Nexus Blitz",
        1400 => "Ultimate Spellbook",
        1810 | 1820 | 1830 | 1840 => "Swarm",
        1900 => "URF",
        2000 | 2010 | 2020 => "Tutorial",
        2300 => "Brawl",
        2400 => "ARAM · Mayhem",
        1700 | 1710 => "Arena",
        _ => return format!("Queue {id}"),
    }
    .into()
}

#[derive(Deserialize)]
struct MatchResponse {
    info: MatchInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MatchInfo {
    queue_id: i32,
    game_type: Option<String>,
    game_duration: i64,
    game_version: Option<String>,
    game_start_timestamp: Option<i64>,
    game_end_timestamp: Option<i64>,
    participants: Vec<Performance>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Performance {
    puuid: String,
    champion_name: String,
    kills: i32,
    deaths: i32,
    assists: i32,
    win: bool,
}

impl MatchInfo {
    fn public_result(self, id: String, puuid: &str) -> Option<Match> {
        // Never show custom games or a match with no known public queue.
        if self.queue_id <= 0
            || !self
                .game_type
                .as_deref()
                .is_some_and(|t| t.eq_ignore_ascii_case("MATCHED_GAME"))
        {
            return None;
        }
        self.for_player(id, puuid)
    }

    fn patch(&self) -> Option<(i32, i32)> {
        let mut parts = self.game_version.as_deref()?.split('.');
        Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
    }

    fn season(&self) -> Option<i32> {
        let (major, _) = self.patch()?;
        (11..=99).contains(&major).then_some(2010 + major)
    }

    fn for_player(self, id: String, puuid: &str) -> Option<Match> {
        // Match v5 changed duration units in 11.20. Older payloads may
        // also omit the end timestamp.
        let seconds = if self.patch().is_some_and(|version| version < (11, 20)) {
            self.game_duration / 1_000
        } else {
            self.game_duration
        }
        .max(0);
        let end = self.game_end_timestamp.or_else(|| {
            self.game_start_timestamp?
                .checked_add(seconds.checked_mul(1_000)?)
        });
        let p = self.participants.into_iter().find(|p| p.puuid == puuid)?;
        Some(Match {
            id,
            queue: queue(self.queue_id),
            champion: p.champion_name,
            win: p.win,
            kills: p.kills,
            deaths: p.deaths,
            assists: p.assists,
            seconds,
            ended: end
                .and_then(DateTime::<Utc>::from_timestamp_millis)
                .map(|t| t.to_rfc3339())
                .unwrap_or_default(),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MasteryEntry {
    champion_id: i32,
    champion_level: u32,
    champion_points: u64,
}

fn collect_masteries(record: &mut Record, entries: Vec<MasteryEntry>, names: &Champions) {
    for entry in entries {
        if let Some(name) = names.get(&entry.champion_id) {
            record.masteries.insert(
                stats::key(name),
                Mastery {
                    level: entry.champion_level,
                    points: entry.champion_points,
                },
            );
        }
    }
}

fn detail(api: &Api, id: &str, puuid: &str, delta: &mut Record) -> Result<Option<Match>, String> {
    let response = api.get::<MatchResponse>(
        api.routes.regional,
        &format!("lol/match/v5/matches/{}", encode(id)),
    )?;
    let Some(response) = response else {
        return Ok(None);
    };
    let season = response.info.season();
    let game = response.info.for_player(id.into(), puuid);
    if let Some(game) = game.as_ref() {
        delta.capture_one(game, season);
    }
    Ok(game)
}

fn history(
    previous: &[Match],
    ids: Vec<String>,
    mut fetch: impl FnMut(&str) -> Result<Option<Match>, String>,
) -> Result<Vec<Match>, String> {
    let mut matches = Vec::new();
    for id in ids {
        if matches.iter().any(|m: &Match| m.id == id) {
            continue;
        }
        if let Some(cached) = previous.iter().find(|m| m.id == id) {
            matches.push(cached.clone());
        } else if let Some(new) = fetch(&id)? {
            matches.push(new);
        }
    }
    for old in previous {
        if matches.len() >= 100 {
            break;
        }
        if !matches.iter().any(|m| m.id == old.id) {
            matches.push(old.clone());
        }
    }
    Ok(matches)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Summoner {
    puuid: String,
    profile_icon_id: Option<u32>,
}

pub fn sync(key: &str, account: &Account) -> Result<Account, String> {
    #[derive(Deserialize)]
    struct Identity {
        puuid: String,
    }
    let api = Api::queued(key, &account.region)?;
    let regional = api.routes.regional;
    let who = api
        .get::<Identity>(
            regional,
            &format!(
                "riot/account/v1/accounts/by-riot-id/{}/{}",
                encode(account.name.trim()),
                encode(account.tag.trim())
            ),
        )?
        .filter(|who| !who.puuid.is_empty())
        .ok_or("Riot ID not found. Check name and tag.")?;
    let puuid = encode(&who.puuid);
    let summoner = api
        .get::<Summoner>(
            &api.routes.platform,
            &format!("lol/summoner/v4/summoners/by-puuid/{puuid}"),
        )?
        .filter(|s| s.puuid == who.puuid)
        .ok_or("No League profile was found on the selected server.")?;
    let (standing, lp) = api.rank(&who.puuid)?;
    let ids = api
        .get::<Vec<String>>(
            regional,
            &format!("lol/match/v5/matches/by-puuid/{puuid}/ids?start=0&count=20"),
        )?
        .ok_or("Match history unavailable.")?;
    let previous = if account.puuid == who.puuid {
        account.matches.as_slice()
    } else {
        &[]
    };
    let mut record = Record::default();
    let matches = history(previous, ids, |id| {
        detail(&api, id, &who.puuid, &mut record)
    })?;
    // Mastery is optional. A missing endpoint or catalogue must not discard
    // a successful rank/history sync or erase the last available snapshot.
    if let Ok(Some(entries)) = api.get::<Vec<MasteryEntry>>(
        &api.routes.platform,
        &format!("lol/champion-mastery/v4/champion-masteries/by-puuid/{puuid}"),
    ) {
        collect_masteries(&mut record, entries, &champions(api.client));
    }
    Ok(Account {
        rank: standing.rank,
        lp,
        matches,
        record,
        icon_id: summoner.profile_icon_id.or_else(|| {
            if account.puuid == who.puuid {
                account.icon_id
            } else {
                None
            }
        }),
        puuid: who.puuid,
        last_sync: Utc::now().to_rfc3339(),
        ..account.clone()
    })
}

const ID_PAGE: usize = 100;
const DETAIL_BATCH: usize = 20;

// Advance by the number of IDs consumed, including duplicates. Keep the
// original through date so games played later cannot shift page boundaries.
fn older_page(
    known: &Record,
    mut cursor: Cursor,
    mut list: impl FnMut(Cursor) -> Result<Vec<String>, String>,
    mut fetch: impl FnMut(&str, &mut Record) -> Result<(), String>,
) -> Result<Record, String> {
    let mut delta = Record::default();
    let mut seen = std::collections::HashSet::new();
    // Bound the number of list requests even if the entire local history
    // has already been imported and contains thousands of entries.
    for _ in 0..2 {
        if cursor.done || seen.len() == DETAIL_BATCH {
            break;
        }
        let ids = list(cursor)?;
        let count = ids.len();
        let mut consumed = 0;
        for id in ids {
            if seen.len() == DETAIL_BATCH {
                break;
            }
            consumed += 1;
            if !id.trim().is_empty() && !known.known_game(&id) && seen.insert(id.clone()) {
                fetch(&id, &mut delta)?;
            }
        }
        cursor.offset = cursor
            .offset
            .checked_add(consumed)
            .ok_or("Match history unavailable.")?;
        cursor.done = consumed == count && count < ID_PAGE;
    }
    delta.cursor = Some(cursor);
    Ok(delta)
}

pub fn older(key: &str, account: &Account) -> Result<Account, String> {
    if account.puuid.is_empty() {
        return Err("Match history unavailable.".into());
    }
    let api = Api::queued(key, &account.region)?;
    let puuid = encode(&account.puuid);
    let cursor = account.record.cursor.unwrap_or(Cursor {
        through: Utc::now().timestamp(),
        offset: 0,
        done: false,
    });
    let record = older_page(
        &account.record,
        cursor,
        |c| {
            api.get::<Vec<String>>(
                api.routes.regional,
                &format!(
                    "lol/match/v5/matches/by-puuid/{puuid}/ids?start={}&count={ID_PAGE}&endTime={}",
                    c.offset, c.through
                ),
            )?
            .ok_or_else(|| "Match history unavailable.".into())
        },
        |id, delta| detail(&api, id, &account.puuid, delta).map(|_| ()),
    )?;
    // Only the delta is applied by the UI. Neither the recent cache nor
    // rank/LP and the latest successful sync timestamp should change.
    Ok(Account {
        id: account.id.clone(),
        region: account.region.clone(),
        name: account.name.clone(),
        tag: account.tag.clone(),
        puuid: account.puuid.clone(),
        record,
        ..Default::default()
    })
}

type Game = crate::scout::Game;

type Champions = HashMap<i32, String>;

fn fetch_champions(client: &Client) -> Option<Champions> {
    #[derive(Deserialize)]
    struct Index {
        data: HashMap<String, Champion>,
    }
    #[derive(Deserialize)]
    struct Champion {
        key: String,
        name: String,
    }

    // Data Dragon is public. Do not send the Riot API header to this host.
    let base = "https://ddragon.leagueoflegends.com";
    let versions: Vec<String> = client
        .get(format!("{base}/api/versions.json"))
        .timeout(Duration::from_secs(3))
        .send()
        .ok()?
        .json()
        .ok()?;
    let current = encode(versions.first()?);
    let index: Index = client
        .get(format!("{base}/cdn/{current}/data/en_US/champion.json"))
        .timeout(Duration::from_secs(4))
        .send()
        .ok()?
        .json()
        .ok()?;
    Some(
        index
            .data
            .into_values()
            .filter_map(|c| Some((c.key.parse().ok()?, c.name)))
            .collect(),
    )
}

fn champions(client: &Client) -> Champions {
    static CACHE: LazyLock<Mutex<Option<(Instant, Champions)>>> = LazyLock::new(Default::default);
    let Ok(mut cache) = CACHE.lock() else {
        return Champions::new();
    };
    if let Some((until, names)) = cache.as_ref() {
        if *until > Instant::now() {
            return names.clone();
        }
    }
    let (names, ttl) = match fetch_champions(client) {
        Some(names) => (names, 43_200),
        None => (
            cache.take().map(|(_, names)| names).unwrap_or_default(),
            300,
        ),
    };
    *cache = Some((Instant::now() + Duration::from_secs(ttl), names.clone()));
    names
}

fn opponent_rank(api: &Api, puuid: &str) -> Standing {
    type Ranks = HashMap<(String, String), (Instant, Standing)>;
    static CACHE: LazyLock<Mutex<Ranks>> = LazyLock::new(Default::default);
    let key = (api.routes.platform.clone(), puuid.to_string());
    if let Ok(mut cache) = CACHE.lock() {
        cache.retain(|_, (time, _)| time.elapsed() < Duration::from_secs(6 * 3600));
        if let Some((_, rank)) = cache.get(&key) {
            return rank.clone();
        }
    }
    let Ok((rank, _)) = api.rank(puuid) else {
        return Standing {
            rank: "Unknown".into(),
            solo: None,
        };
    };
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(key, (Instant::now(), rank.clone()));
    }
    rank
}

// Short-lived and deliberately separate from every account's personal record.
type RecentCache = HashMap<(String, String), (Instant, Vec<Match>)>;
static RECENT: LazyLock<Mutex<RecentCache>> = LazyLock::new(Default::default);

fn visible_id(player: &LivePlayer) -> Option<&str> {
    if player.bot || !crate::scout::public_name(&player.name) {
        return None;
    }
    player
        .public_puuid
        .as_deref()
        .filter(|s| !s.trim().is_empty())
}

fn restore_recent(platform: &str, game: &mut Live) {
    if let Ok(mut cache) = RECENT.lock() {
        cache.retain(|_, (time, _)| time.elapsed() < Duration::from_secs(300));
        for player in game.teams.iter_mut().flat_map(|t| t.players.iter_mut()) {
            if let Some(id) = visible_id(player) {
                player.recent = cache
                    .get(&(platform.into(), id.into()))
                    .map(|(_, matches)| matches.clone());
            }
        }
    }
}

// Explicit request only. Avoid waiting through a long rate limit for a
// transient roster and never reveal identifiers in the returned errors.
pub fn recent(key: &str, region: &str, player: &LivePlayer) -> Result<Vec<Match>, String> {
    let puuid = visible_id(player).ok_or("Match history unavailable.")?;
    let api = Api::new(key, region)?;
    let regional = api.routes.regional;
    let ids = api
        .get::<Vec<String>>(
            regional,
            &format!(
                "lol/match/v5/matches/by-puuid/{}/ids?start=0&count=3",
                encode(puuid)
            ),
        )?
        .ok_or("Match history unavailable.")?;
    let mut matches: Vec<Match> = Vec::new();
    for id in ids.into_iter().take(3) {
        if id.is_empty() || matches.iter().any(|m| m.id == id) {
            continue;
        }
        if let Some(game) = api
            .get::<MatchResponse>(regional, &format!("lol/match/v5/matches/{}", encode(&id)))?
            .and_then(|r| r.info.public_result(id, puuid))
        {
            matches.push(game);
        }
    }
    if let Ok(mut cache) = RECENT.lock() {
        cache.insert(
            (api.routes.platform, puuid.into()),
            (Instant::now(), matches.clone()),
        );
    }
    Ok(matches)
}

pub fn live(key: &str, account: &Account) -> Result<Option<Live>, String> {
    if account.puuid.is_empty() {
        return Err("Sync this account to enable live tracking.".into());
    }
    let api = Api::new(key, &account.region)?;
    // Spectator v5 retained the by-summoner path but expects the encrypted PUUID.
    let game = api.get::<Game>(
        &api.routes.platform,
        &format!(
            "lol/spectator/v5/active-games/by-summoner/{}",
            encode(&account.puuid)
        ),
    )?;
    game.filter(|g| !g.is_tft())
        .map(|g| {
            let mut game = g.summary(&account.puuid, &champions(api.client), |id| {
                opponent_rank(&api, id)
            })?;
            restore_recent(&api.routes.platform, &mut game);
            Ok(game)
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn previous_pages_anchor_offsets_and_merge_into_the_archive() {
        let mut record = Record::default();
        record.observe("Soraka");
        for id in 0..100 {
            record.capture(&[Match {
                id: id.to_string(),
                champion: "Vi".into(),
                ..Default::default()
            }]);
        }
        let cursor = Cursor {
            through: 17,
            offset: 0,
            done: false,
        };
        let list = |c: Cursor| {
            assert_eq!(c.through, 17);
            Ok((c.offset..125)
                .take(100)
                .map(|id| id.to_string())
                .collect::<Vec<_>>())
        };
        let fetch = |id: &str, delta: &mut Record| {
            assert!(id.parse::<usize>().unwrap() >= 100);
            delta.capture(&[Match {
                id: id.into(),
                champion: "Evelynn".into(),
                win: true,
                ..Default::default()
            }]);
            Ok(())
        };
        let first = older_page(&record, cursor, list, fetch).unwrap();
        assert_eq!(first.totals(), (20, 20));
        assert_eq!(first.cursor.unwrap().offset, 120);
        assert!(!first.exhausted());
        record.merge_sync(first);
        let mut record: Record =
            serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
        let second = older_page(&record, record.cursor.unwrap(), list, fetch).unwrap();
        record.merge_sync(second);
        assert_eq!(record.totals(), (25, 125));
        assert!(record.exhausted());
        assert!(record.exact("Soraka") && record.exact("Vi") && record.exact("Evelynn"));
    }

    #[test]
    fn older_failure_does_not_consume_a_page_or_retry_the_same_id_twice() {
        let cursor = Cursor {
            through: 50,
            offset: 20,
            done: false,
        };
        let mut record = Record::default();
        record.cursor = Some(cursor);
        let mut count = 0;
        let result = older_page(
            &record,
            cursor,
            |_| Ok(vec!["A".into(), "A".into(), "B".into()]),
            |id, _| {
                count += 1;
                if id == "B" {
                    Err("offline".into())
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(count, 2);
        assert_eq!(record.cursor.unwrap().offset, 20);
    }

    #[test]
    fn mastery_is_a_separate_snapshot_and_does_not_create_matches() {
        let mut record = Record::default();
        let entries = serde_json::from_value(json!([
            {"championId":28,"championLevel":15,"championPoints":324800},
            {"championId":999,"championLevel":2,"championPoints":4000}
        ]))
        .unwrap();
        collect_masteries(
            &mut record,
            entries,
            &Champions::from([(28, "Evelynn".into())]),
        );
        record.merge_sync(Record::default());
        let m = record.mastery("EVELYNN").unwrap();
        assert_eq!((m.level, m.points), (15, 324800));
        assert_eq!(record.masteries.len(), 1);
        assert_eq!(record.totals(), (0, 0));
    }

    #[test]
    fn timeline_uses_match_patch_and_duration_units() {
        for (patch, duration, year) in [
            ("11.19.123", 1200000, 2021),
            ("11.20.123", 1200, 2021),
            ("16.24.456", 1200, 2026),
        ] {
            let info:MatchInfo=serde_json::from_value(json!({
                "gameVersion":patch,"gameStartTimestamp":1000,"gameDuration":duration,"queueId":450,
                "participants":[{"puuid":"me","championName":"Ahri","kills":2,"deaths":0,"assists":4,"win":true}]
            })).unwrap();
            assert_eq!(info.season(), Some(year));
            let m = info.for_player("test".into(), "me").unwrap();
            assert_eq!(m.seconds, 1200);
            assert_eq!(m.ended, "1970-01-01T00:20:01+00:00");
        }
    }

    #[test]
    fn profile_icon_is_read_from_the_summoner_response() {
        let profile: Summoner = serde_json::from_value(json!({
            "puuid": "player", "profileIconId": 685, "summonerLevel": 100
        }))
        .unwrap();
        assert_eq!(profile.profile_icon_id, Some(685));
        let missing: Summoner = serde_json::from_value(json!({"puuid": "other"})).unwrap();
        assert_eq!(missing.profile_icon_id, None);
    }

    #[test]
    fn route_by_platform_only() {
        assert_eq!(Routes::new("EUW1").unwrap().regional, "europe");
        assert_eq!(Routes::new("OC1").unwrap().regional, "sea");
        assert_eq!(Routes::new("jp1").unwrap().regional, "asia");
        assert_eq!(Routes::new("NA1").unwrap().regional, "americas");
        assert!(Routes::new("euw1.example.org/").is_err());
        assert!(validate(" ", "na1").is_err());
    }

    #[test]
    fn simulated_access_errors_and_retry_headers() {
        let limits = Mutex::new(Limit::default());
        let now = Instant::now();
        for code in [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
            assert_eq!(request_failure(code, None, &limits, now), DENIED);
        }
        assert_eq!(limits.lock().unwrap().blocked_for(now), Duration::ZERO);
        for (header, expected) in [
            (Some("9"), 9),
            (Some("1"), 9),
            (None, 120),
            (Some("invalid"), 120),
        ] {
            let value = header.map(HeaderValue::from_static);
            let delay = Duration::from_secs(expected);
            assert_eq!(
                request_failure(StatusCode::TOO_MANY_REQUESTS, value.as_ref(), &limits, now),
                cooldown(delay)
            );
            let mut l = limits.lock().unwrap();
            assert!(l.reserve(now + delay - Duration::from_millis(1)).is_err());
            assert_eq!(l.reserve(now + delay), Ok(Duration::ZERO));
        }
    }

    #[test]
    fn limits_are_rolling_and_respect_retry_after() {
        let mut limit = Limit::default();
        let time = Instant::now();
        for i in 0..5 {
            let now = time + Duration::from_secs(i);
            for _ in 0..20 {
                assert_eq!(limit.reserve(now), Ok(Duration::ZERO));
            }
            if i < 4 {
                assert_eq!(limit.reserve(now), Ok(Duration::from_secs(1)));
            }
        }
        assert!(limit.reserve(time + Duration::from_secs(119)).is_err());
        let now = time + Duration::from_secs(120);
        assert_eq!(limit.reserve(now), Ok(Duration::ZERO));
        limit.pause = Some(now + Duration::from_secs(3));
        assert!(limit.reserve(now).is_err());
        assert_eq!(
            limit.reserve(now + Duration::from_secs(3)),
            Ok(Duration::ZERO)
        );
    }

    #[test]
    fn queued_requests_wait_for_both_windows_and_stop_after_key_change() {
        let now = Instant::now();
        let limit = Limit {
            calls: VecDeque::from(vec![now; 100]),
            pause: Some(now + Duration::from_secs(30)),
        };
        assert_eq!(limit.blocked_for(now), Duration::from_secs(120));
        assert_eq!(
            limit.blocked_for(now + Duration::from_secs(120)),
            Duration::ZERO
        );
        let mut api = Api::queued("fixture", "EUW1").unwrap();
        api.generation = Some(u64::MAX);
        assert_eq!(
            api.get::<String>("euw1", "unused").unwrap_err(),
            "Sync cancelled."
        );
    }
    #[test]
    fn solo_queue_is_distinct_from_flex() {
        let entries = serde_json::from_value(json!([
            {"queueType":"RANKED_FLEX_SR","tier":"SILVER","rank":"III","leaguePoints":9},
            {"queueType":"RANKED_SOLO_5x5","tier":"GOLD","rank":"IV","leaguePoints":23,"wins":24,"losses":19}
        ]))
        .unwrap();
        let (rank, lp) = solo_rank(entries);
        assert_eq!(rank.rank, "Gold IV");
        assert_eq!(lp, 23);
        assert_eq!(rank.solo, Some((24, 19)));
        let (unranked, lp) = solo_rank(vec![]);
        assert_eq!(unranked.rank, "Unranked");
        assert_eq!(lp, 0);
        assert_eq!(unranked.solo, None);
    }

    #[test]
    fn only_missing_matches_fetch_and_duplicates_are_skipped() {
        let old = [Match {
            id: "EUW1_12".into(),
            ..Match::default()
        }];
        let ids = vec!["EUW1_13".into(), "EUW1_12".into(), "EUW1_13".into()];
        let mut calls = 0;
        let data = history(&old, ids, |id| {
            calls += 1;
            assert_eq!(id, "EUW1_13");
            Ok(Some(Match {
                id: id.into(),
                ..Match::default()
            }))
        })
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(data.len(), 2);
        assert_eq!(data[1].id, "EUW1_12");
        assert!(history(&old, vec!["EUW1_14".into()], |_| Err("offline".into())).is_err());
    }

    #[test]
    fn public_history_excludes_custom_ambiguous_and_other_people() {
        let game = |queue: i32, kind: &str| {
            serde_json::from_value::<MatchInfo>(json!({
                "gameType":kind,"queueId":queue,"gameDuration":1600,
                "participants":[{"puuid":"player","championName":"Soraka","kills":4,
                "deaths":2,"assists":18,"win":true}]}))
            .unwrap()
        };
        for (queue, kind) in [(0, "MATCHED_GAME"), (420, "CUSTOM_GAME"), (420, "")] {
            assert!(game(queue, kind)
                .public_result("id".into(), "player")
                .is_none());
        }
        assert!(game(420, "MATCHED_GAME")
            .public_result("id".into(), "missing")
            .is_none());
        let recent = game(450, "MATCHED_GAME")
            .public_result("id".into(), "player")
            .unwrap();
        assert_eq!(recent.champion, "Soraka");
        assert_eq!(
            (recent.kills, recent.deaths, recent.assists, recent.win),
            (4, 2, 18, true)
        );
    }

    #[test]
    fn recent_cache_never_links_hidden_players_bots_or_other_servers() {
        let key = ("test".to_string(), "player".to_string());
        RECENT
            .lock()
            .unwrap()
            .insert(key.clone(), (Instant::now(), vec![Match::default()]));
        let player = LivePlayer {
            name: "name#TAG".into(),
            public_puuid: Some(key.1.clone()),
            ..Default::default()
        };
        let hidden = LivePlayer {
            name: "Hidden player".into(),
            ..player.clone()
        };
        let bot = LivePlayer {
            bot: true,
            ..player.clone()
        };
        assert_eq!(
            recent("", "", &hidden).err().as_deref(),
            Some("Match history unavailable.")
        );
        assert_eq!(
            recent("", "", &bot).err().as_deref(),
            Some("Match history unavailable.")
        );
        let mut game = Live {
            teams: vec![crate::model::LiveTeam {
                players: vec![player, hidden, bot],
                ..Default::default()
            }],
            ..Default::default()
        };
        restore_recent("other", &mut game);
        assert!(game.teams[0].players.iter().all(|p| p.recent.is_none()));
        restore_recent("test", &mut game);
        RECENT.lock().unwrap().remove(&key);
        assert!(game.teams[0].players[0].recent.is_some());
        assert!(game.teams[0].players[1..]
            .iter()
            .all(|p| p.recent.is_none()));
    }

    #[test]
    fn live_summary_uses_puuid_and_respects_hidden_players() {
        let game: Game = serde_json::from_value(json!({
            "gameQueueConfigId":420,"gameId":12345678901u64,
            "participants":[
                {"teamId":100, "puuid":"me", "championId":1},
                {"teamId":100, "puuid":"teammate", "championId":2},
                {"teamId":200, "puuid":"them", "championId":3, "riotId":"Player#EUW"},
                {"teamId":200, "puuid":"hidden", "championId":4}
            ]
        }))
        .unwrap();
        let names = Champions::from([(1, "Annie".into())]);
        let summary = game
            .summary("me", &names, |id| {
                assert_eq!(id, "them");
                Standing {
                    rank: "Gold IV".into(),
                    solo: Some((25, 18)),
                }
            })
            .unwrap();
        assert_eq!(summary.champion, "Annie");
        assert_eq!(summary.game_id, Some(12345678901));
        assert_eq!(summary.teams.len(), 2);
        assert_eq!(summary.teams[1].players[0].rank, "Gold IV");
        assert_eq!(summary.teams[1].players[0].solo, Some((25, 18)));
        assert_eq!(visible_id(&summary.teams[1].players[0]), Some("them"));
        assert_eq!(visible_id(&summary.teams[1].players[1]), None);
        assert_eq!(summary.teams[1].players[1].name, "Hidden player");
        assert!(game.summary("absent", &names, |_| unreachable!()).is_err());
    }
}
