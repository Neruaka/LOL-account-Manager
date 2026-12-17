//! Profile jobs are deduplicated and dispatched on the UI thread, one worker
//! at a time. Only public profile data goes to the Riot worker.
use super::{riot, stats, Account, Desk, ResultMsg};
use std::{cmp::Reverse, io::Read, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Default,
    Rank,
    WinRate,
    Region,
    Recent,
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

    pub fn enqueue_all(&mut self) {
        let ids: Vec<_> = self.data.accounts.iter().map(|a| a.id.clone()).collect();
        for id in ids {
            self.enqueue_sync(id);
        }
    }

    pub fn enqueue_sync(&mut self, id: String) {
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
        } else if self.older.contains(&id) {
            // A live game can end while the older page is downloading.
            self.refresh_after_page.insert(id);
        }
    }

    pub fn enqueue_older(&mut self, id: String) {
        if self.syncing.contains(&id) || self.older.contains(&id) {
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
        self.enqueue_sync(id);
    }

    fn next_sync(&mut self) -> Option<Account> {
        if self.active_sync.is_some()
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
                self.active_sync = Some(id);
                return Some(profile);
            }
            self.syncing.remove(&id);
            self.older.remove(&id);
            self.refresh_after_page.remove(&id);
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
    use crate::{create_desk, Data, Msg, Store};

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
