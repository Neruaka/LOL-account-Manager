use crate::db;
use crate::error::{AppError, AppResult};
use crate::riot::{iso_from_millis, kda, queue_label};
use crate::state::AppState;
use crate::types::{MatchDto, OpponentCacheRecord, RankData, SettingsDto, SyncResultDto};
use chrono::{DateTime, Utc};

pub async fn sync_account(
    state: &AppState,
    account_id: &str,
    match_count: i32,
) -> AppResult<SyncResultDto> {
    let (settings, account) = {
        let conn = state.connection()?;
        let settings = db::settings_get(&conn)?;
        let account = db::account_get_record(&conn, account_id)?;
        (settings, account)
    };

    if settings.riot_api_key.trim().is_empty() {
        return Ok(SyncResultDto {
            account_id: account_id.to_string(),
            synced_rank: false,
            synced_matches: 0,
            status: "skipped".to_string(),
            message: "Riot API key is empty. Configure it in Settings.".to_string(),
            synced_at: db::now_iso(),
        });
    }

    let riot_account = state
        .riot_client
        .account_by_riot_id(
            &settings.riot_api_key,
            &settings.regional_region,
            &account.riot_game_name,
            &account.riot_tag_line,
        )
        .await?;

    let summoner = state
        .riot_client
        .summoner_by_puuid(
            &settings.riot_api_key,
            &settings.platform_region,
            &riot_account.puuid,
        )
        .await?;

    let mut summoner_id = summoner.id.clone().or(account.summoner_id.clone());
    if summoner_id.is_none() {
        summoner_id =
            resolve_summoner_id_from_recent_match(state, &settings, &riot_account.puuid).await;
    }

    let rank = match state
        .riot_client
        .rank_by_puuid(
            &settings.riot_api_key,
            &settings.platform_region,
            &riot_account.puuid,
        )
        .await
    {
        Ok(rank) => rank,
        Err(_) => {
            if let Some(ref sid) = summoner_id {
                state
                    .riot_client
                    .rank_by_summoner(&settings.riot_api_key, &settings.platform_region, sid)
                    .await
                    .unwrap_or_default()
            } else {
                RankData::default()
            }
        }
    };

    {
        let conn = state.connection()?;
        db::account_set_riot_identity(
            &conn,
            account_id,
            &riot_account.puuid,
            summoner_id.as_deref(),
        )?;
        db::account_set_rank(&conn, account_id, &rank)?;
    }

    let match_ids = state
        .riot_client
        .match_ids_by_puuid(
            &settings.riot_api_key,
            &settings.regional_region,
            &riot_account.puuid,
            match_count,
        )
        .await
        .unwrap_or_default();

    let mut matches = Vec::new();

    for match_id in match_ids {
        let detail = match state
            .riot_client
            .match_details(&settings.riot_api_key, &settings.regional_region, &match_id)
            .await
        {
            Ok(value) => value,
            Err(_) => continue,
        };

        let participant = detail
            .info
            .participants
            .iter()
            .find(|item| item.puuid == riot_account.puuid);

        let Some(player) = participant else {
            continue;
        };

        let game_end_timestamp = detail
            .info
            .game_end_timestamp
            .unwrap_or_else(|| Utc::now().timestamp_millis());

        matches.push(MatchDto {
            match_id,
            queue_id: detail.info.queue_id,
            queue_label: queue_label(detail.info.queue_id),
            champion_name: player.champion_name.clone(),
            kills: player.kills,
            deaths: player.deaths,
            assists: player.assists,
            win: player.win,
            game_end_at: iso_from_millis(game_end_timestamp),
            duration_seconds: detail.info.game_duration,
            kda: kda(player.kills, player.deaths, player.assists),
        });
    }

    let synced_matches = {
        let conn = state.connection()?;
        let inserted = db::matches_upsert(&conn, account_id, &matches)?;
        db::account_set_history_sync(&conn, account_id)?;
        inserted
    };

    Ok(SyncResultDto {
        account_id: account_id.to_string(),
        synced_rank: true,
        synced_matches: synced_matches as i32,
        status: "ok".to_string(),
        message: format!("Synced rank and {} matches", synced_matches),
        synced_at: db::now_iso(),
    })
}

pub async fn sync_opponent_cache(
    state: &AppState,
    settings: &SettingsDto,
    puuid: &str,
) -> AppResult<OpponentCacheRecord> {
    let current = {
        let conn = state.connection()?;
        db::opponent_cache_get(&conn, puuid)?
    };

    if let Some(cache) = current {
        if !is_cache_stale(&cache.last_rank_sync_at, 6) {
            let conn = state.connection()?;
            db::touch_opponent_cache(&conn, puuid)?;
            return Ok(cache);
        }
    }

    if settings.riot_api_key.trim().is_empty() {
        return Ok(OpponentCacheRecord {
            puuid: puuid.to_string(),
            riot_game_name: "Unknown".to_string(),
            riot_tag_line: "NA".to_string(),
            rank_tier: "UNRANKED".to_string(),
            rank_division: None,
            rank_lp: None,
            rank_icon_key: "UNRANKED".to_string(),
            last_rank_sync_at: db::now_iso(),
            last_seen_at: db::now_iso(),
        });
    }

    let account_identity = state
        .riot_client
        .account_by_puuid(&settings.riot_api_key, &settings.regional_region, puuid)
        .await
        .ok();

    let game_name = account_identity
        .as_ref()
        .and_then(|value| value.game_name.clone())
        .unwrap_or_else(|| "Unknown".to_string());
    let tag_line = account_identity
        .as_ref()
        .and_then(|value| value.tag_line.clone())
        .unwrap_or_else(|| "NA".to_string());

    let rank = state
        .riot_client
        .rank_by_puuid(&settings.riot_api_key, &settings.platform_region, puuid)
        .await
        .unwrap_or_default();

    let cache = OpponentCacheRecord {
        puuid: puuid.to_string(),
        riot_game_name: game_name,
        riot_tag_line: tag_line,
        rank_tier: rank.tier.clone(),
        rank_division: rank.division.clone(),
        rank_lp: rank.lp,
        rank_icon_key: rank.icon_key(),
        last_rank_sync_at: db::now_iso(),
        last_seen_at: db::now_iso(),
    };

    let conn = state.connection()?;
    db::opponent_cache_upsert(&conn, &cache)?;

    Ok(cache)
}

fn is_cache_stale(timestamp: &str, hours: i64) -> bool {
    if timestamp.trim().is_empty() {
        return true;
    }

    let Ok(parsed) = DateTime::parse_from_rfc3339(timestamp) else {
        return true;
    };

    let age = Utc::now() - parsed.with_timezone(&Utc);
    age.num_hours() >= hours
}

async fn resolve_summoner_id_from_recent_match(
    state: &AppState,
    settings: &SettingsDto,
    puuid: &str,
) -> Option<String> {
    let ids = state
        .riot_client
        .match_ids_by_puuid(&settings.riot_api_key, &settings.regional_region, puuid, 1)
        .await
        .ok()?;

    let latest_id = ids.first()?;
    let detail = state
        .riot_client
        .match_details(&settings.riot_api_key, &settings.regional_region, latest_id)
        .await
        .ok()?;

    detail
        .info
        .participants
        .iter()
        .find(|participant| participant.puuid == puuid)
        .and_then(|participant| participant.summoner_id.clone())
}

pub fn ensure_api_key(settings: &SettingsDto) -> AppResult<()> {
    if settings.riot_api_key.trim().is_empty() {
        return Err(AppError::Validation(
            "Riot API key is empty. Configure it in Settings first.".to_string(),
        ));
    }

    Ok(())
}
