//! Profile jobs are deduplicated and dispatched on the UI thread, one worker
//! at a time. Only public profile data goes to the Riot worker.
use super::{riot, stats, Account, Desk, ResultMsg};
use std::{cmp::Reverse, io::Read, time::Duration};

#[path = "postgame.rs"]
mod postgame;
pub use postgame::{Report, Status};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Default,
    Rank,
    WinRate,
    Region,
    Recent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Scope {
    #[default]
    All,
    Failed,
    Never,
}

impl Desk {
    pub fn picker_accounts(&self) -> Vec<&Account> {
        let mut accounts: Vec<_> = self.data.accounts.iter().collect();
        accounts.sort_by_key(|a| (!a.favorite, a.id != self.data.last_id));
        accounts
    }

    pub fn sorted(&self) -> Vec<&Account> {
        let mut accounts: Vec<_> = self.data.accounts.iter().collect();
        match self.sort {
            Sort::Default => return self.picker_accounts(),
            Sort::Rank => return stats::leaderboard(&self.data.accounts),
            Sort::Region => accounts.sort_by(|a, b| a.region.cmp(&b.region)),
            Sort::Recent => accounts.sort_by_cached_key(|a| {
                Reverse((
                    chrono::DateTime::parse_from_rfc3339(&a.last_played).ok(),
                    a.id == self.data.last_id,
                ))
            }),
            Sort::WinRate => accounts.sort_by_cached_key(|a| {
                let (wins, games) = a.record.totals();
                Reverse((games > 0).then(|| (wins as u128 * 1_000_000_000 / games as u128, games)))
            }),
        }
        accounts
    }

    // Both profile searches must exclude hidden identifiers, even for partial matches.
    pub(super) fn profile_search_fields(&self, a: &Account) -> String {
        if self.data.streamer {
            self.profile_id(a)
        } else {
            format!("{} {}#{}   ·   {}", a.label, a.name, a.tag, a.region)
        }
    }

    pub fn visible_accounts(&self) -> Vec<&Account> {
        let query = self.search.trim().to_lowercase();
        self.sorted()
            .into_iter()
            .filter(|a| match self.scope {
                Scope::All => true,
                Scope::Failed => self.sync_status(&a.id) == Status::Failed,
                Scope::Never => a.last_sync.is_empty(),
            })
            .filter(|a| {
                query.is_empty()
                    || self
                        .profile_search_fields(a)
                        .to_lowercase()
                        .contains(&query)
            })
            .collect()
    }

    pub fn select_visible(&mut self, checked: bool) {
        let ids: Vec<_> = self
            .visible_accounts()
            .iter()
            .map(|a| a.id.clone())
            .collect();
        for id in ids {
            if checked {
                self.checked.insert(id);
            } else {
                self.checked.remove(&id);
            }
        }
    }

    pub fn sync_selected(&mut self) {
        if self.checked.is_empty() {
            return;
        }
        if self.data.api_key.is_empty() {
            self.notify("Add a Riot API key in Settings to sync.", true);
            return;
        }
        // Keep the display order, including checked profiles hidden by a filter.
        let checked = std::mem::take(&mut self.checked);
        let ids: Vec<_> = self
            .sorted()
            .into_iter()
            .filter(|a| checked.contains(&a.id))
            .map(|a| a.id.clone())
            .collect();
        for id in ids {
            self.enqueue_sync(id);
        }
    }

    pub fn enqueue_all(&mut self) {
        let ids: Vec<_> = self.data.accounts.iter().map(|a| a.id.clone()).collect();
        for id in ids {
            self.enqueue_sync(id);
        }
    }

    pub fn enqueue_sync(&mut self, id: String) {
        if self.older.contains(&id) {
            // This is a new refresh request, even if the page itself is paused.
            self.refresh_after_page.insert(id);
        } else {
            self.resume_job(id);
        }
    }

    // Keep an older page's job type when restoring the queue after key validation.
    pub fn resume_job(&mut self, id: String) {
        if self.data.api_key.is_empty() {
            self.notify("Add a Riot API key in Settings to sync.", true);
        } else if self.key_denied {
            self.resume_sync.insert(id);
            self.notify(
                "Sync queued. Validate or replace the key in Settings.",
                true,
            );
        } else if self.account(&id).is_some() && self.syncing.insert(id.clone()) {
            self.pending_sync.push_back(id);
        }
    }

    pub fn enqueue_older(&mut self, id: String) {
        if self.syncing.contains(&id) || self.older.contains(&id) || self.resume_sync.contains(&id)
        {
            return;
        }
        let Some(a) = self.account(&id) else { return };
        if a.puuid.is_empty() || a.last_sync.is_empty() || a.record.exhausted() {
            return;
        }
        if !self.data.api_key.is_empty() {
            // Retain the job type while key validation pauses and requeues IDs.
            self.older.insert(id.clone());
        }
        self.resume_job(id);
    }

    pub(super) fn next_sync(&mut self) -> Option<Account> {
        if self.active_sync.is_some()
            || self.sync_paused
            || self.data.api_key.is_empty()
            || self.key_denied
            || self.validating
        {
            return None;
        }
        while let Some(id) = self.pending_sync.pop_front() {
            if let Some(a) = self.account(&id) {
                let older = self.older.contains(&id);
                if older && (a.puuid.is_empty() || a.last_sync.is_empty() || a.record.exhausted()) {
                    self.older.remove(&id);
                    self.syncing.remove(&id);
                    if self.refresh_after_page.remove(&id) {
                        self.enqueue_sync(id);
                    }
                    continue;
                }
                let profile = Account {
                    id: id.clone(),
                    region: a.region.clone(),
                    name: a.name.clone(),
                    tag: a.tag.clone(),
                    puuid: a.puuid.clone(),
                    icon_id: a.icon_id,
                    matches: a.matches.clone(),
                    last_sync: a.last_sync.clone(),
                    record: if older {
                        a.record.clone()
                    } else {
                        Default::default()
                    },
                    ..Default::default()
                };
                if !older {
                    self.report.begin_refresh(&id);
                }
                self.active_sync = Some(id);
                return Some(profile);
            }
            self.syncing.remove(&id);
            self.older.remove(&id);
            self.refresh_after_page.remove(&id);
            self.forget_report(&id);
        }
        None
    }

    pub fn dispatch_sync(&mut self) {
        if let Some(profile) = self.next_sync() {
            let tx = self.tx.clone();
            let key = self.data.api_key.clone();
            let generation = self.keys.generation;
            let older = self.older.contains(&profile.id);
            std::thread::spawn(move || {
                let r = if older {
                    riot::older(&key, &profile)
                } else {
                    riot::sync(&key, &profile)
                }
                .map(Box::new);
                let _ = tx.send(ResultMsg::Synced(generation, profile.id, r));
            });
        }
    }

    pub fn check_updates(&mut self) {
        if self.checking_updates {
            return;
        }
        self.checking_updates = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(ResultMsg::Release(latest_release()));
        });
    }

    pub fn finish_update_check(&mut self, result: Result<Option<String>, ()>) {
        self.checking_updates = false;
        let Ok(tag) = result else {
            self.notify(
                self.l(
                    "Impossible de vérifier les versions sur GitHub.",
                    "Could not check releases on GitHub.",
                ),
                true,
            );
            return;
        };
        self.available_update = tag;
        let message = if self.available_update.is_some() {
            self.l(
                "Une nouvelle version est disponible sur GitHub.",
                "A new release is available on GitHub.",
            )
        } else {
            self.l("League Desk est à jour.", "League Desk is up to date.")
        };
        self.notify(message, false);
    }

    pub fn open_release(&mut self) {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        // SAFETY: only open a fixed, null-terminated URL. No URL or command
        // from the GitHub response is ever executed.
        let result = unsafe {
            ShellExecuteW(
                null_mut(),
                null(),
                windows_sys::w!("https://github.com/Neruaka/LOL-account-Manager/releases/latest"),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize <= 32 {
            self.notify(
                self.l("Impossible d’ouvrir GitHub.", "Could not open GitHub."),
                true,
            );
        }
    }
}

fn version(tag: &str) -> Result<[u32; 3], ()> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut numbers = [0; 3];
    for number in &mut numbers {
        let s = parts.next().ok_or(())?;
        if s.len() > 9 || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(());
        }
        *number = s.parse().map_err(|_| ())?;
    }
    parts.next().is_none().then_some(numbers).ok_or(())
}

fn latest_release() -> Result<Option<String>, ()> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }
    let response = reqwest::blocking::Client::builder()
        .user_agent(concat!("League-Desk/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| ())?
        .get("https://api.github.com/repos/Neruaka/LOL-account-Manager/releases/latest")
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|_| ())?;
    let release: Release = serde_json::from_reader(response.take(512 * 1024)).map_err(|_| ())?;
    let newer = version(&release.tag_name)? > version(env!("CARGO_PKG_VERSION"))?;
    Ok(newer.then_some(release.tag_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{create_desk, model::Match, Data, Live, Msg, Store};
    use std::time::Instant;

    fn fixture() -> Desk {
        let accounts = ["EUW1", "BR1", "NA1"]
            .into_iter()
            .enumerate()
            .map(|(i, region)| Account {
                id: i.to_string(),
                region: region.into(),
                username: "fixture".into(),
                password: "fixture".into(),
                favorite: i == 2,
                ..Default::default()
            })
            .collect();
        let data = Data {
            accounts,
            api_key: "fixture".into(),
            ..Default::default()
        };
        create_desk(
            Store::open(std::path::Path::new(":memory:")).unwrap(),
            Default::default(),
            data,
            std::sync::mpsc::channel().1,
        )
    }

    fn live(id: Option<u64>) -> Live {
        Live {
            game_id: id,
            ..Default::default()
        }
    }

    // Let tick process replies without starting key checks or network jobs.
    fn begin(d: &mut Desk) -> Account {
        d.validating = false;
        let job = d.next_sync().unwrap();
        d.validating = true;
        job
    }

    fn reply(d: &mut Desk, id: &str, result: Result<Account, String>) {
        d.tx.send(ResultMsg::Synced(
            d.keys.generation,
            id.into(),
            result.map(Box::new),
        ))
        .unwrap();
        let _ = d.tick();
    }

    #[test]
    fn streamer_search_and_selection_ignore_private_fields_in_both_languages() {
        let mut d = fixture();
        d.data.accounts[0].name = "HiddenPlayer".into();
        d.data.accounts[0].tag = "DEMO".into();
        d.data.accounts[0].label = "PrivateLabel".into();
        d.data.streamer = true;
        for (english, alias) in [(false, "compte 01"), (true, "account 01")] {
            d.data.english = english;
            for query in ["hidden", "demo", "private", "fixture"] {
                d.search = query.into();
                assert!(d.visible_accounts().is_empty());
                d.select_visible(true);
                assert!(d.checked.is_empty());
            }
            for query in [alias, "euw1"] {
                d.search = query.into();
                let profiles = d.visible_accounts();
                assert_eq!(profiles.len(), 1);
                assert_eq!(profiles[0].id, "0");
            }
        }
        d.data.streamer = false;
        d.search = "hiddenplayer#demo".into();
        assert_eq!(d.visible_accounts().len(), 1);
    }

    #[test]
    fn selection_survives_filters_and_queues_three_unique_jobs() {
        let mut d = fixture();
        d.data.accounts[0].label = "Équipe".into();
        d.data.accounts[1].name = "Fixture".into();
        d.data.accounts[1].tag = "Test".into();
        d.data.accounts[1].last_sync = "2026-01-01T00:00:00Z".into();
        d.sort = Sort::Region;
        let _ = d.update(Msg::Scope(Scope::Never));
        let _ = d.update(Msg::SelectVisible(true));
        assert_eq!(d.checked.len(), 2);
        d.search = "  ÉQUIPE ".into();
        let _ = d.update(Msg::SelectVisible(false));
        assert_eq!(d.checked.len(), 1);
        assert!(d.checked.contains("2"));
        d.search = "fixture#test".into();
        assert!(d.visible_accounts().is_empty());
        let _ = d.update(Msg::Scope(Scope::All));
        let _ = d.update(Msg::SelectVisible(true));
        let _ = d.update(Msg::SelectSync("0".into(), true));
        assert_eq!(d.checked.len(), 3);
        let _ = d.update(Msg::SyncSelected);
        assert!(d.checked.is_empty());
        d.search.clear();
        d.select_visible(true);
        d.sync_selected();
        assert_eq!(d.pending_sync.len(), 3);
        for id in ["1", "0", "2"] {
            let job = begin(&mut d);
            assert_eq!(job.id, id);
            if id == "0" {
                reply(&mut d, id, Err("offline".into()));
            } else {
                reply(&mut d, id, Ok(job));
            }
        }
        d.scope = Scope::Failed;
        d.select_visible(true);
        assert_eq!(d.checked.len(), 1);
        assert!(d.checked.contains("0"));
    }

    #[test]
    fn manual_pause_finishes_active_job_and_survives_key_validation() {
        use crate::keys::Purpose;
        let mut d = fixture();
        d.data.open_portal = false;
        let key = std::mem::take(&mut d.data.api_key);
        d.select_visible(true);
        d.sync_selected();
        assert_eq!(d.checked.len(), 3);
        assert!(d.pending_sync.is_empty());
        d.data.api_key = key;
        d.sync_selected();
        let job = begin(&mut d);
        let id = job.id.clone();
        let _ = d.update(Msg::PauseSync(true));
        reply(&mut d, &id, Ok(job));
        assert_eq!(d.sync_status(&id), Status::Success);
        d.validating = false;
        assert!(d.next_sync().is_none());
        assert_eq!(d.pending_sync.len(), 2);

        d.deny_key();
        let _ = d.update(Msg::PauseSync(false));
        assert!(d.next_sync().is_none());
        assert_eq!(d.resume_sync.len(), 2);
        let _ = d.update(Msg::PauseSync(true));
        let ticket = d.keys.begin(Purpose::Preview);
        d.finish_key(ticket, Purpose::Preview, d.data.api_key.clone(), Ok(()));
        assert!(!d.key_denied);
        assert!(d.next_sync().is_none());
        assert_eq!(d.pending_sync.len(), 2);
        let _ = d.update(Msg::PauseSync(false));
        assert!(d.next_sync().is_some());
        assert_eq!(d.pending_sync.len(), 1);
    }

    #[test]
    fn retry_failed_ignores_search_and_is_idempotent() {
        let mut d = fixture();
        d.data.accounts = (0..18)
            .map(|i| Account {
                id: i.to_string(),
                name: format!("Fixture{i}"),
                region: "EUW1".into(),
                ..Default::default()
            })
            .collect();
        d.search = "No matches".into();
        d.enqueue_all();
        for i in 0..18 {
            let id = i.to_string();
            assert_eq!(d.sync_status(&id), Status::Queued);
            let job = begin(&mut d);
            assert_eq!(job.id, id);
            assert_eq!(d.sync_status(&id), Status::Running);
            if matches!(i, 2 | 11) {
                reply(&mut d, &id, Err("offline".into()));
                assert_eq!(d.sync_status(&id), Status::Failed);
            } else {
                reply(&mut d, &id, Ok(job));
                assert_eq!(d.sync_status(&id), Status::Success);
            }
        }
        for _ in 0..2 {
            let _ = d.update(Msg::RetryFailed);
        }
        assert_eq!(d.pending_sync.len(), 2);
        for id in ["2", "11"] {
            assert_eq!(d.sync_status(id), Status::Queued);
            let job = begin(&mut d);
            assert_eq!(job.id, id);
            reply(&mut d, id, Ok(job));
        }
        assert!(d
            .data
            .accounts
            .iter()
            .all(|a| d.sync_status(&a.id) == Status::Success));
        d.retry_failed();
        assert!(d.syncing.is_empty());
    }

    #[test]
    fn confirmed_idle_after_transient_live_error_still_refreshes_once() {
        for interruption in [false, true] {
            let mut d = fixture();
            d.data.accounts[0].live_enabled = true;
            d.data.accounts[0].puuid = "owner".into();
            d.next_poll = Instant::now() + Duration::from_secs(3600);
            d.validating = true;
            let poll = |d: &mut Desk, result| {
                d.tx.send(ResultMsg::Live(d.epoch, "0".into(), result))
                    .unwrap();
                let _ = d.tick();
            };
            poll(&mut d, Ok(Some(live(Some(42)))));
            if interruption {
                poll(&mut d, Err("timeout".into()));
            }
            assert!(d.pending_sync.is_empty());
            poll(&mut d, Ok(None));
            poll(&mut d, Ok(None));
            assert_eq!(d.pending_sync.len(), 1);
            assert_eq!(d.sync_status("0"), Status::Queued);
        }
    }

    #[test]
    fn direct_game_change_and_pending_result_use_exact_saved_match() {
        let mut d = fixture();
        d.observe_game("0", Some(&live(Some(42))));
        d.observe_game("0", Some(&live(None)));
        assert!(d.pending_sync.is_empty());
        d.observe_game("0", Some(&live(Some(43))));
        let mut first = begin(&mut d);
        // A second ending during this job requires its own subsequent check.
        d.observe_game("0", None);
        let game = |id: &str| Match {
            id: id.into(),
            win: true,
            ..Default::default()
        };
        first.matches = vec![game("EUW1_42")];
        reply(&mut d, "0", Ok(first));
        assert_eq!(d.sync_status("0"), Status::Queued);
        let mut second = begin(&mut d);
        second.matches.push(game("NA1_43"));
        reply(&mut d, "0", Ok(second));
        assert_eq!(d.sync_status("0"), Status::Waiting);
        d.retry_failed();
        assert!(d.pending_sync.is_empty());
        d.dispatch_due(Instant::now() + Duration::from_secs(31));
        let mut third = begin(&mut d);
        third.matches.push(game("EUW1_43"));
        reply(&mut d, "0", Ok(third));
        assert_eq!(d.sync_status("0"), Status::Success);
        d.dispatch_due(Instant::now() + Duration::from_secs(600));
        assert!(d.pending_sync.is_empty());
        let stored = d.store.load().unwrap();
        assert_eq!(stored.accounts[0].record.totals(), (3, 3));
    }

    #[test]
    fn manual_refresh_confirming_a_due_result_cancels_the_retry() {
        let mut d = fixture();
        d.observe_game("0", Some(&live(Some(42))));
        d.observe_game("0", None);
        let first = begin(&mut d);
        reply(&mut d, "0", Ok(first));
        d.enqueue_sync("0".into());
        let mut job = begin(&mut d);
        d.dispatch_due(Instant::now() + Duration::from_secs(31));
        job.matches.push(Match {
            id: "EUW1_42".into(),
            ..Default::default()
        });
        reply(&mut d, "0", Ok(job));
        assert_eq!(d.sync_status("0"), Status::Success);
        assert!(d.pending_sync.is_empty());
    }
    #[test]
    fn interrupted_result_check_requires_explicit_retry_and_exact_match() {
        let mut d = fixture();
        d.observe_game("0", Some(&live(Some(42))));
        d.observe_game("0", None);
        begin(&mut d);
        reply(&mut d, "0", Err("offline".into()));
        assert_eq!(d.sync_status("0"), Status::Failed);
        d.dispatch_due(Instant::now() + Duration::from_secs(600));
        assert!(d.pending_sync.is_empty());
        d.retry_failed();
        let retry = begin(&mut d);
        reply(&mut d, "0", Ok(retry));
        assert_eq!(d.sync_status("0"), Status::Missing);
        d.forget_game("0");
        assert_eq!(d.sync_status("0"), Status::Idle);
    }

    #[test]
    fn retries_are_spaced_from_response_and_bounded_even_without_an_id() {
        for number in [Some(42), None, Some(0)] {
            let mut d = fixture();
            let mut now = Instant::now();
            let finish = |d: &mut Desk, at| {
                assert_eq!(begin(d).id, "0");
                d.active_sync = None;
                d.syncing.remove("0");
                d.finish_refresh("0", true, at);
            };
            d.enqueue_sync("0".into());
            let early = begin(&mut d);
            d.observe_game("0", Some(&live(number)));
            d.observe_game("0", None);
            reply(&mut d, "0", Ok(early));
            finish(&mut d, now);
            if number == Some(42) {
                for delay in [30, 60, 120] {
                    assert_eq!(d.sync_status("0"), Status::Waiting);
                    // A second idle report for the same game cannot reset the deadline.
                    d.observe_game("0", Some(&live(number)));
                    d.observe_game("0", None);
                    now += Duration::from_secs(delay);
                    d.dispatch_due(now - Duration::from_millis(1));
                    assert!(d.pending_sync.is_empty());
                    d.dispatch_due(now);
                    d.dispatch_due(now);
                    assert_eq!(d.pending_sync.len(), 1);
                    now += Duration::from_secs(15);
                    finish(&mut d, now);
                }
            }
            assert_eq!(d.sync_status("0"), Status::Missing);
            d.retry_failed();
            d.dispatch_due(now + Duration::from_secs(3600));
            assert!(d.pending_sync.is_empty());
            d.enqueue_sync("0".into());
            let mut manual = begin(&mut d);
            manual.matches.push(Match {
                id: "EUW1_42".into(),
                ..Default::default()
            });
            reply(&mut d, "0", Ok(manual));
            assert_eq!(
                d.sync_status("0"),
                if number == Some(42) {
                    Status::Success
                } else {
                    Status::Missing
                }
            );
        }
    }

    #[test]
    fn jobs_are_serial_and_do_not_copy_login_fields() {
        let mut desk = fixture();
        assert!(!desk.data.auto_sync);
        let _ = desk.update(Msg::Sync("1".into()));
        desk.enqueue_all();
        desk.enqueue_all();
        assert_eq!(desk.syncing.len(), 3);
        assert_eq!(desk.pending_sync.len(), 3);
        desk.validating = true;
        assert!(desk.next_sync().is_none());
        desk.validating = false;
        let first = desk.next_sync().unwrap();
        assert_eq!(first.id, "1");
        assert!(first.username.is_empty() && first.password.is_empty());
        assert!(desk.next_sync().is_none());
        desk.active_sync = None;
        desk.syncing.remove("1");
        desk.data.accounts.remove(0);
        assert_eq!(desk.next_sync().unwrap().id, "2");
        assert_eq!(desk.syncing.len(), 1);
    }

    #[test]
    fn older_page_merges_only_archive_and_preserves_a_pending_refresh() {
        let mut d = fixture();
        let id = String::from("1");
        let _ = d.update(Msg::Older(id.clone()));
        assert!(d.syncing.is_empty());
        let a = &mut d.data.accounts[1];
        a.puuid = "owner".into();
        a.last_sync = "2026-03-10T12:00:00Z".into();
        a.lp = 17;
        a.matches.push(crate::model::Match {
            id: "latest".into(),
            win: true,
            ..Default::default()
        });
        a.record.capture(&a.matches);
        let _ = d.update(Msg::Older(id.clone()));
        let _ = d.update(Msg::Older(id.clone()));
        assert_eq!(d.pending_sync.len(), 1);
        let mut page = d.next_sync().unwrap();
        assert_eq!(page.record.totals(), (1, 1));
        assert!(page.username.is_empty() && page.password.is_empty());
        d.enqueue_sync(id.clone());
        page.record = Default::default();
        page.record.capture(&[crate::model::Match {
            id: "past".into(),
            win: false,
            ..Default::default()
        }]);
        page.matches.clear();
        page.last_sync.clear();
        // Keep validation and network dispatch off during this simulated result.
        d.validating = true;
        d.tx.send(ResultMsg::Synced(
            d.keys.generation,
            id.clone(),
            Ok(Box::new(page)),
        ))
        .unwrap();
        let _ = d.tick();
        let stored = d.store.load().unwrap();
        let a = &stored.accounts[1];
        assert_eq!(a.matches[0].id, "latest");
        assert_eq!(a.lp, 17);
        assert_eq!(a.last_sync, "2026-03-10T12:00:00Z");
        assert_eq!(a.record.totals(), (1, 2));
        assert!(d.older.is_empty());
        assert_eq!(d.pending_sync.front(), Some(&id));
    }

    #[test]
    fn old_pages_do_not_follow_a_reassigned_profile() {
        let mut d = fixture();
        d.data.accounts[0].puuid = "former-player".into();
        d.data.accounts[0].last_sync = "2026-03-10T12:00:00Z".into();
        d.enqueue_older("0".into());
        let mut page = d.next_sync().unwrap();
        page.record.observe("Evelynn");
        d.data.accounts[0].puuid = "other-player".into();
        d.validating = true;
        d.tx.send(ResultMsg::Synced(
            d.keys.generation,
            "0".into(),
            Ok(Box::new(page)),
        ))
        .unwrap();
        let _ = d.tick();
        assert!(!d.data.accounts[0].record.exact("Evelynn"));
        assert!(d.syncing.is_empty() && d.older.is_empty());
    }

    #[test]
    fn sorting_does_not_change_picker_shortcuts() {
        let mut d = fixture();
        d.data.accounts[0].last_played = "2026-03-10T12:00:00Z".into();
        d.data.accounts[1].last_played = "2026-03-10T13:00:00+02:00".into();
        d.data.accounts[0].record.capture(&[crate::model::Match {
            id: "A".into(),
            win: false,
            ..Default::default()
        }]);
        d.data.accounts[1].record.capture(&[crate::model::Match {
            id: "B".into(),
            win: true,
            ..Default::default()
        }]);
        d.sort = Sort::Region;
        assert_eq!(d.sorted()[0].id, "1");
        d.sort = Sort::Recent;
        assert_eq!(d.sorted()[0].id, "0");
        d.sort = Sort::WinRate;
        assert_eq!(
            d.sorted().iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            ["1", "0", "2"]
        );
        assert_eq!(d.picker_accounts()[0].id, "2");
    }

    #[test]
    fn release_tags_are_numeric_and_stable_only() {
        assert!(version("v0.7.10").unwrap() > version("0.7.9").unwrap());
        assert!(version("1.0.0").unwrap() > version("v0.8.0").unwrap());
        for tag in ["v0.7", "v0.7.0-rc.1", "v0.7.0.1", "v+1.0.0", "v0.8.0/other"] {
            assert!(version(tag).is_err());
        }
    }
}
