use crate::db;
use crate::riot::{champion_label, iso_from_game_start_millis, queue_label};
use crate::services::sync_opponent_cache;
use crate::state::AppState;
use crate::types::{LiveAccountDto, LiveOpponentDto, LiveSnapshotDto, OpponentCacheRecord};
use std::collections::HashSet;
use tauri::Emitter;
use tauri::Manager;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder};

pub fn ensure_companion_window(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("companion").is_some() {
        return Ok(());
    }

    let companion = WebviewWindowBuilder::new(
        app,
        "companion",
        WebviewUrl::App("index.html#/companion".into()),
    )
    .title("LoL Companion")
    .inner_size(420.0, 700.0)
    .resizable(true)
    .devtools(true)
    .always_on_top(true)
    .visible(false)
    .build()?;

    companion.set_skip_taskbar(true)?;

    Ok(())
}

pub fn start_scheduler(app: AppHandle, state: AppState) {
    tauri::async_runtime::spawn(async move {
        loop {
            let poll_seconds = match refresh_live_snapshot(&state).await {
                Ok(snapshot) => {
                    let _ = app.emit("live_snapshot_updated", snapshot);
                    read_poll_interval(&state).unwrap_or(90)
                }
                Err(error) => {
                    log::warn!("live refresh failed: {}", error);
                    read_poll_interval(&state).unwrap_or(90)
                }
            };

            tokio::time::sleep(std::time::Duration::from_secs(poll_seconds.max(15))).await;
        }
    });
}

fn read_poll_interval(state: &AppState) -> Option<u64> {
    let conn = state.connection().ok()?;
    let settings = db::settings_get(&conn).ok()?;
    Some(settings.live_poll_seconds)
}

pub async fn refresh_live_snapshot(state: &AppState) -> crate::error::AppResult<LiveSnapshotDto> {
    let (settings, accounts) = {
        let conn = state.connection()?;
        let settings = db::settings_get(&conn)?;
        let accounts = db::live_enabled_accounts(&conn)?;
        (settings, accounts)
    };

    let mut accounts_in_game = Vec::new();

    for account in accounts {
        let Some(summoner_id) = account.summoner_id.as_ref() else {
            continue;
        };

        if settings.riot_api_key.trim().is_empty() {
            continue;
        }

        let active_game = match state
            .riot_client
            .active_game(
                &settings.riot_api_key,
                &settings.platform_region,
                summoner_id,
            )
            .await
        {
            Ok(result) => result,
            Err(error) => {
                log::debug!("active game fetch failed for {}: {}", account.id, error);
                None
            }
        };

        let Some(game) = active_game else {
            continue;
        };

        let my_participant = game
            .participants
            .iter()
            .find(|participant| participant.summoner_id == *summoner_id);

        let Some(me) = my_participant else {
            continue;
        };

        let my_team = me.team_id;
        let mut seen_puuids = HashSet::new();
        let mut opponents = Vec::new();

        for participant in game
            .participants
            .iter()
            .filter(|participant| participant.team_id != my_team)
        {
            if opponents.len() >= 5 {
                break;
            }

            let puuid = participant
                .puuid
                .clone()
                .unwrap_or_else(|| format!("summoner:{}", participant.summoner_id));

            if seen_puuids.contains(&puuid) {
                continue;
            }
            seen_puuids.insert(puuid.clone());

            let cached = if puuid.starts_with("summoner:") {
                None
            } else {
                sync_opponent_cache(state, &settings, &puuid).await.ok()
            };

            opponents.push(build_live_opponent(participant, &puuid, cached));
        }

        accounts_in_game.push(LiveAccountDto {
            account_id: account.id.clone(),
            riot_id: format!("{}#{}", account.riot_game_name, account.riot_tag_line),
            champion: champion_label(me.champion_id),
            queue_label: queue_label(game.game_queue_config_id),
            started_at: iso_from_game_start_millis(game.game_start_time),
            opponents,
        });
    }

    let snapshot = LiveSnapshotDto {
        updated_at: db::now_iso(),
        accounts_in_game,
    };

    let mut target = state.live_snapshot.write().await;
    *target = snapshot.clone();

    Ok(snapshot)
}

fn build_live_opponent(
    participant: &crate::types::RiotSpectatorParticipant,
    fallback_puuid: &str,
    cached: Option<OpponentCacheRecord>,
) -> LiveOpponentDto {
    if let Some(cache) = cached {
        return LiveOpponentDto {
            puuid: cache.puuid,
            riot_id: format!("{}#{}", cache.riot_game_name, cache.riot_tag_line),
            champion: champion_label(participant.champion_id),
            rank_tier: cache.rank_tier,
            rank_division: cache.rank_division,
            rank_lp: cache.rank_lp,
            rank_icon_key: cache.rank_icon_key,
        };
    }

    let riot_id = participant
        .riot_id
        .as_ref()
        .cloned()
        .or_else(|| {
            let game_name = participant.riot_id_game_name.as_ref()?;
            let tag_line = participant.riot_id_tagline.as_ref()?;
            Some(format!("{}#{}", game_name, tag_line))
        })
        .unwrap_or_else(|| "Unknown#NA".to_string());

    LiveOpponentDto {
        puuid: fallback_puuid.to_string(),
        riot_id,
        champion: champion_label(participant.champion_id),
        rank_tier: "UNRANKED".to_string(),
        rank_division: None,
        rank_lp: None,
        rank_icon_key: "UNRANKED".to_string(),
    }
}
