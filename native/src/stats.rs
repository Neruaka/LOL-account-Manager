//! Personal summaries of observed games and official Solo/Duo divisions.
use crate::model::{Account, Match};
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One page cursor is anchored so a newly played game cannot shift old pages.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Cursor {
    pub through: i64,
    pub offset: usize,
    pub done: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mastery {
    pub level: u32,
    pub points: u64,
}

/// Only this profile's performance, never the other players in a match.
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(rename = "c")]
    pub champion: String,
    #[serde(rename = "q")]
    pub queue: String,
    #[serde(rename = "y")]
    pub season: i32,
    #[serde(rename = "e")]
    pub ended: i64,
    #[serde(rename = "s")]
    pub seconds: u64,
    #[serde(rename = "w")]
    pub win: bool,
    #[serde(rename = "k")]
    pub kills: u32,
    #[serde(rename = "d")]
    pub deaths: u32,
    #[serde(rename = "a")]
    pub assists: u32,
}

impl Game {
    fn from_match(m: &Match, season: Option<i32>) -> Self {
        let ended = DateTime::parse_from_rfc3339(&m.ended)
            .ok()
            .map(|t| t.to_utc());
        Self {
            champion: m.champion.trim().into(),
            queue: m.queue.trim().into(),
            // Legacy games lack a patch. Use their UTC year as an approximation.
            season: season
                .or_else(|| ended.map(|t| t.year()))
                .unwrap_or_default(),
            ended: ended.map(|t| t.timestamp()).unwrap_or_default(),
            seconds: m.seconds.max(0) as u64,
            win: m.win,
            kills: m.kills.max(0) as u32,
            deaths: m.deaths.max(0) as u32,
            assists: m.assists.max(0) as u32,
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub days: u32,
    pub season: i32,
    pub queue: String,
}

impl Filter {
    fn accepts(&self, game: &Game, now: i64) -> bool {
        (self.season == 0 || self.season == game.season)
            && (self.queue.is_empty() || self.queue == game.queue)
            && (self.days == 0
                || (game.ended > 0
                    && (now - i64::from(self.days) * 86_400..=now).contains(&game.ended)))
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub games: usize,
    pub wins: usize,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub seconds: u64,
}

impl Totals {
    fn compare_performance(&self, other: &Self) -> std::cmp::Ordering {
        // Compare ratios without rounding, then prefer more observations.
        (self.wins as u128 * other.games as u128)
            .cmp(&(other.wins as u128 * self.games as u128))
            .then(self.games.cmp(&other.games))
    }

    fn add(&mut self, g: &Game) {
        self.games += 1;
        self.wins += usize::from(g.win);
        self.kills += u64::from(g.kills);
        self.deaths += u64::from(g.deaths);
        self.assists += u64::from(g.assists);
        self.seconds += g.seconds;
    }

    pub fn kda(&self) -> Option<f64> {
        let participation = self.kills + self.assists;
        match (self.games, self.deaths, participation) {
            (0, _, _) => None,
            (_, 0, 0) => Some(0.0),
            (_, 0, _) => Some(f64::INFINITY),
            _ => Some(participation as f64 / self.deaths as f64),
        }
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    // Keep 0.7.0 win flags even when the 100-game cache no longer contains
    // enough information to attribute a game to a champion.
    results: BTreeMap<String, bool>,
    champions: BTreeMap<String, String>,
    games: BTreeMap<String, Game>,
    pub(crate) cursor: Option<Cursor>,
    pub(crate) masteries: BTreeMap<String, Mastery>,
}

pub fn key(name: &str) -> String {
    let normalized: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    // Match history and live display names can use different identifiers.
    match normalized.as_str() {
        "monkeyking" => "wukong".into(),
        "nunu" => "nunuwillump".into(),
        "renata" => "renataglasc".into(),
        _ => normalized,
    }
}

fn valid(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.starts_with("Champion ")
        && !matches!(name, "—" | "Unknown" | "None" | "-")
        && !key(name).is_empty()
}

impl Record {
    pub fn is_new(&self, champion: &str) -> bool {
        valid(champion) && !self.champions.contains_key(&key(champion))
    }
    pub fn observe(&mut self, champion: &str) {
        if valid(champion) {
            let id = key(champion);
            let name = match id.as_str() {
                "wukong" => "Wukong",
                "nunuwillump" => "Nunu & Willump",
                "renataglasc" => "Renata Glasc",
                _ => champion.trim(),
            };
            self.champions.entry(id).or_insert_with(|| name.to_owned());
        }
    }
    pub fn capture(&mut self, matches: &[Match]) {
        for m in matches {
            self.capture_one(m, None);
        }
    }
    pub(crate) fn capture_one(&mut self, m: &Match, season: Option<i32>) {
        self.observe(&m.champion);
        let id = m.id.trim();
        if id.is_empty() {
            return;
        }
        self.results.insert(id.into(), m.win);
        // Re-seeding an existing game from the short cache must preserve
        // the annual season obtained from Match v5.
        let season = season.or_else(|| self.games.get(id).map(|g| g.season).filter(|s| *s > 0));
        self.games.insert(id.into(), Game::from_match(m, season));
    }
    pub(crate) fn known_game(&self, id: &str) -> bool {
        self.games.contains_key(id)
    }
    /// Apply a worker delta without dropping live observations made since it started.
    pub fn merge_sync(&mut self, delta: Record) {
        self.results.extend(delta.results);
        self.champions.extend(delta.champions);
        self.games.extend(delta.games);
        self.masteries.extend(delta.masteries);
        if let Some(cursor) = delta.cursor {
            self.cursor = Some(cursor);
        }
    }
    pub fn exhausted(&self) -> bool {
        self.cursor.is_some_and(|c| c.done)
    }
    pub fn mastery(&self, name: &str) -> Option<&Mastery> {
        self.masteries.get(&key(name))
    }
    pub fn timeline(&self) -> Vec<&Game> {
        let mut rows: Vec<_> = self.games.values().collect();
        rows.sort_by_key(|game| game.ended);
        rows
    }
    pub fn stats(&self, name: &str, filter: &Filter) -> Totals {
        let mut out = Totals::default();
        self.accumulate(name, filter, Utc::now().timestamp(), &mut out);
        out
    }
    /// Return the latest known end time among the games included in this pass.
    fn accumulate(&self, name: &str, filter: &Filter, now: i64, out: &mut Totals) -> i64 {
        let id = key(name);
        let mut latest = 0;
        for g in self.games.values() {
            if filter.accepts(g, now)
                && (name.is_empty() || (!id.is_empty() && key(&g.champion) == id))
            {
                out.add(g);
                latest = latest.max(g.ended);
            }
        }
        latest
    }
    pub fn exact(&self, query: &str) -> bool {
        self.champions.contains_key(&key(query))
    }
    pub fn played(&self, query: &str) -> bool {
        let k = key(query);
        !k.is_empty() && self.champions.keys().any(|name| name.contains(&k))
    }
    pub fn totals(&self) -> (usize, usize) {
        (
            self.results.values().filter(|v| **v).count(),
            self.results.len(),
        )
    }
}

pub fn seed(accounts: &mut [Account]) {
    for a in accounts {
        // Migrate names already stored by the preview, including old games
        // whose details have since rolled off.
        for name in std::mem::take(&mut a.record.champions).into_values() {
            a.record.observe(&name);
        }
        a.record.capture(&a.matches);
    }
}

pub fn champions(accounts: &[Account]) -> Vec<&str> {
    let mut names = BTreeMap::new();
    for a in accounts {
        for (k, v) in &a.record.champions {
            names.entry(k).or_insert(v.as_str());
        }
    }
    names.into_values().collect()
}

fn games(accounts: &[Account]) -> impl Iterator<Item = (&Record, &Game)> {
    accounts
        .iter()
        .flat_map(|a| a.record.games.values().map(move |g| (&a.record, g)))
}

pub fn seasons(accounts: &[Account]) -> Vec<i32> {
    games(accounts)
        .map(|(_, g)| g.season)
        .filter(|s| *s > 0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .rev()
        .collect()
}

pub fn queues(accounts: &[Account]) -> Vec<String> {
    games(accounts)
        .map(|(_, g)| &g.queue)
        .filter(|q| !q.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .cloned()
        .collect()
}

pub fn champion(accounts: &[Account], name: &str, filter: &Filter) -> Totals {
    let now = Utc::now().timestamp();
    let mut total = Totals::default();
    for a in accounts {
        a.record.accumulate(name, filter, now, &mut total);
    }
    total
}

pub fn best<'a>(accounts: &'a [Account], name: &str, filter: &Filter) -> Option<&'a Account> {
    let now = Utc::now().timestamp();
    // max_by keeps the last equal item. Reverse so complete ties use
    // the first saved account, like the stable account sorting controls.
    accounts
        .iter()
        .rev()
        .filter_map(|a| {
            let mut t = Totals::default();
            a.record.accumulate(name, filter, now, &mut t);
            (t.games > 0).then_some((a, t))
        })
        .max_by(|(_, x), (_, y)| x.compare_performance(y))
        .map(|(a, _)| a)
}

/// Keep small samples visible below the ranking. Stable ties preserve picker order.
pub fn picker_rank<'a>(
    accounts: Vec<&'a Account>,
    champion: &str,
    days: u32,
    min: usize,
) -> Vec<(&'a Account, Totals, Option<i64>)> {
    let filter = Filter {
        days,
        ..Filter::default()
    };
    let now = Utc::now().timestamp();
    let mut rows: Vec<_> = accounts
        .into_iter()
        .filter(|a| a.record.exact(champion))
        .filter_map(|a| {
            let mut total = Totals::default();
            let latest = a.record.accumulate(champion, &filter, now, &mut total);
            (total.games > 0).then_some((a, total, (latest > 0).then_some(latest)))
        })
        .collect();
    rows.sort_by(|(_, x, _), (_, y, _)| {
        (y.games >= min)
            .cmp(&(x.games >= min))
            .then_with(|| y.compare_performance(x))
    });
    rows
}

pub fn top(accounts: &[Account], filter: &Filter) -> Vec<(String, Totals)> {
    let now = Utc::now().timestamp();
    let mut rows = BTreeMap::new();
    for (record, g) in games(accounts) {
        if filter.accepts(g, now) {
            let id = key(&g.champion);
            if let Some(name) = record.champions.get(&id) {
                let (_, total) = rows
                    .entry(id)
                    .or_insert_with(|| (name.clone(), Totals::default()));
                total.add(g);
            }
        }
    }
    let mut ranked: Vec<_> = rows.into_values().collect();
    ranked.sort_by_key(|(_, t)| std::cmp::Reverse((t.games, t.wins)));
    ranked.truncate(10);
    ranked
}

// Use a fixed official display order. LP only breaks ties in one division.
// The average is a rounded location in this list, never a hidden rating.
pub const DIVISIONS: &[&str] = &[
    "Iron IV",
    "Iron III",
    "Iron II",
    "Iron I",
    "Bronze IV",
    "Bronze III",
    "Bronze II",
    "Bronze I",
    "Silver IV",
    "Silver III",
    "Silver II",
    "Silver I",
    "Gold IV",
    "Gold III",
    "Gold II",
    "Gold I",
    "Platinum IV",
    "Platinum III",
    "Platinum II",
    "Platinum I",
    "Emerald IV",
    "Emerald III",
    "Emerald II",
    "Emerald I",
    "Diamond IV",
    "Diamond III",
    "Diamond II",
    "Diamond I",
    "Master",
    "Grandmaster",
    "Challenger",
];
fn division(rank: &str) -> Option<usize> {
    let rank = rank.trim();
    DIVISIONS.iter().position(|label| {
        label.eq_ignore_ascii_case(rank)
            || (!label.contains(' ')
                && rank
                    .strip_suffix(" I")
                    .is_some_and(|r| r.eq_ignore_ascii_case(label)))
    })
}
pub fn leaderboard(accounts: &[Account]) -> Vec<&Account> {
    let mut rows: Vec<_> = accounts.iter().collect();
    rows.sort_by_key(|a| std::cmp::Reverse(division(&a.rank).map(|pos| (pos, a.lp))));
    rows
}
#[derive(Default)]
pub struct Summary {
    pub wins: usize,
    pub games: usize,
    pub ranked: usize,
    pub average: Option<&'static str>,
}
pub fn summary(accounts: &[Account]) -> Summary {
    let mut s = Summary::default();
    let mut sum = 0;
    for a in accounts {
        let (wins, games) = a.record.totals();
        s.wins += wins;
        s.games += games;
        if let Some(position) = division(&a.rank) {
            s.ranked += 1;
            sum += position;
        }
    }
    if s.ranked > 0 {
        s.average = Some(DIVISIONS[(sum + s.ranked / 2) / s.ranked]);
    }
    s
}
pub fn rate(wins: usize, games: usize, english: bool) -> String {
    if games == 0 {
        return "—".into();
    }
    let rate = format!("{:.1}", 100. * wins as f64 / games as f64);
    if english {
        format!("{rate}%")
    } else {
        format!("{} %", rate.replace('.', ","))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn game(id: usize, name: &str, win: bool) -> Match {
        Match {
            id: id.to_string(),
            champion: name.into(),
            win,
            ..Default::default()
        }
    }
    #[test]
    fn combined_filters_use_utc_and_season_survives_cache_and_serialization() {
        let mut a = Account::default();
        let mut m = game(1, "Evelynn", true);
        m.ended = "2026-01-03T02:00:00+02:00".into();
        m.seconds = 1234;
        m.queue = "ARAM".into();
        m.kills = 4;
        m.assists = 3;
        a.record.capture_one(&m, Some(2025));
        a.matches.push(m);
        let mut profiles: Vec<Account> =
            serde_json::from_slice(&serde_json::to_vec(&[a]).unwrap()).unwrap();
        seed(&mut profiles);
        let r = &profiles[0].record;
        let event = r.timeline()[0];
        let filter = Filter {
            days: 7,
            season: 2025,
            queue: "ARAM".into(),
        };
        assert!(filter.accepts(event, event.ended + 7 * 86400));
        assert!(!filter.accepts(event, event.ended + 7 * 86400 + 1));
        assert!(!filter.accepts(event, event.ended - 1));
        assert_eq!(seasons(&profiles), [2025]);
        assert_eq!(queues(&profiles), ["ARAM"]);
        let mut f = Filter { days: 0, ..filter };
        let t = champion(&profiles, "evelynn", &f);
        assert_eq!(
            (t.wins, t.games, t.seconds, t.kda()),
            (1, 1, 1234, Some(f64::INFINITY))
        );
        f.queue = "Ranked Solo/Duo".into();
        assert_eq!(r.stats("", &f).games, 0);
        f.queue.clear();
        f.season = 2026;
        assert_eq!(champion(&profiles, "Evelynn", &f).kda(), None);
    }

    #[test]
    fn picker_keeps_small_samples_below_eligible_profiles_and_stable_ties() {
        let mut profiles = vec![Account::default(); 5];
        for (i, (wins, games)) in [(1, 1), (6, 10), (30, 50), (30, 50), (0, 0)]
            .into_iter()
            .enumerate()
        {
            profiles[i].id = i.to_string();
            profiles[i].record.observe("Evelynn");
            for id in 0..games {
                profiles[i]
                    .record
                    .capture(&[game(id, "Evelynn", id < wins)]);
            }
        }
        let rows = picker_rank(profiles.iter().rev().collect(), " EVElynn ", 0, 10);
        assert_eq!(
            rows.iter()
                .map(|(a, _, _)| a.id.as_str())
                .collect::<Vec<_>>(),
            ["3", "2", "1", "0"]
        );
        assert_eq!((rows[0].1.wins, rows[0].1.games, rows[0].2), (30, 50, None));
        assert_eq!(
            picker_rank(profiles.iter().collect(), "Evelynn", 0, 1)[0]
                .0
                .id,
            "0"
        );
        assert!(picker_rank(profiles.iter().collect(), "Eve", 0, 1).is_empty());
        assert!(picker_rank(profiles.iter().collect(), "", 0, 1).is_empty());
    }

    #[test]
    fn picker_latest_and_totals_share_the_same_period_and_unique_ids() {
        let now = Utc::now().timestamp();
        let mut a = Account::default();
        for (id, name, age) in [
            (1, "Wukong", 8),
            (2, "MonkeyKing", 1),
            (2, "MonkeyKing", 1),
            (3, "Ahri", 0),
        ] {
            let mut m = game(id, name, id == 2);
            m.ended = DateTime::from_timestamp(now - age * 86_400, 0)
                .unwrap()
                .to_rfc3339();
            m.kills = 4;
            m.assists = 2;
            m.deaths = 3;
            a.record.capture(&[m]);
        }
        a.record.capture(&[game(4, "Wukong", false)]);
        let (_, total, latest) = picker_rank(vec![&a], "Wukong", 7, 1)[0];
        assert_eq!((total.wins, total.games, total.kda()), (1, 1, Some(2.0)));
        assert_eq!(latest, Some(now - 86_400));
        assert_eq!(picker_rank(vec![&a], "MonkeyKing", 0, 1)[0].1.games, 3);
    }

    #[test]
    fn champion_ranking_and_kda_weight_games_without_inventing_legacy_details() {
        let mut profiles = vec![Account::default(); 3];
        for (i, p) in profiles.iter_mut().enumerate() {
            p.id = i.to_string();
            p.record.results.insert("lost-details".into(), true);
            for id in 0..(if i == 0 { 2 } else { 4 }) {
                let mut m = game(
                    id,
                    if id % 2 == 0 { "MonkeyKing" } else { "Wukong" },
                    id % 2 == 0,
                );
                m.deaths = if id % 2 == 0 { 1 } else { 3 };
                m.assists = 5;
                m.kills = 3;
                p.record.capture(&[m]);
            }
        }
        let f = Filter::default();
        let t = champion(&profiles, "Wukong", &f);
        assert_eq!((t.wins, t.games, t.kda()), (5, 10, Some(4.0)));
        assert_eq!(summary(&profiles).games, 13);
        assert_eq!(best(&profiles, "Wukong", &f).unwrap().id, "1");
        assert!(best(&profiles, "Vi", &f).is_none());
        for i in 0..12 {
            profiles[0]
                .record
                .capture(&[game(50 + i, &format!("Test{i}"), true)]);
        }
        let list = top(&profiles, &f);
        assert_eq!(list.len(), 10);
        assert_eq!(list[0], ("Wukong".to_string(), t));
    }

    #[test]
    fn eighteen_accounts_weight_by_games_and_skip_unranked() {
        let mut accounts = vec![Account::default(); 18];
        for (i, a) in accounts.iter_mut().enumerate() {
            a.id = i.to_string();
            a.rank = match i {
                0..=7 => "Gold IV",
                8..=15 => "Gold II",
                _ => "Unranked",
            }
            .into();
            a.matches = vec![game(1, "Ahri", true)];
        }
        accounts[17]
            .matches
            .extend((2..=19).map(|id| game(id, "Evelynn", false)));
        seed(&mut accounts);
        seed(&mut accounts);
        let s = summary(&accounts);
        assert_eq!(
            (s.wins, s.games, s.ranked, s.average),
            (18, 36, 16, Some("Gold III"))
        );
        assert_eq!(rate(s.wins, s.games, false), "50,0 %");
        assert_eq!(
            accounts.iter().filter(|a| a.record.played("eve")).count(),
            1
        );
    }
    #[test]
    fn archive_survives_history_rollover_and_serialization() {
        let mut a = Account::default();
        a.record
            .capture(&[game(1, "Evelynn", true), game(1, "Evelynn", true)]);
        a.record.capture(
            &(2..=101)
                .map(|id| game(id, "Kai’Sa", false))
                .collect::<Vec<_>>(),
        );
        a.record.observe("Kaisa");
        a.record.observe("Champion 42");
        let a: Account = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(a.record.totals(), (1, 101));
        assert!(a.record.played("EVELYNN") && a.record.played("Kai'Sa"));
        assert_eq!(champions(&[a]).len(), 2);
    }
    #[test]
    fn exact_short_champion_name_does_not_match_another() {
        let mut r = Record::default();
        r.observe("Anivia");
        assert!(r.played("vi"));
        assert!(!r.exact("Vi"));
        r.observe("Vi");
        assert!(r.exact("VI"));
    }
    #[test]
    fn live_and_match_aliases_merge_even_after_preview_upgrade() {
        let mut a = Account::default();
        a.record
            .champions
            .insert("monkeyking".into(), "MonkeyKing".into());
        a.matches = vec![game(1, "Nunu", true), game(2, "Renata", false)];
        a.record.observe("Nunu & Willump");
        seed(std::slice::from_mut(&mut a));
        assert!(a.record.exact("Wukong") && a.record.exact("MonkeyKing"));
        assert!(a.record.exact("Renata Glasc") && a.record.exact("Nunu"));
        assert_eq!(
            champions(&[a]),
            ["Nunu & Willump", "Renata Glasc", "Wukong"]
        );
    }
    #[test]
    fn rounded_divisions_and_top_tiers() {
        let mut profiles = ["MASTER I", "Grandmaster", "Unranked"].map(|rank| Account {
            rank: rank.into(),
            ..Default::default()
        });
        assert_eq!(summary(&profiles).average, Some("Grandmaster"));
        profiles[0].rank = "Challenger I".into();
        assert_eq!(summary(&profiles).average, Some("Challenger"));
        assert_eq!(summary(&profiles).ranked, 2);
    }
    #[test]
    fn old_vault_and_no_results() {
        let mut a: Vec<Account> =
            serde_json::from_str(r#"[{"matches":[{"id":"a","champion":"Evelynn","win":true}]}]"#)
                .unwrap();
        seed(&mut a);
        assert_eq!(summary(&a).average, None);
        assert!(a[0].record.played("Eve"));
        assert_eq!(rate(0, 0, false), "—");
        assert_eq!(summary(&[]).games, 0);
    }
    #[test]
    fn official_division_then_lp() {
        let a = [
            ("Diamond II", 3),
            ("Gold IV", 99),
            ("Master", 4),
            ("Diamond II", 28),
            ("", 0),
        ]
        .map(|(r, lp)| Account {
            rank: r.into(),
            lp,
            ..Default::default()
        });
        let rows = leaderboard(&a);
        assert_eq!(
            rows.iter().map(|a| a.lp).collect::<Vec<_>>(),
            [4, 28, 3, 99, 0]
        );
    }
}
