# League Desk · LoL Account Manager

A Windows desktop manager for your own League of Legends profiles. This repository contains the native Rust preview **0.7.0-alpha.1** alongside the original Tauri application. Both use local storage and have separate databases.

[Guide en français](native/README.fr.md) · [Native application guide](native/README.md) · [Original app and migration](docs/legacy.md)

## Windows x64

[Download a GitHub Release](https://github.com/Neruaka/LOL-account-Manager/releases) and extract the ZIP before launching **league-desk.exe**. The portable builds are unsigned. The screenshots use fictional profiles and match results.

![League Desk dashboard with four profiles and official rank artwork](native/images/art.png)

[Picker](native/images/picker-art.png) · [Match history](native/images/details-art.png) · [Card colors](native/images/edit.png) · [Settings](native/images/settings.png)

## Build from source

Install stable Rust for Windows x64 with the Visual Studio C++ Build Tools and Windows SDK or a compatible MinGW-w64 toolchain. From the repository root, run the following in PowerShell.

```powershell
Set-Location native
cargo test --locked --release
cargo build --locked --release
.\target\release\league-desk.exe
```

The app opens in French. Select **EN** at the bottom of the sidebar for the English labels below. Use **Add account** for a new profile. If migrating an existing installation, use **Import previous accounts** on the empty dashboard first. Start `play-league.exe` to choose a profile before opening Riot Client. Keep both binaries together. The installers in [release](release/) belong to the legacy app.

## On the 0.7 development branch

The public release line is still 0.6.x. This preview adds an account leaderboard, the average of official Solo/Duo divisions and an overall win rate weighted by recorded games. **Champions** filters the same account cards by champions observed on your profiles.

![Statistics across fictional accounts](native/images/stats.png)

[Champion search example](native/images/evelynn.png) · [Calculation and data coverage](native/README.md#statistics-and-champions)

## Live scout in 0.6.2

Open **En direct → Démo** or **Companion → Demo** to explore four offline examples without League, a profile or an API key. Live games appear first. The companion groups all participants reported by League Spectator v5. It supports multiple teams, unknown queues, bots and incomplete rosters. Availability depends on Riot. Teamfight Tactics is excluded.

![Live roster demo with champions, spells and solo ranks](native/images/scout-en.png)

## Version 0.6

The dashboard uses two-column cards, customizable colors, a recent-results strip and animated page transitions. Switch languages with **FR** or **EN**. The choice persists for the dashboard, picker, live companion and tray. Riot profile icons and League rank emblems load in the background when available. Initials and text remain available offline. See [visuals and caching](native/README.md#dashboard-and-artwork) for sources and storage.

Version 0.6.1 fixes the official rank archive download and caches all ten emblems. All 43 local tests passed. The native renderer was checked at 100% and 125% with fictional profiles, including cached and online artwork. Live authentication remains unverified.

## Version 0.5

Create a personal desktop shortcut from **Settings**. When League is open and a profile switch or autofill is requested, the picker holds the selection for 90 seconds while you sign out and close League. Click **Continue** to resume. The form timeout is adjustable from 10 to 60 seconds.

## What League Desk automates

| Feature | Behavior |
| --- | --- |
| Account selection | Favorites, region-specific profiles, search, number shortcuts, tray menu and League start detection. |
| Quick launch | Dismisses the picker after handing off to Riot Client for one explicitly selected remembered profile. Riot can reuse its own session. Verify the Riot ID before clicking Play. |
| Account changes | After manual sign-out, optional [Windows autofill](native/README.md#experimental-windows-form-filling) can fill a recognized Riot login form. A second opt-in allows one sign-in request. Both options are off by default. MFA and CAPTCHA stay manual. |
| API key recovery | Checks at startup and hourly, pauses on denied access, optionally opens the developer portal and validates replacements before saving. Riot issues the new key on its website. **Paste & activate** restarts pending sync after validation. |
| Statistics | Solo Queue rank, recent match history, live companion and post-game refresh. |
| Storage | Windows user-scoped DPAPI encryption for the native SQLite vault. |

League Desk cannot verify or swap the active Riot session. [Riot Client controls PC sign-in and launch](https://support.riotgames.com/en-us/riot/client/riot-client-faq). The form filler is experimental and has not been verified against a live client. [Riot's terms](https://www.riotgames.com/en/terms-of-service) restrict unauthorized automation. No approval from Riot is claimed. Development keys deactivate every 24 hours. [Riot documents personal keys](https://developer.riotgames.com/docs/portal) for private projects. Keep all keys private.

## Repository map

- [native/](native/) holds the Rust application, Cargo lockfile, Windows resource build and tests.
- [native/src/session.rs](native/src/session.rs) defines profile handoff. [native/src/keys.rs](native/src/keys.rs) manages key validation and recovery.
- [native/src/autofill.rs](native/src/autofill.rs) handles the optional form action. [native/src/trusted_client.rs](native/src/trusted_client.rs) checks the target application.
- [src/](src/) and [src-tauri/](src-tauri/) contain the original React and Tauri implementation. Follow the [legacy guide](docs/legacy.md) for setup, commands and troubleshooting.

**The legacy app stores credentials and API keys in plain text.** Import leaves the original database untouched. Verify migration before deciding how to secure old files and backups. Never commit databases, logs, login credentials or API keys.

This project is independent and is not endorsed by Riot Games. Review [Riot’s developer policies](https://developer.riotgames.com/policies/general) before distribution.
