use crate::error::{AppError, AppResult};
use crate::types::{
    AccountCardDto, AccountCreateDto, AccountDetailDto, AccountRecord, AccountUpdateDto, MatchDto,
    OpponentCacheRecord, RankData, SettingsDto, SettingsUpdateDto,
};
use chrono::Utc;
use rusqlite::{params, Connection, ErrorCode, OptionalExtension};
use std::collections::HashSet;
use std::path::Path;

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn initialize(db_path: &Path) -> AppResult<()> {
    let conn = open(db_path)?;
    migrate(&conn)?;
    ensure_default_settings(&conn)?;
    Ok(())
}

pub fn open(db_path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "
      PRAGMA journal_mode = WAL;
      PRAGMA foreign_keys = ON;
      PRAGMA synchronous = NORMAL;
    ",
    )?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
      CREATE TABLE IF NOT EXISTS settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        riot_api_key TEXT NOT NULL DEFAULT '',
        platform_region TEXT NOT NULL DEFAULT 'EUW1',
        regional_region TEXT NOT NULL DEFAULT 'EUROPE',
        ui_theme TEXT NOT NULL DEFAULT 'dark-minimal',
        ui_language TEXT NOT NULL DEFAULT 'en',
        live_poll_seconds INTEGER NOT NULL DEFAULT 90,
        auto_open_companion INTEGER NOT NULL DEFAULT 1,
        updated_at TEXT NOT NULL
      );

      CREATE TABLE IF NOT EXISTS accounts (
        id TEXT PRIMARY KEY,
        display_name TEXT,
        login_username TEXT NOT NULL,
        login_password TEXT NOT NULL,
        riot_game_name TEXT NOT NULL,
        riot_tag_line TEXT NOT NULL,
        platform_region TEXT NOT NULL DEFAULT 'EUW1',
        puuid TEXT,
        summoner_id TEXT,
        rank_tier TEXT NOT NULL DEFAULT 'UNRANKED',
        rank_division TEXT,
        rank_lp INTEGER,
        rank_icon_key TEXT NOT NULL DEFAULT 'UNRANKED',
        is_live_enabled INTEGER NOT NULL DEFAULT 1,
        last_rank_sync_at TEXT,
        last_history_sync_at TEXT,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL,
        UNIQUE(riot_game_name, riot_tag_line, platform_region)
      );

      CREATE TABLE IF NOT EXISTS matches (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        account_id TEXT NOT NULL,
        match_id TEXT NOT NULL,
        queue_id INTEGER NOT NULL,
        queue_label TEXT NOT NULL,
        champion_name TEXT NOT NULL,
        kills INTEGER NOT NULL,
        deaths INTEGER NOT NULL,
        assists INTEGER NOT NULL,
        win INTEGER NOT NULL,
        game_end_at TEXT NOT NULL,
        duration_seconds INTEGER NOT NULL,
        kda TEXT NOT NULL,
        UNIQUE(account_id, match_id),
        FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE CASCADE
      );

      CREATE TABLE IF NOT EXISTS opponent_cache (
        puuid TEXT PRIMARY KEY,
        riot_game_name TEXT NOT NULL,
        riot_tag_line TEXT NOT NULL,
        rank_tier TEXT NOT NULL,
        rank_division TEXT,
        rank_lp INTEGER,
        rank_icon_key TEXT NOT NULL,
        last_rank_sync_at TEXT NOT NULL,
        last_seen_at TEXT NOT NULL
      );
    ",
    )?;

    Ok(())
}

fn ensure_default_settings(conn: &Connection) -> AppResult<()> {
    let exists = conn.query_row("SELECT COUNT(*) FROM settings WHERE id = 1", [], |row| {
        row.get::<_, i64>(0)
    })?;

    if exists == 0 {
        conn.execute(
            "
        INSERT INTO settings(
          id,
          riot_api_key,
          platform_region,
          regional_region,
          ui_theme,
          ui_language,
          live_poll_seconds,
          auto_open_companion,
          updated_at
        ) VALUES(1, '', 'EUW1', 'EUROPE', 'dark-minimal', 'en', 90, 1, ?1)
      ",
            params![now_iso()],
        )?;
    }

    Ok(())
}

pub fn settings_get(conn: &Connection) -> AppResult<SettingsDto> {
    conn.query_row(
        "
        SELECT riot_api_key, platform_region, regional_region, ui_theme, ui_language,
               live_poll_seconds, auto_open_companion, updated_at
        FROM settings
        WHERE id = 1
      ",
        [],
        |row| {
            Ok(SettingsDto {
                riot_api_key: row.get(0)?,
                platform_region: row.get(1)?,
                regional_region: row.get(2)?,
                ui_theme: row.get(3)?,
                ui_language: row.get(4)?,
                live_poll_seconds: row.get(5)?,
                auto_open_companion: row.get::<_, i32>(6)? == 1,
                updated_at: row.get(7)?,
            })
        },
    )
    .map_err(Into::into)
}

pub fn settings_upsert(conn: &Connection, input: SettingsUpdateDto) -> AppResult<SettingsDto> {
    let current = settings_get(conn)?;

    let riot_api_key = input
        .riot_api_key
        .map(|value| value.trim().to_string())
        .unwrap_or(current.riot_api_key);
    let ui_theme = input.ui_theme.unwrap_or(current.ui_theme);
    let ui_language = input.ui_language.unwrap_or(current.ui_language);
    let live_poll_seconds = input
        .live_poll_seconds
        .unwrap_or(current.live_poll_seconds)
        .clamp(15, 300);
    let auto_open_companion = input
        .auto_open_companion
        .unwrap_or(current.auto_open_companion);

    conn.execute(
        "
      UPDATE settings
      SET riot_api_key = ?1,
          ui_theme = ?2,
          ui_language = ?3,
          live_poll_seconds = ?4,
          auto_open_companion = ?5,
          updated_at = ?6
      WHERE id = 1
    ",
        params![
            riot_api_key,
            ui_theme,
            ui_language,
            live_poll_seconds,
            if auto_open_companion { 1 } else { 0 },
            now_iso()
        ],
    )?;

    settings_get(conn)
}

pub fn accounts_list(
    conn: &Connection,
    in_game_ids: &HashSet<String>,
) -> AppResult<Vec<AccountCardDto>> {
    let mut stmt = conn.prepare(
        "
      SELECT
        id,
        display_name,
        riot_game_name,
        riot_tag_line,
        rank_tier,
        rank_division,
        rank_lp,
        rank_icon_key,
        last_rank_sync_at
      FROM accounts
      ORDER BY updated_at DESC
    ",
    )?;

    let rows = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let game_name: String = row.get(2)?;
        let tag_line: String = row.get(3)?;

        Ok(AccountCardDto {
            id: id.clone(),
            display_name: row.get(1)?,
            riot_id: format!("{}#{}", game_name, tag_line),
            rank_tier: row.get(4)?,
            rank_division: row.get(5)?,
            rank_lp: row.get(6)?,
            rank_icon_key: row.get(7)?,
            is_in_game: in_game_ids.contains(&id),
            last_rank_sync_at: row.get(8)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn account_get_record(conn: &Connection, account_id: &str) -> AppResult<AccountRecord> {
    conn.query_row(
        "
        SELECT
          id,
          display_name,
          login_username,
          login_password,
          riot_game_name,
          riot_tag_line,
          puuid,
          summoner_id,
          rank_tier,
          rank_division,
          rank_lp,
          rank_icon_key,
          is_live_enabled,
          last_rank_sync_at,
          last_history_sync_at,
          created_at,
          updated_at
        FROM accounts
        WHERE id = ?1
      ",
        params![account_id],
        |row| {
            Ok(AccountRecord {
                id: row.get(0)?,
                display_name: row.get(1)?,
                login_username: row.get(2)?,
                login_password: row.get(3)?,
                riot_game_name: row.get(4)?,
                riot_tag_line: row.get(5)?,
                puuid: row.get(6)?,
                summoner_id: row.get(7)?,
                rank_tier: row.get(8)?,
                rank_division: row.get(9)?,
                rank_lp: row.get(10)?,
                rank_icon_key: row.get(11)?,
                is_live_enabled: row.get::<_, i32>(12)? == 1,
                last_rank_sync_at: row.get(13)?,
                last_history_sync_at: row.get(14)?,
                created_at: row.get(15)?,
                updated_at: row.get(16)?,
            })
        },
    )
    .map_err(|error| {
        if matches!(error, rusqlite::Error::QueryReturnedNoRows) {
            AppError::NotFound("Account not found".to_string())
        } else {
            AppError::Database(error)
        }
    })
}

pub fn account_to_detail(record: AccountRecord, in_game_ids: &HashSet<String>) -> AccountDetailDto {
    AccountDetailDto {
        id: record.id.clone(),
        display_name: record.display_name,
        login_username: record.login_username,
        login_password: record.login_password,
        riot_game_name: record.riot_game_name,
        riot_tag_line: record.riot_tag_line,
        puuid: record.puuid,
        summoner_id: record.summoner_id,
        rank_tier: record.rank_tier,
        rank_division: record.rank_division,
        rank_lp: record.rank_lp,
        rank_icon_key: record.rank_icon_key,
        is_live_enabled: record.is_live_enabled,
        is_in_game: in_game_ids.contains(&record.id),
        last_rank_sync_at: record.last_rank_sync_at,
        last_history_sync_at: record.last_history_sync_at,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

pub fn account_insert(
    conn: &Connection,
    account_id: &str,
    input: &AccountCreateDto,
) -> AppResult<()> {
    let timestamp = now_iso();
    let display_name = input.display_name.as_ref().and_then(clean_nullable);
    let login_username = input.login_username.trim();
    let login_password = input.login_password.as_str();
    let riot_game_name = input.riot_game_name.trim();
    let riot_tag_line = input.riot_tag_line.trim();

    if login_username.is_empty()
        || login_password.trim().is_empty()
        || riot_game_name.is_empty()
        || riot_tag_line.is_empty()
    {
        return Err(AppError::Validation(
            "login username, login password, game name, and tag line are required".to_string(),
        ));
    }

    let result = conn.execute(
        "
      INSERT INTO accounts(
        id,
        display_name,
        login_username,
        login_password,
        riot_game_name,
        riot_tag_line,
        platform_region,
        rank_tier,
        rank_icon_key,
        is_live_enabled,
        created_at,
        updated_at
      )
      VALUES(?1, ?2, ?3, ?4, ?5, ?6, 'EUW1', 'UNRANKED', 'UNRANKED', 1, ?7, ?8)
    ",
        params![
            account_id,
            display_name,
            login_username,
            login_password,
            riot_game_name,
            riot_tag_line,
            timestamp,
            timestamp
        ],
    );

    match result {
        Ok(_) => Ok(()),
        Err(error) => {
            if let rusqlite::Error::SqliteFailure(inner, _) = &error {
                if inner.code == ErrorCode::ConstraintViolation {
                    return Err(AppError::Conflict(
                        "This Riot ID already exists for EUW1".to_string(),
                    ));
                }
            }

            Err(AppError::Database(error))
        }
    }
}

pub fn account_update(
    conn: &Connection,
    account_id: &str,
    input: &AccountUpdateDto,
) -> AppResult<()> {
    let display_name = input.display_name.as_ref().and_then(clean_nullable);
    let login_username = input.login_username.trim();
    let login_password = input.login_password.as_str();
    let riot_game_name = input.riot_game_name.trim();
    let riot_tag_line = input.riot_tag_line.trim();

    if login_username.is_empty()
        || login_password.trim().is_empty()
        || riot_game_name.is_empty()
        || riot_tag_line.is_empty()
    {
        return Err(AppError::Validation(
            "login username, login password, game name, and tag line are required".to_string(),
        ));
    }

    let result = conn.execute(
        "
      UPDATE accounts
      SET
        display_name = ?1,
        login_username = ?2,
        login_password = ?3,
        riot_game_name = ?4,
        riot_tag_line = ?5,
        is_live_enabled = ?6,
        updated_at = ?7
      WHERE id = ?8
    ",
        params![
            display_name,
            login_username,
            login_password,
            riot_game_name,
            riot_tag_line,
            if input.is_live_enabled { 1 } else { 0 },
            now_iso(),
            account_id,
        ],
    );

    match result {
        Ok(0) => Err(AppError::NotFound("Account not found".to_string())),
        Ok(_) => Ok(()),
        Err(error) => {
            if let rusqlite::Error::SqliteFailure(inner, _) = &error {
                if inner.code == ErrorCode::ConstraintViolation {
                    return Err(AppError::Conflict(
                        "Another account already uses this Riot ID".to_string(),
                    ));
                }
            }
            Err(AppError::Database(error))
        }
    }
}

pub fn account_delete(conn: &Connection, account_id: &str) -> AppResult<()> {
    let deleted = conn.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])?;

    if deleted == 0 {
        return Err(AppError::NotFound("Account not found".to_string()));
    }

    Ok(())
}

pub fn matches_list(conn: &Connection, account_id: &str, limit: i64) -> AppResult<Vec<MatchDto>> {
    let safe_limit = limit.clamp(1, 50);

    let mut stmt = conn.prepare(
        "
      SELECT
        match_id,
        queue_id,
        queue_label,
        champion_name,
        kills,
        deaths,
        assists,
        win,
        game_end_at,
        duration_seconds,
        kda
      FROM matches
      WHERE account_id = ?1
      ORDER BY game_end_at DESC
      LIMIT ?2
    ",
    )?;

    let rows = stmt.query_map(params![account_id, safe_limit], |row| {
        Ok(MatchDto {
            match_id: row.get(0)?,
            queue_id: row.get(1)?,
            queue_label: row.get(2)?,
            champion_name: row.get(3)?,
            kills: row.get(4)?,
            deaths: row.get(5)?,
            assists: row.get(6)?,
            win: row.get::<_, i32>(7)? == 1,
            game_end_at: row.get(8)?,
            duration_seconds: row.get(9)?,
            kda: row.get(10)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn matches_upsert(
    conn: &Connection,
    account_id: &str,
    matches: &[MatchDto],
) -> AppResult<usize> {
    let mut stmt = conn.prepare(
        "
      INSERT INTO matches(
        account_id,
        match_id,
        queue_id,
        queue_label,
        champion_name,
        kills,
        deaths,
        assists,
        win,
        game_end_at,
        duration_seconds,
        kda
      )
      VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
      ON CONFLICT(account_id, match_id) DO UPDATE SET
        queue_id = excluded.queue_id,
        queue_label = excluded.queue_label,
        champion_name = excluded.champion_name,
        kills = excluded.kills,
        deaths = excluded.deaths,
        assists = excluded.assists,
        win = excluded.win,
        game_end_at = excluded.game_end_at,
        duration_seconds = excluded.duration_seconds,
        kda = excluded.kda
    ",
    )?;

    let mut count = 0_usize;
    for item in matches {
        stmt.execute(params![
            account_id,
            &item.match_id,
            item.queue_id,
            &item.queue_label,
            &item.champion_name,
            item.kills,
            item.deaths,
            item.assists,
            if item.win { 1 } else { 0 },
            &item.game_end_at,
            item.duration_seconds,
            &item.kda
        ])?;
        count += 1;
    }

    Ok(count)
}

pub fn account_set_riot_identity(
    conn: &Connection,
    account_id: &str,
    puuid: &str,
    summoner_id: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "
      UPDATE accounts
      SET
        puuid = ?1,
        summoner_id = ?2,
        updated_at = ?3
      WHERE id = ?4
    ",
        params![puuid, summoner_id, now_iso(), account_id],
    )?;

    Ok(())
}

pub fn account_set_rank(conn: &Connection, account_id: &str, rank: &RankData) -> AppResult<()> {
    let rank_time = now_iso();
    conn.execute(
        "
      UPDATE accounts
      SET
        rank_tier = ?1,
        rank_division = ?2,
        rank_lp = ?3,
        rank_icon_key = ?4,
        last_rank_sync_at = ?5,
        updated_at = ?6
      WHERE id = ?7
    ",
        params![
            &rank.tier,
            &rank.division,
            rank.lp,
            rank.icon_key(),
            rank_time,
            now_iso(),
            account_id
        ],
    )?;

    Ok(())
}

pub fn account_set_history_sync(conn: &Connection, account_id: &str) -> AppResult<()> {
    conn.execute(
        "
      UPDATE accounts
      SET
        last_history_sync_at = ?1,
        updated_at = ?2
      WHERE id = ?3
    ",
        params![now_iso(), now_iso(), account_id],
    )?;

    Ok(())
}

pub fn live_enabled_accounts(conn: &Connection) -> AppResult<Vec<AccountRecord>> {
    let mut stmt = conn.prepare(
        "
      SELECT
        id,
        display_name,
        login_username,
        login_password,
        riot_game_name,
        riot_tag_line,
        puuid,
        summoner_id,
        rank_tier,
        rank_division,
        rank_lp,
        rank_icon_key,
        is_live_enabled,
        last_rank_sync_at,
        last_history_sync_at,
        created_at,
        updated_at
      FROM accounts
      WHERE is_live_enabled = 1
      ORDER BY updated_at DESC
    ",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(AccountRecord {
            id: row.get(0)?,
            display_name: row.get(1)?,
            login_username: row.get(2)?,
            login_password: row.get(3)?,
            riot_game_name: row.get(4)?,
            riot_tag_line: row.get(5)?,
            puuid: row.get(6)?,
            summoner_id: row.get(7)?,
            rank_tier: row.get(8)?,
            rank_division: row.get(9)?,
            rank_lp: row.get(10)?,
            rank_icon_key: row.get(11)?,
            is_live_enabled: row.get::<_, i32>(12)? == 1,
            last_rank_sync_at: row.get(13)?,
            last_history_sync_at: row.get(14)?,
            created_at: row.get(15)?,
            updated_at: row.get(16)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn opponent_cache_get(
    conn: &Connection,
    puuid: &str,
) -> AppResult<Option<OpponentCacheRecord>> {
    conn.query_row(
        "
      SELECT
        puuid,
        riot_game_name,
        riot_tag_line,
        rank_tier,
        rank_division,
        rank_lp,
        rank_icon_key,
        last_rank_sync_at,
        last_seen_at
      FROM opponent_cache
      WHERE puuid = ?1
      ",
        params![puuid],
        |row| {
            Ok(OpponentCacheRecord {
                puuid: row.get(0)?,
                riot_game_name: row.get(1)?,
                riot_tag_line: row.get(2)?,
                rank_tier: row.get(3)?,
                rank_division: row.get(4)?,
                rank_lp: row.get(5)?,
                rank_icon_key: row.get(6)?,
                last_rank_sync_at: row.get(7)?,
                last_seen_at: row.get(8)?,
            })
        },
    )
    .optional()
    .map_err(Into::into)
}

pub fn opponent_cache_upsert(conn: &Connection, cache: &OpponentCacheRecord) -> AppResult<()> {
    conn.execute(
        "
      INSERT INTO opponent_cache(
        puuid,
        riot_game_name,
        riot_tag_line,
        rank_tier,
        rank_division,
        rank_lp,
        rank_icon_key,
        last_rank_sync_at,
        last_seen_at
      )
      VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
      ON CONFLICT(puuid) DO UPDATE SET
        riot_game_name = excluded.riot_game_name,
        riot_tag_line = excluded.riot_tag_line,
        rank_tier = excluded.rank_tier,
        rank_division = excluded.rank_division,
        rank_lp = excluded.rank_lp,
        rank_icon_key = excluded.rank_icon_key,
        last_rank_sync_at = excluded.last_rank_sync_at,
        last_seen_at = excluded.last_seen_at
    ",
        params![
            &cache.puuid,
            &cache.riot_game_name,
            &cache.riot_tag_line,
            &cache.rank_tier,
            &cache.rank_division,
            cache.rank_lp,
            &cache.rank_icon_key,
            &cache.last_rank_sync_at,
            &cache.last_seen_at,
        ],
    )?;

    Ok(())
}

pub fn touch_opponent_cache(conn: &Connection, puuid: &str) -> AppResult<()> {
    conn.execute(
        "
      UPDATE opponent_cache
      SET last_seen_at = ?1
      WHERE puuid = ?2
    ",
        params![now_iso(), puuid],
    )?;

    Ok(())
}

fn clean_nullable(value: &String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
