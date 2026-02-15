use crate::error::{AppError, AppResult};
use crate::rate_limiter::RateLimiter;
use crate::types::{
    RankData, RiotAccountByPuuid, RiotAccountByRiotId, RiotLeagueEntry, RiotMatchResponse,
    RiotPlatformStatus, RiotSpectatorResponse, RiotSummonerResponse,
};
use chrono::{DateTime, TimeDelta, Utc};
use reqwest::{Method, StatusCode};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::sleep;

#[derive(Clone)]
pub struct RiotClient {
    http: reqwest::Client,
    limiter: Arc<Mutex<RateLimiter>>,
}

impl RiotClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
            limiter: Arc::new(Mutex::new(RateLimiter::new())),
        }
    }

    async fn acquire_slot(&self) {
        loop {
            let maybe_delay = {
                let mut limiter = self.limiter.lock().await;
                limiter.reserve_slot()
            };

            if let Some(delay) = maybe_delay {
                sleep(delay).await;
            } else {
                return;
            }
        }
    }

    async fn request_json<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        url: &str,
        api_key: &str,
    ) -> AppResult<T> {
        self.acquire_slot().await;

        let response = self
            .http
            .request(method, url)
            .header("X-Riot-Token", api_key)
            .send()
            .await?;

        match response.status() {
            StatusCode::OK => {
                let body = response.text().await?;
                serde_json::from_str::<T>(&body).map_err(|error| AppError::External {
                    status: StatusCode::OK,
                    message: format!(
                        "Failed to decode Riot response from {}: {}. Body preview: {}",
                        url,
                        error,
                        preview_body(&body)
                    ),
                })
            }
            StatusCode::NO_CONTENT => Err(AppError::NotFound("No data available".to_string())),
            StatusCode::NOT_FOUND => Err(AppError::NotFound("Riot resource not found".to_string())),
            StatusCode::UNAUTHORIZED => Err(AppError::Unauthorized(
                "Invalid Riot API key (401). Make sure it starts with RGAPI- and is still active."
                    .to_string(),
            )),
            StatusCode::FORBIDDEN => Err(AppError::Forbidden(
                "Riot API key rejected (403). Check app type/permissions in Riot Developer Portal."
                    .to_string(),
            )),
            StatusCode::TOO_MANY_REQUESTS => {
                let retry_after = response
                    .headers()
                    .get("Retry-After")
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| value.parse::<u64>().ok())
                    .unwrap_or(5);

                {
                    let mut limiter = self.limiter.lock().await;
                    limiter.retry_after(retry_after);
                }

                Err(AppError::RateLimited {
                    message: "Riot API rate limited the request".to_string(),
                    retry_after_seconds: retry_after,
                })
            }
            status => {
                let body = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unable to read Riot API response".to_string());
                let message = extract_status_message(&body).unwrap_or(body);

                Err(AppError::External { status, message })
            }
        }
    }

    pub async fn validate_key(
        &self,
        api_key: &str,
        platform_region: &str,
    ) -> AppResult<RiotPlatformStatus> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/status/v4/platform-data",
            platform_region.to_lowercase()
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn account_by_riot_id(
        &self,
        api_key: &str,
        regional_region: &str,
        game_name: &str,
        tag_line: &str,
    ) -> AppResult<RiotAccountByRiotId> {
        let encoded_name = urlencoding::encode(game_name);
        let encoded_tag = urlencoding::encode(tag_line);

        let url = format!(
            "https://{}.api.riotgames.com/riot/account/v1/accounts/by-riot-id/{}/{}",
            regional_region.to_lowercase(),
            encoded_name,
            encoded_tag
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn account_by_puuid(
        &self,
        api_key: &str,
        regional_region: &str,
        puuid: &str,
    ) -> AppResult<RiotAccountByPuuid> {
        let url = format!(
            "https://{}.api.riotgames.com/riot/account/v1/accounts/by-puuid/{}",
            regional_region.to_lowercase(),
            puuid
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn summoner_by_puuid(
        &self,
        api_key: &str,
        platform_region: &str,
        puuid: &str,
    ) -> AppResult<RiotSummonerResponse> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/summoner/v4/summoners/by-puuid/{}",
            platform_region.to_lowercase(),
            puuid
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn rank_by_summoner(
        &self,
        api_key: &str,
        platform_region: &str,
        summoner_id: &str,
    ) -> AppResult<RankData> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/league/v4/entries/by-summoner/{}",
            platform_region.to_lowercase(),
            summoner_id
        );

        let entries = self
            .request_json::<Vec<RiotLeagueEntry>>(Method::GET, &url, api_key)
            .await?;

        let rank = entries
            .iter()
            .find(|entry| entry.queue_type == "RANKED_SOLO_5x5")
            .map(|entry| RankData {
                tier: entry.tier.to_uppercase(),
                division: Some(entry.rank.clone()),
                lp: Some(entry.league_points),
            })
            .unwrap_or_default();

        Ok(rank)
    }

    pub async fn rank_by_puuid(
        &self,
        api_key: &str,
        platform_region: &str,
        puuid: &str,
    ) -> AppResult<RankData> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/league/v4/entries/by-puuid/{}",
            platform_region.to_lowercase(),
            puuid
        );

        let payload = self
            .request_json::<serde_json::Value>(Method::GET, &url, api_key)
            .await;

        let value = match payload {
            Ok(value) => value,
            Err(AppError::NotFound(_)) => return Ok(RankData::default()),
            Err(error) => return Err(error),
        };

        let entries: Vec<RiotLeagueEntry> = if value.is_array() {
            serde_json::from_value(value).map_err(|error| AppError::External {
                status: StatusCode::OK,
                message: format!("Failed to decode league entries array: {error}"),
            })?
        } else if value.is_object() {
            vec![
                serde_json::from_value(value).map_err(|error| AppError::External {
                    status: StatusCode::OK,
                    message: format!("Failed to decode league entry object: {error}"),
                })?,
            ]
        } else {
            Vec::new()
        };

        let rank = entries
            .iter()
            .find(|entry| entry.queue_type == "RANKED_SOLO_5x5")
            .map(|entry| RankData {
                tier: entry.tier.to_uppercase(),
                division: Some(entry.rank.clone()),
                lp: Some(entry.league_points),
            })
            .unwrap_or_default();

        Ok(rank)
    }

    pub async fn match_ids_by_puuid(
        &self,
        api_key: &str,
        regional_region: &str,
        puuid: &str,
        count: i32,
    ) -> AppResult<Vec<String>> {
        let count = count.clamp(1, 20);
        let url = format!(
            "https://{}.api.riotgames.com/lol/match/v5/matches/by-puuid/{}/ids?start=0&count={}",
            regional_region.to_lowercase(),
            puuid,
            count
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn match_details(
        &self,
        api_key: &str,
        regional_region: &str,
        match_id: &str,
    ) -> AppResult<RiotMatchResponse> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/match/v5/matches/{}",
            regional_region.to_lowercase(),
            match_id
        );

        self.request_json(Method::GET, &url, api_key).await
    }

    pub async fn active_game(
        &self,
        api_key: &str,
        platform_region: &str,
        summoner_id: &str,
    ) -> AppResult<Option<RiotSpectatorResponse>> {
        let url = format!(
            "https://{}.api.riotgames.com/lol/spectator/v5/active-games/by-summoner/{}",
            platform_region.to_lowercase(),
            summoner_id
        );

        match self
            .request_json::<RiotSpectatorResponse>(Method::GET, &url, api_key)
            .await
        {
            Ok(game) => Ok(Some(game)),
            Err(AppError::NotFound(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

pub fn queue_label(queue_id: i32) -> String {
    match queue_id {
        420 => "Ranked Solo/Duo".to_string(),
        440 => "Ranked Flex".to_string(),
        400 => "Normal Draft".to_string(),
        430 => "Normal Blind".to_string(),
        450 => "ARAM".to_string(),
        490 => "Quickplay".to_string(),
        _ => format!("Queue {}", queue_id),
    }
}

pub fn champion_label(champion_id: i32) -> String {
    format!("Champion {}", champion_id)
}

pub fn iso_from_millis(millis: i64) -> String {
    DateTime::<Utc>::from_timestamp_millis(millis)
        .unwrap_or_else(Utc::now)
        .to_rfc3339()
}

pub fn iso_from_game_start_millis(game_start_time: i64) -> String {
    if game_start_time > 0 {
        iso_from_millis(game_start_time)
    } else {
        (Utc::now() - TimeDelta::minutes(1)).to_rfc3339()
    }
}

pub fn kda(kills: i32, deaths: i32, assists: i32) -> String {
    if deaths <= 0 {
        return "Perfect".to_string();
    }

    let ratio = (kills + assists) as f64 / deaths as f64;
    format!("{ratio:.2}")
}

fn preview_body(body: &str) -> String {
    let compact = body.replace('\n', " ").replace('\r', " ");
    compact.chars().take(180).collect()
}

fn extract_status_message(body: &str) -> Option<String> {
    let json = serde_json::from_str::<serde_json::Value>(body).ok()?;
    let message = json.get("status")?.get("message")?.as_str()?;
    Some(message.to_string())
}
