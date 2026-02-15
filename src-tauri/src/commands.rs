use crate::db;
use crate::error::{AppError, AppResult};
use crate::live;
use crate::services::{ensure_api_key, sync_account};
use crate::state::AppState;
use crate::types::{
    AccountCardDto, AccountCreateDto, AccountDetailDto, AccountUpdateDto, ApiErrorDto,
    KeyValidationDto, LiveSnapshotDto, MatchDto, SettingsDto, SettingsUpdateDto, SyncResultDto,
};
use tauri::{Manager, State};

fn into_api_error<T>(result: AppResult<T>) -> Result<T, ApiErrorDto> {
    result.map_err(Into::into)
}

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<SettingsDto, ApiErrorDto> {
    let conn = into_api_error(state.connection())?;
    into_api_error(db::settings_get(&conn))
}

#[tauri::command]
pub async fn settings_upsert(
    state: State<'_, AppState>,
    input: SettingsUpdateDto,
) -> Result<SettingsDto, ApiErrorDto> {
    let conn = into_api_error(state.connection())?;
    into_api_error(db::settings_upsert(&conn, input))
}

#[tauri::command]
pub async fn settings_validate_riot_key(
    state: State<'_, AppState>,
    api_key: Option<String>,
) -> Result<KeyValidationDto, ApiErrorDto> {
    let settings = {
        let conn = into_api_error(state.connection())?;
        into_api_error(db::settings_get(&conn))?
    };

    let key_to_validate = api_key.unwrap_or(settings.riot_api_key).trim().to_string();

    if key_to_validate.is_empty() {
        return Ok(KeyValidationDto {
            valid: false,
            status: "invalid".to_string(),
            message: "Riot API key is empty".to_string(),
            retry_after_seconds: None,
        });
    }

    match state
        .riot_client
        .validate_key(&key_to_validate, &settings.platform_region)
        .await
    {
        Ok(status) => Ok(KeyValidationDto {
            valid: true,
            status: "valid".to_string(),
            message: format!("Key is valid for platform {}", status.id),
            retry_after_seconds: None,
        }),
        Err(AppError::RateLimited {
            message,
            retry_after_seconds,
        }) => Ok(KeyValidationDto {
            valid: false,
            status: "rate_limited".to_string(),
            message,
            retry_after_seconds: Some(retry_after_seconds),
        }),
        Err(AppError::Unauthorized(message)) | Err(AppError::Forbidden(message)) => {
            Ok(KeyValidationDto {
                valid: false,
                status: "invalid".to_string(),
                message,
                retry_after_seconds: None,
            })
        }
        Err(error) => Err(error.into()),
    }
}

#[tauri::command]
pub async fn accounts_list(state: State<'_, AppState>) -> Result<Vec<AccountCardDto>, ApiErrorDto> {
    let in_game_ids = state.in_game_ids().await;
    let conn = into_api_error(state.connection())?;
    into_api_error(db::accounts_list(&conn, &in_game_ids))
}

#[tauri::command]
pub async fn accounts_get(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<AccountDetailDto, ApiErrorDto> {
    let in_game_ids = state.in_game_ids().await;
    let conn = into_api_error(state.connection())?;
    let account = into_api_error(db::account_get_record(&conn, &account_id))?;
    Ok(db::account_to_detail(account, &in_game_ids))
}

#[tauri::command]
pub async fn accounts_create(
    state: State<'_, AppState>,
    input: AccountCreateDto,
) -> Result<AccountDetailDto, ApiErrorDto> {
    let account_id = uuid::Uuid::new_v4().to_string();

    {
        let conn = into_api_error(state.connection())?;
        into_api_error(db::account_insert(&conn, &account_id, &input))?;
    }

    if let Err(error) = sync_account(&state, &account_id, 10).await {
        log::warn!("initial sync failed for {}: {}", account_id, error);
    }

    accounts_get(state, account_id).await
}

#[tauri::command]
pub async fn accounts_update(
    state: State<'_, AppState>,
    account_id: String,
    input: AccountUpdateDto,
) -> Result<AccountDetailDto, ApiErrorDto> {
    {
        let conn = into_api_error(state.connection())?;
        into_api_error(db::account_update(&conn, &account_id, &input))?;
    }

    if let Err(error) = sync_account(&state, &account_id, 10).await {
        log::warn!("sync after update failed for {}: {}", account_id, error);
    }

    accounts_get(state, account_id).await
}

#[tauri::command]
pub async fn accounts_delete(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<(), ApiErrorDto> {
    let conn = into_api_error(state.connection())?;
    into_api_error(db::account_delete(&conn, &account_id))
}

#[tauri::command]
pub async fn accounts_sync(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<SyncResultDto, ApiErrorDto> {
    {
        let conn = into_api_error(state.connection())?;
        let settings = into_api_error(db::settings_get(&conn))?;
        into_api_error(ensure_api_key(&settings))?;
    }

    into_api_error(sync_account(&state, &account_id, 20).await)
}

#[tauri::command]
pub async fn history_list(
    state: State<'_, AppState>,
    account_id: String,
    limit: Option<i64>,
) -> Result<Vec<MatchDto>, ApiErrorDto> {
    let conn = into_api_error(state.connection())?;
    into_api_error(db::matches_list(&conn, &account_id, limit.unwrap_or(20)))
}

#[tauri::command]
pub async fn live_snapshot(state: State<'_, AppState>) -> Result<LiveSnapshotDto, ApiErrorDto> {
    let snapshot = state.live_snapshot.read().await;
    Ok(snapshot.clone())
}

#[tauri::command]
pub async fn companion_show(
    app: tauri::AppHandle,
    _state: State<'_, AppState>,
) -> Result<(), ApiErrorDto> {
    if app.get_webview_window("companion").is_none() {
        if let Err(error) = live::ensure_companion_window(&app) {
            return Err(ApiErrorDto {
                code: "WINDOW_ERROR".to_string(),
                message: error.to_string(),
                retry_after_seconds: None,
            });
        }
    }

    let window = app
        .get_webview_window("companion")
        .ok_or_else(|| ApiErrorDto {
            code: "WINDOW_ERROR".to_string(),
            message: "Companion window is not available".to_string(),
            retry_after_seconds: None,
        })?;

    if let Err(error) = window.show() {
        return Err(ApiErrorDto {
            code: "WINDOW_ERROR".to_string(),
            message: error.to_string(),
            retry_after_seconds: None,
        });
    }

    let _ = window.set_focus();

    Ok(())
}

#[tauri::command]
pub async fn companion_hide(
    app: tauri::AppHandle,
    _state: State<'_, AppState>,
) -> Result<(), ApiErrorDto> {
    let Some(window) = app.get_webview_window("companion") else {
        return Ok(());
    };

    if let Err(error) = window.hide() {
        return Err(ApiErrorDto {
            code: "WINDOW_ERROR".to_string(),
            message: error.to_string(),
            retry_after_seconds: None,
        });
    }

    Ok(())
}

#[tauri::command]
pub async fn devtools_open(
    app: tauri::AppHandle,
    label: Option<String>,
) -> Result<(), ApiErrorDto> {
    let target = label.unwrap_or_else(|| "main".to_string());

    let window = app.get_webview_window(&target).ok_or_else(|| ApiErrorDto {
        code: "WINDOW_ERROR".to_string(),
        message: format!("Window '{target}' not found"),
        retry_after_seconds: None,
    })?;

    window.open_devtools();
    Ok(())
}
