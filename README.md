# League Desk · LoL Account Manager

A Windows desktop manager for your own League of Legends profiles. This branch contains the native Rust application **0.8.5** alongside the original Tauri application. Both use local storage and have separate databases.

[Changes](docs/releases/v0.8.5.md) · [Roadmap in French](docs/feuille-de-route.md)

Use **Settings → Check form** to check whether Windows can access the Riot sign-in form without typing or submitting anything. The client must be in the foreground. See [troubleshooting](native/README.md#experimental-windows-form-filling).

[Guide en français](native/README.fr.md) · [Native application guide](native/README.md) · [Original app and migration](docs/legacy.md)

## League Desk 0.8.5 for Windows x64

[Download the portable ZIP](https://github.com/Neruaka/LOL-account-Manager/releases/download/v0.8.5/LeagueDesk-0.8.5-Windows-x64.zip) · [Release notes and SHA-256](https://github.com/Neruaka/LOL-account-Manager/releases/tag/v0.8.5) · [French guide](native/README.fr.md)

Extract the archive, keep both executables together and open **league-desk.exe**. Use **Play League.exe** to choose an account before starting Riot Client. The portable builds are unsigned. The screenshots use fictional profiles and results.

**Upgrading from a native build?** Quit League Desk from the tray and back up your [existing vault](native/README.md#upgrading). The new version reads it directly. Import is only for the original Tauri application.

![Accounts dashboard with recent games and ranked profiles](native/images/art-en.png)

[Picker](native/images/picker-en.png) · [Match history](native/images/details-en.png) · [Card colors](native/images/edit-en.png) · [Settings](native/images/settings081-en.png)

## Champion picker

In **Play League → By champion**, type a full name or pick a suggestion. Choose all time or the last 7, 30 or 90 days. The minimum defaults to 10 games. Smaller samples stay selectable below the ranking. Win rate comes first, then game count. Compare KDA and the last known date before choosing with Enter or a click. **By profile** returns to the usual search.

![Example with fictional profiles](native/images/v082-en.png)

## Selective sync

Filter accounts by failed syncs or profiles that have never synced. Check individual profiles or all visible results. The sync count includes selections hidden by a later filter. Each profile enters the queue once.

**Pause** lets the current sync finish. **Resume** respects Riot’s waiting period and key restrictions. Pause and selection apply to this session. Cards show how old the data is. Open a profile for the sync date.

![Example with fictional profiles](native/images/v083-en.png)

## Session report and interactive calendar

Under **Progress → Activity**, choose a calendar cell to inspect games that ended on that local date. **Today** returns to the current day. **Last 7 days** includes today and the previous six days. The report below the calendar counts each game once per profile across all accounts.

Streaks and net LP are per profile. The report sums known play time and lists undated results separately. Net LP compares the first and last readings in the period. An unranked reading or a change of UTC year breaks the comparison. No LP change is assigned to an individual game.

![Example with fictional profiles](native/images/v084-en.png)

## Streamer mode

Enable **Settings → Streamer mode** before sharing your screen. The setting takes effect immediately and is saved in the vault. Profiles become **Account 01**, **Account 02** and so on in vault order. Search by alias or region. The live scout numbers other players.

League Desk hides identities, profile icons, login fields, the API key, the client path and error details. Switching modes clears searches. Turn the mode off while off stream to add or edit an account or copy its credentials.

This only affects League Desk. Ranks, champions, regions, results and text you type into search remain visible. Riot windows and existing clipboard contents are unaffected.

![Example with fictional profiles](native/images/v085-en.png)

## Progress dashboard

Choose a profile in **Progress**. Set a Solo/Duo goal, switch between 7, 30 and 90 days and compare your profiles. The chart uses saved rank readings. The activity calendar and total play time cover recorded matches across accounts.

![LP history, activity calendar and profile comparison](native/images/progress-en.png)

[Keyboard picker](native/images/picker-search-en.png) · [Compact live scout](native/images/compact-en.png) · [How LP changes are measured](native/README.md#progress)

## Sync and sorting

Use **Sync all** to refresh every profile in sequence. Sort by rank, win rate, region or last launch. Open **Settings** to enable startup sync or check GitHub for a new release. See the [guide](native/README.md#sync-and-sorting).

In 0.8.1, **Retry failed** targets only failed refreshes. The session summary includes filtered accounts and distinguishes delayed game results from failures.

![Session summary with two failures on 18 fictional profiles](native/images/sync081-en.png)

## Statistics across accounts

**Statistics** sorts accounts by Solo/Duo division and LP. The average includes only ranked accounts. The win rate counts each recorded game once per account across all modes. In the example, 14 of 18 profiles are ranked, and 144 wins in 216 recorded games give a 66.7% win rate.

![Statistics for 18 fictional profiles with Emerald III as the average division](native/images/stats18-en.png)

## Find an account by champion

Select a champion from the [list](native/images/champions-en.png) or type a name. Searching for **Evelynn** here finds two profiles. Open **View** for their history or **Play** to select one. An exact name shows each profile’s results for that champion, lifetime mastery when available, and the best account by win rate. Combine season, time and queue filters. Open **View → Load earlier games** after a sync to expand your local history.

![Most played champions and performance filters](native/images/champions-en.png)

![Evelynn search with two matching accounts](native/images/eve-en.png)

[How statistics work and which matches count](native/README.md#statistics-and-champions) · [Exemple en français](native/images/stats18.png)

## Build from source

Install stable Rust for Windows x64 with the Visual Studio C++ Build Tools and Windows SDK or a compatible MinGW-w64 toolchain. From the repository root, run the following in PowerShell.

```powershell
Set-Location native
cargo test --locked --release
cargo build --locked --release
.\target\release\league-desk.exe
```

The app opens in French. Select **EN** at the bottom of the sidebar for the English labels below. Use **Add account** for a new profile. If migrating an existing installation, use **Import previous accounts** on the empty dashboard first. Start `play-league.exe` to choose a profile before opening Riot Client. Keep both binaries together. The installers in [release](release/) belong to the legacy app.

## Live scout

Open **En direct → Démo** or **Companion → Demo** to explore four offline examples without League, a profile or an API key. Live games appear first. The companion groups all participants reported by League Spectator v5. It supports multiple teams, unknown queues, bots and incomplete rosters. Availability depends on Riot. Teamfight Tactics is excluded.

The resizable companion has a compact layout, champion and spell icons, public Solo/Duo records, team comparisons and on-demand recent results for visible human players. Hidden identities stay hidden. The comparison includes only available public records.

![Live roster demo with champions, spells and solo ranks](native/images/scout-en.png)

## Dashboard and shortcuts

The dashboard uses two-column cards, customizable colors, a recent-results strip and animated page transitions. Switch languages with **FR** or **EN**. The choice persists for the dashboard, picker, live companion and tray. Riot profile icons and League rank emblems load in the background when available. Initials and text remain available offline. See [visuals and caching](native/README.md#dashboard-and-artwork) for sources and storage.

Create a personal desktop shortcut from **Settings**. When League is open and a profile switch or autofill is requested, the picker holds the selection for 90 seconds while you sign out and close League. Click **Continue** to resume. The form timeout is adjustable from 10 to 60 seconds.

## What League Desk automates

| Feature | Behavior |
| --- | --- |
| Account selection | Favorites, region-specific profiles, search, number shortcuts, tray menu and League start detection. |
| Quick launch | Dismisses the picker after handing off to Riot Client for one explicitly selected remembered profile. Riot can reuse its own session. Verify the Riot ID before clicking Play. |
| Account changes | After manual sign-out, optional [Windows autofill](native/README.md#experimental-windows-form-filling) can fill a recognized Riot login form. A second opt-in allows one sign-in request. Both options are off by default. MFA and CAPTCHA stay manual. |
| API key recovery | Checks at startup and hourly, pauses on denied access, optionally opens the developer portal and validates replacements before saving. Riot issues the new key on its website. **Paste & activate** restarts pending sync after validation. |
| Statistics | Account leaderboard, average division, recorded win rate, champion search, live companion and post-game refresh. |
| Storage | Windows user-scoped DPAPI encryption for the native SQLite vault. |

League Desk cannot verify or swap the active Riot session. [Riot Client controls PC sign-in and launch](https://support.riotgames.com/en-us/riot/client/riot-client-faq). In a local test both fields filled successfully. Click Play manually. [Riot's terms](https://www.riotgames.com/en/terms-of-service) restrict unauthorized automation. No approval from Riot is claimed. Development keys deactivate every 24 hours. [Riot documents personal keys](https://developer.riotgames.com/docs/portal) for private projects. Keep all keys private.

## Repository map

- [native/](native/) holds the Rust application, Cargo lockfile, Windows resource build and tests.
- [native/src/stats.rs](native/src/stats.rs) tracks results and champions. [native/src/scout.rs](native/src/scout.rs) groups live rosters.
- [native/src/session.rs](native/src/session.rs) defines profile handoff. [native/src/keys.rs](native/src/keys.rs) manages key validation and recovery.
- [native/src/autofill.rs](native/src/autofill.rs) handles the optional form action. [native/src/trusted_client.rs](native/src/trusted_client.rs) checks the target application.
- [src/](src/) and [src-tauri/](src-tauri/) contain the original React and Tauri implementation. Follow the [legacy guide](docs/legacy.md) for setup, commands and troubleshooting.

**The legacy app stores credentials and API keys in plain text.** Import leaves the original database untouched. Verify migration before deciding how to secure old files and backups. Never commit databases, logs, login credentials or API keys.

This project is independent and is not endorsed by Riot Games. Review [Riot’s developer policies](https://developer.riotgames.com/policies/general) before distribution.
