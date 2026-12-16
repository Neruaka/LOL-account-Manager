# League Desk 0.5.0 for Windows

[Guide en français](README.fr.md)

League Desk is a local profile manager built with Rust, Iced and SQLite. You can pick a League profile before opening Riot Client, keep track of recent games and see live status in an always-on-top companion. You can use the picker without an API key or saved login details.

## Start here

1. Keep **league-desk.exe** and **Play League.exe** together after extracting the Windows package. Run **league-desk.exe** first. When building from source, the shortcut is named **play-league.exe**.
2. Select **Add account**. Enter the game name and tag from the Riot ID in separate fields and select the server. Login username and password are optional. If migrating from the original application, import first.
3. Choose **Play League** and select a profile. You can also use keys **1–9** or the tray menu. **Esc** dismisses the picker. If the launcher cannot be found, set the full local path to `RiotClientServices.exe` in **Settings**.
4. Sign in through Riot Client and check the active Riot ID before clicking **Play**. [Riot's client FAQ](https://support.riotgames.com/en-us/riot/client/riot-client-faq) explains the PC launch flow.
5. The manager stays in the tray when closed. Left-click the icon to open it. Right-click for **Choose account**, **Open manager** or **Quit**. It does not change Windows startup or existing shortcuts.

## Desktop shortcut and switching in 0.5

Move the portable folder to its final location. Choose **Settings → Create desktop shortcut** to create **League Desk - Play.lnk** pointing to the current manager with `--play`. Existing shortcuts are preserved. If the folder moves, remove the old link and create it again.

When League is running and you choose a different profile from the quick launch preference or request autofill, the picker holds your selection for 90 seconds. Sign out in Riot Client and close League. Click **Continue** after League closes. This action checks again before launching. **Cancel** clears the selection. League Desk never ends a game or signs you out. No tests were run for this preview.

## Quick launch and switching

On a trusted PC, choose **Stay Signed In** in Riot Client. In League Desk open **View** on that same profile and enable **Quick launch with Riot’s remembered session**. Only one profile can have this preference. Selecting it opens or focuses the client and dismisses the picker on a successful handoff. Riot can reuse its session or require another sign-in. League Desk cannot check which account Riot remembers. Turn off quick launch if you sign out or change accounts outside the app.

For a different profile, sign out in Riot Client if the wrong account is active. Use manual entry, the optional form filler below or [Riot Mobile and a QR code](https://support.riotgames.com/en-us/riot/account/logging-into-the-riot-client-with-a-qr-code). Complete any verification in Riot and update the quick-launch preference if appropriate.

**Selecting a profile does not switch Riot sessions.** The app passes only the product and patchline arguments to Riot Client. It never uses the last profile click as proof of sign-in. Changing the Riot ID, region or login username clears that profile's quick-launch setting. [Riot Sign On](https://developer.riotgames.com/docs/faqs) authorizes third-party access to account data and requires separate approval.

When the watcher is enabled, League Desk checks for a newly started League client every two seconds. A shared Riot background process alone does not trigger it. Opening the normal game shortcut can show the picker after sign-in. Use **Play League.exe** or `league-desk.exe --play` for pre-launch selection.

## Experimental Windows form filling

This feature is unofficial. [Riot's terms](https://www.riotgames.com/en/terms-of-service) prohibit unauthorized automation. Riot approval has not been established. Both options default to off for existing, new and imported profiles.

1. In **View → Edit**, enter your own login username and password. Enable **Fill the Riot Client sign-in form**. Leave **Also press Sign in once** off for manual confirmation, or enable it for one submission when a unique English or French sign-in button is recognized. Save the account.
2. Use either quick launch or autofill per account. Saving a profile with autofill clears its quick-launch preference. Turn off **Stay Signed In** in Riot Client if you often change accounts.
3. Sign out of any active Riot session first. Select the profile from the picker or dashboard. Bring Riot Client's login screen to the foreground within 25 seconds by default. Change **Settings → Sign-in timeout (s)** to a value from 10 to 60 and save. Use **Cancel** to stop waiting.
4. If the client requests MFA or a CAPTCHA, handle it yourself. A submission does not establish a successful login. Check the Riot ID before clicking Play.

League Desk checks the foreground process path, Windows signature and publisher. It requires two distinct visible fields in the same process, a protected password field and a matching username. The operation stops when the identity checks fail. Global keystrokes, the clipboard, cookie transfers and session files are excluded from this flow. Incompatible forms, client updates and localization can require manual sign-in.

The implementation uses Windows UI Automation. [League Pass Manager](https://github.com/MELVARDEV/League-Pass-Manager/blob/master/LeagueAccManager/AutoFill.cs) demonstrates the form-based approach. The alternative designs in [LoL-FASS](https://github.com/birdhimself/LoL-FASS/blob/main/fass.ahk) and [LoLSwitcher](https://github.com/levinium/LoLSwitcher) use simulated input or session replacement. The native implementation has its own restrictions and tests. The tests use doubles for the sign-in form. Compatibility with a live Riot Client remains unverified.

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

The companion shows up to five opponents and respects hidden player names. Opponent ranks are cached in memory for six hours. The match screen displays 20 games. Sync reuses cached details and retains up to 100. A transition from a detected live game to idle triggers a sync.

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
cargo build --locked --release
```

The tray test requires an interactive Explorer session. It briefly creates an isolated notification icon. The remaining tests use local fixtures. Neither live Riot authentication nor API service availability is verified by the suite. The two binaries appear in `target\release` by default. For a portable package, keep their names or rename only `play-league.exe` to `Play League.exe`.

The local preview is unsigned. Review [Riot's product policies](https://developer.riotgames.com/policies/general) before distribution. A user's own key is never included in the application.

League Desk is an independent project. Riot Games does not endorse it. League of Legends and Riot Games are trademarks of Riot Games, Inc.
