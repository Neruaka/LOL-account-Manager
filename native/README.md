# League Desk 0.8.5 for Windows

[Guide en français](README.fr.md)

League Desk is a local profile manager built with Rust, Iced and SQLite. You can pick a League profile before opening Riot Client, keep track of recent games and see live status in an always-on-top companion. You can use the picker without an API key or saved login details.

## Screenshots

[Download for Windows x64](https://github.com/Neruaka/LOL-account-Manager/releases/download/v0.8.5/LeagueDesk-0.8.5-Windows-x64.zip) · [Release notes](https://github.com/Neruaka/LOL-account-Manager/releases/tag/v0.8.5) · [Picker](images/picker-en.png) · [Customization](images/edit-en.png) · [Settings](images/settings081-en.png)

![Dashboard with fictional profiles and match results](images/art-en.png)

## Upgrading

1. Choose **Quit** in the notification area. Back up `%LOCALAPPDATA%\LeagueDesk\vault.sqlite` to a private folder while the app is closed.
2. Extract both executables into a new folder. Launch **league-desk.exe** under the same Windows account. League Desk reads the existing League Desk vault automatically. Only use import for the original Tauri app.
3. Check your profiles and open **Statistics**. Local histories seed the totals. Saving with an older version can discard cumulative statistics.

## Start here

1. Keep **league-desk.exe** and **Play League.exe** together after extracting the Windows package. Run **league-desk.exe** first. Select **EN** in the sidebar for English. French is the default. When building from source, the shortcut is named **play-league.exe**.
2. Select **Add account**. Enter the game name and tag from the Riot ID in separate fields and select the server. Login username and password are optional. If migrating from the original application, import first.
3. Choose **Play League** and select a profile. You can also use keys **1–9** or the tray menu. **Esc** dismisses the picker. If the launcher cannot be found, set the full local path to `RiotClientServices.exe` in **Settings**.
4. Sign in through Riot Client and check the active Riot ID before clicking **Play**. [Riot's client FAQ](https://support.riotgames.com/en-us/riot/client/riot-client-faq) explains the PC launch flow.
5. The manager stays in the tray when closed. Left-click the icon to open it. Right-click for **Choose account**, **Open manager** or **Quit**. It does not change Windows startup or existing shortcuts.

## Champion picker

In **Play League → By champion**, type a full name or pick a suggestion. Choose all time or the last 7, 30 or 90 days. The minimum defaults to 10 games. Smaller samples stay selectable below the ranking. Win rate comes first, then game count. Compare KDA and the last known date before choosing with Enter or a click. **By profile** returns to the usual search.

![Example with fictional profiles](images/v082-en.png)

## Selective sync

Filter accounts by failed syncs or profiles that have never synced. Check individual profiles or all visible results. The sync count includes selections hidden by a later filter. Each profile enters the queue once.

**Pause** lets the current sync finish. **Resume** respects Riot’s waiting period and key restrictions. Pause and selection apply to this session. Cards show how old the data is. Open a profile for the sync date.

![Example with fictional profiles](images/v083-en.png)

## Session report and interactive calendar

Under **Progress → Activity**, choose a calendar cell to inspect games that ended on that local date. **Today** returns to the current day. **Last 7 days** includes today and the previous six days. The report below the calendar counts each game once per profile across all accounts.

Streaks and net LP are per profile. The report sums known play time and lists undated results separately. Net LP compares the first and last readings in the period. An unranked reading or a change of UTC year breaks the comparison. No LP change is assigned to an individual game.

![Example with fictional profiles](images/v084-en.png)

## Streamer mode

Enable **Settings → Streamer mode** before sharing your screen. The setting takes effect immediately and is saved in the vault. Profiles become **Account 01**, **Account 02** and so on in vault order. Search by alias or region. The live scout numbers other players.

League Desk hides identities, profile icons, login fields, the API key, the client path and error details. Switching modes clears searches. Turn the mode off while off stream to add or edit an account or copy its credentials.

This only affects League Desk. Ranks, champions, regions, results and text you type into search remain visible. Riot windows and existing clipboard contents are unaffected.

![Example with fictional profiles](images/v085-en.png)

## Progress

![Example LP history, goal and activity](images/progress-en.png)

1. Open **Progress**. Select a profile from the list or a comparison row. Choose a Solo/Duo goal. The vault remembers it for that profile. **Goal reached** marks a division at or above the target.
2. Select **7, 30 or 90 days** for the chart, LP changes and comparison. Successful syncs record rank readings. Upgrading provides at most the last timestamped rank. Two comparable readings within the selected period are required for a chart.
3. Compare current rank, observed gains and losses, win rate and play time. Total play time covers all recorded durations. The current streak uses the selected profile’s latest dated results across queues.
4. The activity calendar groups all profiles over 13 weeks, Monday through Sunday in local time. Hover a day for its date and game count. The light border marks today.

Gains and losses sum positive and negative changes between consecutive readings. Gold I 89 LP to Platinum IV 16 LP counts as +27 LP. Each division through Master spans 100 LP. Master, Grandmaster and Challenger share one LP counter. An unranked reading or UTC year change starts a new series. Multiple games between syncs yield only their net change. The app cannot reconstruct per-game LP.

## Keyboard picker

![Searching for one profile](images/picker-search-en.png)

Open **Play League.exe** for pinned favorites, last known champion, result, date and LP change between the latest comparable readings. The search updates while typing. The existing sign-in choices still apply.

| Key | Action |
| --- | --- |
| Tab or / | Search by profile, Riot ID or region |
| ↑ / ↓, Home / End | Move through results |
| Enter | Choose the highlighted profile |
| F2 | Toggle favorite |
| 1 to 9 | Select a result outside text entry |
| Esc | Close the picker |

## Sync and sorting

Choose **Accounts → Sync all** to queue every profile, including hidden search results. The app processes one profile at a time, skips duplicate requests, and shows remaining jobs and cooldowns. Each card displays the last successful sync. Quitting the app stops pending work.

The session summary includes all requested profiles, even when filtered out. **Retry failed** queues failed refreshes only. Live tracking, older pages and the last successful refresh have separate indicators. Closing the process clears this summary.

![Two failures across 18 fictional accounts](images/sync081-en.png)

After a tracked game ends, an intervening polling error no longer prevents a refresh. If the expected match is missing, three more checks can follow after 30, 60 and 120 seconds from each reply, subject to Riot cooldowns. Without a usable game ID there is one check. **Result unavailable** means the result could not be confirmed. Use **View → Sync now** to check again or **Retry failed** after a network failure.

- **Favorites** restores the usual order. **Rank** uses Solo/Duo division and LP. **Win rate** uses all recorded results. **Region** groups servers. **Recent** uses launches recorded on this PC. Picker shortcuts keep their own order.
- In **Settings**, enable **Sync all accounts when League Desk starts** and save. This requires a Riot API key and is off by default.
- **Check GitHub** compares your version with the latest stable release on demand. Follow the link to download it manually. No Riot profile or API key is sent to GitHub.

**Settings** shows the last successful check of the saved key during this session. Previewing a different key leaves it unchanged. **Local diagnostics** contains the version, counters and Riot cooldown. It excludes identifiers and raw errors and sends nothing automatically.

![Check form and local diagnostics](images/settings081-en.png)

## Statistics and champions

Choose **Accounts → View → Sync now** to refresh a profile with your Riot key. Open **Statistics → By champion** to search. Saved results are also available offline.

![Statistics on sample accounts](images/stats-en.png)

**Statistics** lists every profile in descending order of official Solo/Duo division and LP. Profiles without rank data appear last. Average rank weights ranked accounts equally, rounds to the nearest official division and rounds half steps up. Each division from Iron IV through Diamond I counts as one step, followed by Master, Grandmaster and Challenger. LP only breaks ties in the table. No hidden rating is estimated.

Overall win rate divides all recorded wins by all recorded League games across profiles and modes. For example, 1 of 1 and 4 of 9 produce 5 of 10, or 50%. Match IDs are deduplicated per account. A dash means no results.

[Example with 18 fictional accounts](images/stats18-en.png) · The 14 ranked profiles average Emerald III. The overall win rate is 66.7% from 144 wins in 216 recorded games.

The top 10 ranks champions by recorded games. Combine a season, a game queue and a time window (7, 30, 90, 365 days or all time). Seasons use the annual game version or the UTC year of completion for older games without a patch. Filters apply to **Champions**.

The best account has the highest champion win rate, with games played breaking ties. Check the sample size. KDA uses total kills plus assists divided by total deaths. Mastery level and points show the latest available lifetime snapshot across seasons.

Once synced, choose **View → Load earlier games** for up to 20 additional games per click. Older matches contribute to statistics without replacing the recent list. The vault retains your results, champions, queues, seasons, dates, durations and scores. Older wins with missing details remain in global totals and contribute to champion statistics once retrieved. Data Dragon portraits are cached with initials as a fallback.

![List of previously played champions](images/champions-en.png)

Search for **Evelynn** to find the two matching profiles in this example. Choose **View** for match history or **Play** to select a profile. Exact names show champion-specific statistics on each card. Partial names offer suggestions and general account cards.

![Champion search using the same profile cards](images/eve-en.png)

**Champions** accepts a partial name or a click on a known champion. Exact names take priority. Search ignores case, spaces and punctuation. The app combines match and live aliases for Wukong, Nunu & Willump and Renata Glasc.

Imported games and local history seed the record. Each sync looks up the latest 20 match IDs. Live tracking also records the tracked player's champion when identified. A win or loss counts after the finished match is synced. Champion names and match results persist in the encrypted vault beyond the 100 detailed games. Unobserved games are absent. Changing profile identity or server resets that record.

## Dashboard and artwork

- Switch between **FR** and **EN** at the bottom of the sidebar. The choice is saved immediately and applies to the picker, companion, tray and system messages generated by League Desk. Windows can still supply error details in its own language.
- Open **View → Edit** to change the label or select **Auto** or one of six card colors. Save the account. The star pins favorites first. The most recently launched profile sorts first within each group. Page transitions last 240 ms.
- The strip covers up to 20 recent games, newest first. Mint indicates a win, pink a loss and gray an empty slot. Open **View → Sync now** to refresh the profile, including the summoner icon ID. A profile synced before version 0.5 may need a fresh sync.
- After launch or sync, a background worker can fetch [Riot Data Dragon profile icons and League emblems](https://developer.riotgames.com/docs/lol#data-dragon) over HTTPS. The public image requests use a patch, numeric icon ID or the common [rank archive](https://static.developer.riotgames.com/docs/lol/ranked-emblems-latest.zip). No API key, password or Riot ID is sent with them. Only bounded PNG files are read from the archive, in memory.
- Public images are cached separately from the vault under `%LOCALAPPDATA%\LeagueDesk\art`. Images older than 30 days are refreshed on the next load when possible. Deleting a profile does not remove shared images. Quit the app before clearing this folder. If a download fails, the app can use previously cached images, initials or a generic badge. Restart to retry.

The rank archive download limit is 96 MiB. Only rank images are selected. All ten thumbnails are cached on the first successful load. Individual file limits are unchanged. Visual checks use synthetic profiles and the native renderer. Live client sign-in remains unverified.

![Example match history](images/details-en.png)

## Desktop shortcut and switching

Move the portable folder to its final location. Choose **Settings → Create desktop shortcut** to create **League Desk - Play.lnk** pointing to the current manager with `--play`. Existing shortcuts are preserved. If the folder moves, remove the old link and create it again.

When League is running and you choose a different profile from the quick launch preference or request autofill, the picker holds your selection for 90 seconds. Sign out in Riot Client and close League. Click **Continue** after League closes. This action checks again before launching. **Cancel** clears the selection. League Desk never ends a game or signs you out.

## Quick launch and switching

On a trusted PC, choose **Stay Signed In** in Riot Client. In League Desk open **View** on that same profile and enable **Quick launch with Riot’s remembered session**. Only one profile can have this preference. Selecting it opens or focuses the client and dismisses the picker on a successful handoff. Riot can reuse its session or require another sign-in. League Desk cannot check which account Riot remembers. Turn off quick launch if you sign out or change accounts outside the app.

For a different profile, sign out in Riot Client if the wrong account is active. Use manual entry, the optional form filler below or [Riot Mobile and a QR code](https://support.riotgames.com/en-us/riot/account/logging-into-the-riot-client-with-a-qr-code). Complete any verification in Riot and update the quick-launch preference if appropriate.

**Selecting a profile does not switch Riot sessions.** The app passes only the product and patchline arguments to Riot Client. It never uses the last profile click as proof of sign-in. Changing the Riot ID, region or login username clears that profile's quick-launch setting. [Riot Sign On](https://developer.riotgames.com/docs/faqs) authorizes third-party access to account data and requires separate approval.

When the watcher is enabled, League Desk checks for a newly started League client every two seconds. A shared Riot background process alone does not trigger it. Opening the normal game shortcut can show the picker after sign-in. Use **Play League.exe** or `league-desk.exe --play` for pre-launch selection.

## Experimental Windows form filling

**If both fields stay empty**, open the Riot Client sign-in screen, choose **Settings → Check form**, then bring the sign-in window to the foreground. Return to Settings to see the result below the button. The check uses no credentials, enters no text and never requests sign-in.

- If no client is detected, clear the path for automatic discovery or select the correct installation’s `RiotClientServices.exe`. Both Electron and RiotClientUx windows are supported subject to Windows verification.
- If Windows cannot expose two compatible fields, sign in manually. If it reports writable fields, check that form filling is enabled for this profile. The check cannot confirm a successful sign-in.

This feature is unofficial. [Riot's terms](https://www.riotgames.com/en/terms-of-service) prohibit unauthorized automation. Riot approval has not been established. Both options default to off for existing, new and imported profiles.

1. In **View → Edit**, enter your own login username and password. Enable **Fill the Riot Client sign-in form**. Leave **Also press Sign in once** off for manual confirmation, or enable it for one submission when a unique English or French sign-in button is recognized. Save the account.
2. Use either quick launch or autofill per account. Saving a profile with autofill clears its quick-launch preference. Turn off **Stay Signed In** in Riot Client if you often change accounts.
3. Sign out of any active Riot session first. Select the profile from the picker or dashboard. Bring Riot Client's login screen to the foreground within 25 seconds by default. Change **Settings → Sign-in timeout (s)** to a value from 10 to 60 and save. Use **Cancel** to stop waiting.
4. If the client requests MFA or a CAPTCHA, handle it yourself. A submission does not establish a successful login. Check the Riot ID before clicking Play.

League Desk checks the foreground process path, Windows signature and publisher. It requires two distinct visible fields in the same process, a protected password field and a matching username. The operation stops when the identity checks fail. Global keystrokes, the clipboard, cookie transfers and session files are excluded from this flow. Incompatible forms, client updates and localization can require manual sign-in.

The implementation uses Windows UI Automation. [League Pass Manager](https://github.com/MELVARDEV/League-Pass-Manager/blob/master/LeagueAccManager/AutoFill.cs) demonstrates the form-based approach. The alternative designs in [LoL-FASS](https://github.com/birdhimself/LoL-FASS/blob/main/fass.ahk) and [LoLSwitcher](https://github.com/levinium/LoLSwitcher) use simulated input or session replacement. The native implementation has its own restrictions and tests. The tests use doubles for the sign-in form. A user test with the Electron client confirmed that both fields filled. Click Play manually. Sign-in remains subject to Riot verification.

## Riot key and recovery

The [Riot Developer Portal](https://developer.riotgames.com/docs/portal) explains key types. Development keys deactivate every 24 hours. For a private League project, consider registering the product and applying for a personal key. Keep your key private.

1. In **Settings**, choose **Open developer portal**. Sign in and generate or reset your key on Riot's site. League Desk cannot issue or regenerate a key on the site.
2. Copy the key and click **Paste & activate**. This explicitly reads the current clipboard once and accepts a Riot key in the standard prefix and UUID format. The app does not monitor the clipboard or clear keys copied from your browser. You can also manually paste into the masked field and choose **Save settings**.
3. League Desk validates the candidate using Riot's platform status endpoint. A valid replacement is encrypted and saved. **Validate key** alone previews a candidate. If the replacement fails, your previous key stays in the vault. To remove the saved key, clear the field and save.
4. Open **View → Sync now** to fetch Solo Queue rank and recent matches. Enable live tracking in **Edit** and companion auto-open in **Settings** as desired.

| Event | Behavior |
| --- | --- |
| App startup or an hour after a successful check | Checks the saved key while running, including in the tray. |
| HTTP 401 or 403 during a key check, sync or live request | Pauses new sync and live requests. Permissions can also cause refusal. The optional **Open the portal once** setting opens your browser once per denial episode, including while minimized. It is off by default. |
| Network error or rate limit | Keeps the last successful data. A failed background key check is scheduled again after five minutes. HTTP 429 imposes a shared cooldown using Retry-After. |
| Successful saved-key validation or replacement | Resumes polling and retries synchronizations queued during the current run. Closing the process discards the queue. |

The match screen displays 20 games. Sync reuses cached details and retains up to 100. A transition from a detected live game to idle triggers a sync.

## Live scout

Open **Companion → Demo** for offline 5v5, ARAM, Arena and Swarm examples. No account, key or game installation is needed. Demo games are never saved.

Resize the window or choose **Compact** for a short view of champions, spells and ranks. Full view includes public Solo/Duo records. Team comparisons use available wins and losses and show coverage. They do not predict the winner.

Choose **Load** to fetch up to three recent matchmaking results for one visible human player at a time. Hover a result for a summary. Bots and hidden players are excluded. Results are held in memory with a five-minute cache. Access and rate limits may leave gaps. Public champion and spell icons come from Data Dragon.

![Compact roster demo](images/compact-en.png)

![Sample two-team roster](images/scout-en.png)

For live data, add a valid key, enable tracking under **View → Edit**, save and sync. Enable automatic opening in **Settings** or open the companion manually. Refresh checks all tracked profiles. Active games sort first.

The roster accepts all League modes returned by Spectator v5 except TFT. It groups every participant by reported team or subteam and shows the champion, recognized spells, visible name and Solo Queue rank when available. Rank lookups skip bots and hidden players. Rank lookups are cached in memory for six hours. Rate limits can delay lookups. Unknown queues keep their code. Without team identifiers the list stays ungrouped. Riot may omit custom games, temporary queues, PvE games or individual fields. No game files are inspected.

[Arena example](images/arena-en.png) · [Queue reference](https://static.developer.riotgames.com/docs/lol/queues.json)

## Migration and privacy

- Close the original Tauri app. In an empty League Desk account list, choose **Import previous accounts** if the old database is detected at `%APPDATA%\com.nerua.lolaccountmanager\lol-account-manager.sqlite`. Review the confirmation before importing. A saved key can start API requests.
- Import copies accounts, credentials, history and applicable preferences. An existing native key takes priority. **The original file remains unencrypted.** Verify the imported records, quit and reopen before deciding how to secure the old database and backups.
- Previous native vaults open in place. New quick launch and automatic portal preferences default to off.
- The encrypted vault is at `%LOCALAPPDATA%\LeagueDesk\vault.sqlite`. Windows user-scoped DPAPI protects the saved payload. An unlocked session can access it. Moving the file to a different user or PC may make it unreadable.
- Manual username and password copies request exclusion from Windows history and cloud sync. Cleanup after 30 seconds or on normal exit is best effort. Other software can still read the current clipboard.
- Sync sends game identifiers and the API key to Riot's HTTPS endpoints. Champion names come from Data Dragon without your key. Login credentials stay local until you choose to use them. Never put vaults, credentials or keys in Git, logs or issue reports.

## Build and test

Use current stable Rust on x64 Windows with Visual Studio C++ Build Tools and Windows SDK or a compatible MinGW-w64 compiler and resource tools. Run the commands inside this directory so Cargo reads [the Windows linker configuration](.cargo/config.toml).

```powershell
cargo fmt --check
cargo test --locked --release
cargo test --locked --release tray::tests -- --ignored
# Optional with the Riot Electron client installed. Verifies the file without launching it.
cargo test --locked --release installed_electron_client_is_recognized -- --ignored
cargo build --locked --release
```

The tray test requires an interactive Explorer session. It briefly creates an isolated notification icon. The remaining tests use local fixtures. Neither live Riot authentication nor API service availability is verified by the suite. The two binaries appear in `target\release` by default. For a portable package, keep their names or rename only `play-league.exe` to `Play League.exe`.

The portable build is unsigned. Review [Riot's product policies](https://developer.riotgames.com/policies/general) before distribution. A user's own key is never included in the application.

League Desk is an independent project. Riot Games does not endorse it. League of Legends and Riot Games are trademarks of Riot Games, Inc.
