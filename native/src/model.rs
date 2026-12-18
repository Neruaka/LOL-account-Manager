use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub accounts: Vec<Account>,
    pub api_key: String,
    pub region: String,
    pub client_path: String,
    pub watch: bool,
    pub auto_sync: bool,
    pub companion: bool,
    pub poll_seconds: u64,
    pub last_id: String,
    pub remembered_id: String,
    pub open_portal: bool,
    pub sign_in_seconds: u64,
    pub english: bool,
    pub streamer: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub id: String,
    pub label: String,
    pub name: String,
    pub tag: String,
    pub region: String,
    pub username: String,
    pub password: String,
    pub autofill: bool,
    pub submit_login: bool,
    pub puuid: String,
    pub icon_id: Option<u32>,
    pub accent: u8,
    pub favorite: bool,
    pub live_enabled: bool,
    pub rank: String,
    pub lp: i32,
    pub last_sync: String,
    pub last_played: String,
    pub matches: Vec<Match>,
    pub progress: crate::progress::Progress,
    pub record: crate::stats::Record,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Match {
    pub id: String,
    pub queue: String,
    pub champion: String,
    pub win: bool,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub ended: String,
    pub seconds: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Live {
    pub game_id: Option<u64>,
    pub champion: String,
    pub queue: String,
    pub teams: Vec<LiveTeam>,
}
#[derive(Clone, Debug, Default)]
pub struct LiveTeam {
    pub id: Option<i32>,
    pub players: Vec<LivePlayer>,
}

#[derive(Clone, Debug, Default)]
pub struct LivePlayer {
    // Roster details are transient, never part of Data or the saved vault.
    pub public_puuid: Option<String>,
    pub solo: Option<(u32, u32)>,
    pub recent: Option<Vec<Match>>,
    pub is_me: bool,
    pub bot: bool,
    pub spells: Vec<String>,
    pub name: String,
    pub champion: String,
    pub rank: String,
}

impl Data {
    pub fn sign_in_timeout(&self) -> u64 {
        match self.sign_in_seconds {
            v @ 10..=60 => v,
            _ => 25,
        }
    }
}
