//! Personal summaries of observed games and official Solo/Duo divisions.
use crate::model::{Account, Match};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    // Match details roll off after 100 games. Keep the minimal information for
    // cumulative results and champion lookup separately in the encrypted vault.
    results: BTreeMap<String, bool>,
    champions: BTreeMap<String, String>,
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
            self.observe(&m.champion);
            if !m.id.trim().is_empty() {
                self.results.insert(m.id.trim().into(), m.win);
            }
        }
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

// Use a fixed official display order. LP only breaks ties in one division.
// The average is a rounded location in this list, never a hidden rating.
const DIVISIONS: &[&str] = &[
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
