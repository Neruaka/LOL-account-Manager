//! Blocking Riot requests. Call only from the background worker.
use crate::model::{Account, Live, Match};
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
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(DENIED.into()),
            StatusCode::TOO_MANY_REQUESTS => {
                let seconds = response
                    .headers()
                    .get("Retry-After")
                    .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
                    .unwrap_or(120)
                    .clamp(1, 86_400);
                let delay = Duration::from_secs(seconds);
                let mut limit = LIMIT.lock().map_err(|_| "Rate limiter unavailable.")?;
                limit.pause = limit.pause.max(Some(Instant::now() + delay));
                Err(cooldown(delay))
            }
            status => Err(format!(
                "Riot service returned HTTP {}. Try again later.",
                status.as_u16()
            )),
        }
    }

    fn rank(&self, puuid: &str) -> Result<(String, i32), String> {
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
}

fn solo_rank(entries: Vec<LeagueEntry>) -> (String, i32) {
    let Some(solo) = entries
        .into_iter()
        .find(|e| e.queue_type == "RANKED_SOLO_5x5")
    else {
        return ("Unranked".into(), 0);
    };
    let mut label = solo.tier.to_ascii_lowercase();
    if let Some(first) = label.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    if !matches!(label.as_str(), "Master" | "Grandmaster" | "Challenger") {
        label.push(' ');
        label.push_str(&solo.rank);
    }
    (label, solo.league_points)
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
    game_duration: i64,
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
    fn for_player(self, id: String, puuid: &str) -> Option<Match> {
        let p = self.participants.into_iter().find(|p| p.puuid == puuid)?;
        Some(Match {
            id,
            queue: queue(self.queue_id),
            champion: p.champion_name,
            win: p.win,
            kills: p.kills,
            deaths: p.deaths,
            assists: p.assists,
            seconds: self.game_duration,
            ended: self
                .game_end_timestamp
                .and_then(DateTime::<Utc>::from_timestamp_millis)
                .map(|t| t.to_rfc3339())
                .unwrap_or_default(),
        })
    }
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
    let (rank, lp) = api.rank(&who.puuid)?;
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
    let matches = history(previous, ids, |id| {
        let detail =
            api.get::<MatchResponse>(regional, &format!("lol/match/v5/matches/{}", encode(id)))?;
        Ok(detail.and_then(|m| m.info.for_player(id.into(), &who.puuid)))
    })?;
    Ok(Account {
        rank,
        lp,
        matches,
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

fn opponent_rank(api: &Api, puuid: &str) -> String {
    type Ranks = HashMap<(String, String), (Instant, String)>;
    static CACHE: LazyLock<Mutex<Ranks>> = LazyLock::new(Default::default);
    let key = (api.routes.platform.clone(), puuid.to_string());
    if let Ok(mut cache) = CACHE.lock() {
        cache.retain(|_, (time, _)| time.elapsed() < Duration::from_secs(6 * 3600));
        if let Some((_, rank)) = cache.get(&key) {
            return rank.clone();
        }
    }
    let Ok((rank, _)) = api.rank(puuid) else {
        return "Unknown".into();
    };
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(key, (Instant::now(), rank.clone()));
    }
    rank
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
            g.summary(&account.puuid, &champions(api.client), |id| {
                opponent_rank(&api, id)
            })
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
            {"queueType":"RANKED_SOLO_5x5","tier":"GOLD","rank":"IV","leaguePoints":23}
        ]))
        .unwrap();
        assert_eq!(solo_rank(entries), ("Gold IV".into(), 23));
        assert_eq!(solo_rank(vec![]), ("Unranked".into(), 0));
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
    fn live_summary_uses_puuid_and_respects_hidden_players() {
        let game: Game = serde_json::from_value(json!({
            "gameQueueConfigId":420,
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
                "Gold IV".into()
            })
            .unwrap();
        assert_eq!(summary.champion, "Annie");
        assert_eq!(summary.teams.len(), 2);
        assert_eq!(summary.teams[1].players[0].rank, "Gold IV");
        assert_eq!(summary.teams[1].players[1].name, "Hidden player");
        assert!(game.summary("absent", &names, |_| unreachable!()).is_err());
    }
}
