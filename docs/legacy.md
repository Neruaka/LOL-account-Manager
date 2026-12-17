# LoL Account Manager 0.1.0

The original Windows application uses [React and TypeScript](../src/), [Tauri v2 with Rust](../src-tauri/) and SQLite. This guide covers the original app for migration and maintenance. For the native Rust application, follow the [League Desk guide](../native/README.md).

**The legacy database stores login usernames, passwords and the Riot API key in plain text.** Anyone with access to the file can read them. Use dummy data during development and keep the database, backups and logs out of Git and support requests.

[League Desk 0.8.0](../native/README.md) · [Champion statistics](../native/images/eve-en.png) · [Sync queue](../native/images/batch-en.png)

The [progress dashboard](../native/images/progress-en.png) uses dated rank readings. An imported rank can seed the first reading. Sync after ranked games to track subsequent changes. Imported match dates contribute to the activity calendar.

## Move to League Desk

[Get League Desk 0.8.0](https://github.com/Neruaka/LOL-account-Manager/releases/tag/v0.8.0). The dashboard below is the new application. French is the default language. Choose **EN** at the bottom left for the English labels in this guide.

Already using League Desk 0.6 or later? Follow the [native upgrade steps](../native/README.md#upgrading). Skip the import below.

![Empty League Desk dashboard before migration](../native/images/empty.png)


1. Close LoL Account Manager to finish any writes to its database.
2. Open League Desk under the same Windows account. On an empty dashboard, choose **Import previous accounts** and review the confirmation. The option appears when the old database is detected.
3. Check your accounts and match histories in League Desk. Review the API key and live tracking options in **Settings**.
4. Quit and reopen League Desk to verify that the imported data was saved.
5. Check [Statistics](../native/images/stats-en.png) and [Champions](../native/images/champions-en.png). Imported matches contribute to both pages. Sync each account to fetch recent results.

After syncing an imported profile, choose **View → Load earlier games** to fill gaps in its local history. Legacy games without a patch use their UTC completion year for season filters.

| Windows file | Purpose |
| --- | --- |
| `%APPDATA%\com.nerua.lolaccountmanager\lol-account-manager.sqlite` | Original SQLite database |
| `%LOCALAPPDATA%\LeagueDesk\vault.sqlite` | New vault protected by Windows user encryption |

Import reads a snapshot. Later changes in either app stay separate. **The original database and existing backups remain unencrypted after import.** Keep them protected and review whether you still need them after verifying the migration.

## Identify the old installers

The [release directory](../release/) contains these Windows x64 installers for version 0.1.0 of the Tauri app.

- `LoL Account Manager_0.1.0_x64_en-US.msi`
- `LoL Account Manager_0.1.0_x64-setup.exe`

Installing either file starts the legacy setup. You can import an existing database without reinstalling the legacy app.

## Features and defaults

- **Accounts** shows Riot IDs, Solo Queue ranks and live status. Account creation checks for duplicate Riot IDs on EUW1.
- **Account details** lets you edit a profile, reveal or copy credentials, trigger **Sync now** and view up to 20 recent matches.
- **Settings** stores and validates a Riot API key. Live checks default to 90 seconds. The default platform is `EUW1` and regional routing is `EUROPE`.
- **Companion** is an always-on-top window for live games with up to five opponents. The backend caches opponent ranks for six hours and handles HTTP 429 responses.

## Run from the repository root

Use npm with Node.js 20.x from 20.19.0 onward or Node.js 22.12.0 and later. The Windows desktop build also needs Rust via rustup, Visual Studio Build Tools with the C++ workload and Windows SDK, and the WebView2 Runtime. The [npm scripts](../package.json) use Windows shell syntax.

```powershell
npm ci
npm run tauri:dev
```

The desktop command starts Vite on port 1420. The development server binds to all network interfaces. Use a trusted development network and keep real credentials out of test profiles.

| Command | Result |
| --- | --- |
| `npm run dev` | Starts the frontend alone. Database and Riot operations require Tauri. |
| `npm run typecheck` | Checks TypeScript without writing build output. |
| `npm run build` | Checks TypeScript and creates the frontend in `dist/`. |
| `npm run tauri:build` | Runs the frontend build and packages the desktop app. The default bundle directory is `src-tauri/target/release/bundle/`. |

## Diagnostics and command reference

The [Tauri configuration](../src-tauri/tauri.conf.json) enables developer tools in development and release builds. Try **F12** or **Ctrl+Shift+I** in the app window. The default backend log is `%LOCALAPPDATA%\com.nerua.lolaccountmanager\logs\LoL Account Manager.log`.

The [frontend bridge](../src/lib/api.ts) calls [Rust commands](../src-tauri/src/commands.rs) registered in [lib.rs](../src-tauri/src/lib.rs).

| Area | Commands |
| --- | --- |
| Settings | `settings_get`, `settings_upsert`, `settings_validate_riot_key` |
| Profiles | `accounts_list`, `accounts_get`, `accounts_create`, `accounts_update`, `accounts_delete` |
| Sync and history | `accounts_sync`, `history_list` |
| Live games | `live_snapshot`, `companion_show`, `companion_hide` |
| Diagnostics | `devtools_open` |
