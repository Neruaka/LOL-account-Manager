use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorDto {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsDto {
    pub riot_api_key: String,
    pub platform_region: String,
    pub regional_region: String,
    pub ui_theme: String,
    pub ui_language: String,
    pub live_poll_seconds: u64,
    pub auto_open_companion: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettingsUpdateDto {
    pub riot_api_key: Option<String>,
    pub ui_theme: Option<String>,
    pub ui_language: Option<String>,
    pub live_poll_seconds: Option<u64>,
    pub auto_open_companion: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyValidationDto {
    pub valid: bool,
    pub status: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountCardDto {
    pub id: String,
    pub display_name: Option<String>,
    pub riot_id: String,
    pub rank_tier: String,
    pub rank_division: Option<String>,
    pub rank_lp: Option<i32>,
    pub rank_icon_key: String,
    pub is_in_game: bool,
    pub last_rank_sync_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountDetailDto {
    pub id: String,
    pub display_name: Option<String>,
    pub login_username: String,
    pub login_password: String,
    pub riot_game_name: String,
    pub riot_tag_line: String,
    pub puuid: Option<String>,
    pub summoner_id: Option<String>,
    pub rank_tier: String,
    pub rank_division: Option<String>,
    pub rank_lp: Option<i32>,
    pub rank_icon_key: String,
    pub is_live_enabled: bool,
    pub is_in_game: bool,
    pub last_rank_sync_at: Option<String>,
    pub last_history_sync_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountCreateDto {
    pub display_name: Option<String>,
    pub login_username: String,
    pub login_password: String,
    pub riot_game_name: String,
    pub riot_tag_line: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountUpdateDto {
    pub display_name: Option<String>,
    pub login_username: String,
    pub login_password: String,
    pub riot_game_name: String,
    pub riot_tag_line: String,
    pub is_live_enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchDto {
    pub match_id: String,
    pub queue_id: i32,
    pub queue_label: String,
    pub champion_name: String,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub win: bool,
    pub game_end_at: String,
    pub duration_seconds: i32,
    pub kda: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResultDto {
    pub account_id: String,
    pub synced_rank: bool,
    pub synced_matches: i32,
    pub status: String,
    pub message: String,
    pub synced_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveOpponentDto {
    pub puuid: String,
    pub riot_id: String,
    pub champion: String,
    pub rank_tier: String,
    pub rank_division: Option<String>,
    pub rank_lp: Option<i32>,
    pub rank_icon_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveAccountDto {
    pub account_id: String,
    pub riot_id: String,
    pub champion: String,
    pub queue_label: String,
    pub started_at: String,
    pub opponents: Vec<LiveOpponentDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveSnapshotDto {
    pub updated_at: String,
    pub accounts_in_game: Vec<LiveAccountDto>,
}

#[derive(Debug, Clone)]
pub struct AccountRecord {
    pub id: String,
    pub display_name: Option<String>,
    pub login_username: String,
    pub login_password: String,
    pub riot_game_name: String,
    pub riot_tag_line: String,
    pub puuid: Option<String>,
    pub summoner_id: Option<String>,
    pub rank_tier: String,
    pub rank_division: Option<String>,
    pub rank_lp: Option<i32>,
    pub rank_icon_key: String,
    pub is_live_enabled: bool,
    pub last_rank_sync_at: Option<String>,
    pub last_history_sync_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct RankData {
    pub tier: String,
    pub division: Option<String>,
    pub lp: Option<i32>,
}

impl Default for RankData {
    fn default() -> Self {
        Self {
            tier: "UNRANKED".to_string(),
            division: None,
            lp: None,
        }
    }
}

impl RankData {
    pub fn icon_key(&self) -> String {
        if self.tier.trim().is_empty() {
            "UNRANKED".to_string()
        } else {
            self.tier.to_uppercase()
        }
    }
}

#[derive(Debug, Clone)]
pub struct OpponentCacheRecord {
    pub puuid: String,
    pub riot_game_name: String,
    pub riot_tag_line: String,
    pub rank_tier: String,
    pub rank_division: Option<String>,
    pub rank_lp: Option<i32>,
    pub rank_icon_key: String,
    pub last_rank_sync_at: String,
    pub last_seen_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotAccountByRiotId {
    pub puuid: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotAccountByPuuid {
    #[serde(rename = "gameName")]
    pub game_name: Option<String>,
    #[serde(rename = "tagLine")]
    pub tag_line: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotSummonerResponse {
    pub id: Option<String>,
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    pub puuid: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotLeagueEntry {
    #[serde(rename = "queueType")]
    pub queue_type: String,
    pub tier: String,
    pub rank: String,
    #[serde(rename = "leaguePoints")]
    pub league_points: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotMatchResponse {
    pub metadata: RiotMatchMetadata,
    pub info: RiotMatchInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotMatchMetadata {
    #[allow(dead_code)]
    #[serde(rename = "matchId")]
    pub match_id: String,
    pub participants: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotMatchInfo {
    #[serde(rename = "queueId")]
    pub queue_id: i32,
    #[serde(rename = "gameEndTimestamp")]
    pub game_end_timestamp: Option<i64>,
    #[serde(rename = "gameDuration")]
    pub game_duration: i32,
    pub participants: Vec<RiotMatchParticipant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotMatchParticipant {
    pub puuid: String,
    #[serde(rename = "summonerId")]
    pub summoner_id: Option<String>,
    #[serde(rename = "championName")]
    pub champion_name: String,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub win: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotSpectatorResponse {
    #[serde(rename = "gameQueueConfigId")]
    pub game_queue_config_id: i32,
    #[serde(rename = "gameStartTime")]
    pub game_start_time: i64,
    pub participants: Vec<RiotSpectatorParticipant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotSpectatorParticipant {
    pub puuid: Option<String>,
    #[serde(rename = "summonerId")]
    pub summoner_id: String,
    #[serde(rename = "teamId")]
    pub team_id: i32,
    #[serde(rename = "championId")]
    pub champion_id: i32,
    #[serde(rename = "riotId")]
    pub riot_id: Option<String>,
    #[serde(rename = "riotIdGameName")]
    pub riot_id_game_name: Option<String>,
    #[serde(rename = "riotIdTagline")]
    pub riot_id_tagline: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiotPlatformStatus {
    pub id: String,
}
