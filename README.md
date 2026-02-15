# LoL Account Manager (Local MVP)

Local desktop app for managing multiple League of Legends accounts with Riot API sync, built with:
- Tauri v2 (Rust backend)
- React + TypeScript + Vite (frontend)
- SQLite (local storage)

## Implemented MVP Scope

- Accounts page with Riot ID cards, SoloQ rank + rank icons, and live status (`In Game`/`Idle`).
- Account detail page:
  - Local username/password display.
  - Show/hide password toggle.
  - Copy username/password actions.
  - Riot profile info + manual `Sync now`.
  - Match history list (20 latest synced matches).
- Add Account page with duplicate Riot ID protection.
- Settings page:
  - Riot API key storage and validation.
  - Live polling interval and auto-open companion toggle.
- Companion window (always-on-top):
  - Shows accounts currently in game.
  - Shows up to 5 opponents with cached rank information.

## Riot Region Defaults

- Platform region: `EUW1`
- Regional routing: `EUROPE`
- Rank displayed on cards: `RANKED_SOLO_5x5`

## Commands Implemented (Tauri)

- `settings_get`
- `settings_upsert`
- `settings_validate_riot_key`
- `accounts_list`
- `accounts_get`
- `accounts_create`
- `accounts_update`
- `accounts_delete`
- `accounts_sync`
- `history_list`
- `live_snapshot`
- `companion_show`
- `companion_hide`

## Run (Frontend only)

```bash
npm install
npm run dev
```

## Run (Full Tauri desktop)

Prerequisites on Windows:
- Rust toolchain via rustup
- Microsoft Visual Studio Build Tools with C++ + Windows SDK
- WebView2 Runtime

Then:

```bash
npm run tauri:dev
```

## Build

```bash
npm run build
npm run tauri:build
```

## Debugging / Inspector

- In dev mode (`npm run tauri:dev`):
  - Press `F12` or `Ctrl+Shift+I` to open DevTools.
- In installed app (release):
  - DevTools are enabled too, use `F12` or `Ctrl+Shift+I`.
- Backend log file:
  - `C:\Users\<your-user>\AppData\Local\com.nerua.lolaccountmanager\logs\LoL Account Manager.log`

## Notes

- Credentials are intentionally stored in plain text in local SQLite for this MVP.
- Opponent rank uses a local cache with a 6-hour TTL to reduce Riot API usage.
- Internal rate limiting is implemented to handle Riot API limits and `429` backoff.
