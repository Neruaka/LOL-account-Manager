//! Key lifecycle. Riot issues keys on its own portal. A new candidate never
//! replaces a working key until the platform status request succeeds.
use super::{launcher, riot, Desk, Msg, ResultMsg};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Monitor,
    Preview,
    Replace,
}

pub struct Checks {
    ticket: u64,
    pub generation: u64,
    next: Instant,
    pub accepted: bool,
    pub pending: Option<Purpose>,
}

impl Checks {
    pub fn new(now: Instant) -> Self {
        Self {
            ticket: 0,
            generation: 0,
            next: now,
            accepted: false,
            pending: None,
        }
    }
    pub fn due(&self, now: Instant) -> bool {
        self.pending.is_none() && now >= self.next
    }
    fn begin(&mut self, purpose: Purpose) -> u64 {
        self.ticket += 1;
        self.pending = Some(purpose);
        self.ticket
    }
    fn finish(&mut self, ticket: u64) -> bool {
        if ticket != self.ticket || self.pending.is_none() {
            return false;
        }
        self.pending = None;
        true
    }
    fn cancel(&mut self) {
        self.ticket += 1;
        self.pending = None;
    }
    fn schedule(&mut self, now: Instant, ok: bool) {
        self.accepted = ok;
        self.next = now + Duration::from_secs(if ok { 3600 } else { 300 });
    }
}

// Only an explicit Paste & activate action reads clipboard text. Reject
// unrelated clipboard contents locally, before creating any request.
pub fn looks_like_key(value: &str) -> bool {
    value
        .strip_prefix("RGAPI-")
        .is_some_and(|body| body.len() == 36 && uuid::Uuid::parse_str(body).is_ok())
}

impl Desk {
    pub fn cancel_check(&mut self) {
        self.keys.cancel();
        self.validating = false;
    }

    pub fn check_key(&mut self, key: String, purpose: Purpose) {
        if key.is_empty() {
            self.notify("Enter a key or open the developer portal.", true);
            return;
        }
        let ticket = self.keys.begin(purpose);
        self.validating = true;
        if purpose == Purpose::Replace {
            self.notify("Checking the replacement with Riot…", false);
        }
        let tx = self.tx.clone();
        let region = self.data.region.clone();
        std::thread::spawn(move || {
            let result = riot::validate(&key, &region);
            let _ = tx.send(ResultMsg::Key(ticket, purpose, key, result));
        });
    }

    pub fn key_changed(&mut self) {
        riot::cancel_sync();
        self.pending_sync.clear();
        self.keys.generation += 1;
        self.keys.accepted = false;
        self.key_denied = false;
        self.keys.next = Instant::now();
        self.resume_sync.extend(self.syncing.drain());
        self.invalidate();
    }

    pub fn deny_key(&mut self) {
        if self.key_denied {
            return;
        }
        if self.keys.pending == Some(Purpose::Monitor) {
            self.cancel_check();
        }
        self.key_denied = true;
        self.keys.accepted = false;
        riot::cancel_sync();
        if self.active_sync.is_some() {
            self.keys.generation += 1;
        }
        self.pending_sync.clear();
        self.resume_sync.extend(self.syncing.drain());
        self.invalidate();
        self.notify("Riot denied API access. Sync paused. Check key permissions or replace the key in Settings.",true);
        if self.data.open_portal {
            if let Err(e) = launcher::portal() {
                self.notify(e, true);
            }
        }
    }

    pub fn finish_key(
        &mut self,
        ticket: u64,
        purpose: Purpose,
        key: String,
        result: Result<(), String>,
    ) {
        if !self.keys.finish(ticket) {
            return;
        }
        self.validating = false;
        let active = key == self.data.api_key;
        if let Err(error) = result {
            if active {
                self.keys.schedule(Instant::now(), false);
                if error == riot::DENIED {
                    self.deny_key();
                }
            }
            if purpose != Purpose::Monitor {
                let text = if !active {
                    format!("{error} The saved key is unchanged.")
                } else {
                    error
                };
                self.notify(text, true);
            }
            return;
        }
        if !active {
            if purpose != Purpose::Replace {
                if purpose == Purpose::Preview {
                    self.notify(
                        "Riot accepted the key. Save settings to activate it.",
                        false,
                    );
                }
                return;
            }
            let mut next = self.data.clone();
            next.api_key = key;
            if !self.persist(next) {
                return;
            }
            self.key_changed();
        }
        self.key_denied = false;
        self.keys.schedule(Instant::now(), true);
        if purpose != Purpose::Monitor {
            self.notify("Riot accepted the saved key. Sync is enabled.", false);
            self.next_poll = Instant::now();
        }
        for id in std::mem::take(&mut self.resume_sync) {
            let _ = self.update(Msg::Sync(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Desk {
        let store = crate::Store::open(std::path::Path::new(":memory:")).unwrap();
        let data = crate::Data {
            api_key: "old-fixture".into(),
            region: "EUW1".into(),
            ..Default::default()
        };
        store.save(&data).unwrap();
        crate::create_desk(
            store,
            Default::default(),
            data,
            std::sync::mpsc::channel().1,
        )
    }
    #[test]
    fn saved_key_survives_failed_replacement_and_stale_result() {
        let mut d = fixture();
        let old = d.keys.begin(Purpose::Replace);
        let current = d.keys.begin(Purpose::Replace);
        d.finish_key(old, Purpose::Replace, "not-current".into(), Ok(()));
        d.finish_key(
            current,
            Purpose::Replace,
            "rejected".into(),
            Err(riot::DENIED.into()),
        );
        assert_eq!(d.store.load().unwrap().api_key, "old-fixture");
        assert!(!d.key_denied);
        let t = d.keys.begin(Purpose::Preview);
        d.finish_key(t, Purpose::Preview, "preview".into(), Ok(()));
        assert_eq!(d.store.load().unwrap().api_key, "old-fixture");
    }
    #[test]
    fn access_denied_then_replaced_resumes_without_network() {
        let mut d = fixture();
        let t = d.keys.begin(Purpose::Monitor);
        d.finish_key(
            t,
            Purpose::Monitor,
            "old-fixture".into(),
            Err(riot::DENIED.into()),
        );
        assert!(d.key_denied);
        let _ = d.update(Msg::Sync("removed-profile".into()));
        assert!(d.resume_sync.contains("removed-profile"));
        let t = d.keys.begin(Purpose::Replace);
        d.finish_key(t, Purpose::Replace, "accepted".into(), Ok(()));
        assert_eq!(d.store.load().unwrap().api_key, "accepted");
        assert!(!d.key_denied && d.keys.accepted && d.resume_sync.is_empty());
        assert_eq!(d.keys.generation, 1);
    }
    #[test]
    fn transient_error_does_not_trigger_portal_or_pause() {
        let mut d = fixture();
        let t = d.keys.begin(Purpose::Monitor);
        d.finish_key(
            t,
            Purpose::Monitor,
            "old-fixture".into(),
            Err("timeout".into()),
        );
        assert!(!d.key_denied);
        assert_eq!(d.store.load().unwrap().api_key, "old-fixture");
    }
    #[test]
    fn rejects_unrelated_clipboard_values() {
        assert!(!looks_like_key("example password"));
        assert!(!looks_like_key("RGAPI-short"));
        let v = format!("RGAPI-{}", uuid::Uuid::new_v4());
        assert!(looks_like_key(&v));
        assert!(!looks_like_key(&format!("{v}\nother text")));
    }
    #[test]
    fn older_validation_cannot_commit() {
        let mut c = Checks::new(Instant::now());
        let first = c.begin(Purpose::Replace);
        let last = c.begin(Purpose::Replace);
        assert!(!c.finish(first));
        assert!(c.finish(last));
        assert!(!c.finish(last));
        let cancelled = c.begin(Purpose::Preview);
        c.cancel();
        assert!(!c.finish(cancelled));
    }
    #[test]
    fn check_intervals_and_no_overlap() {
        let now = Instant::now();
        let mut c = Checks::new(now);
        assert!(c.due(now));
        let t = c.begin(Purpose::Monitor);
        assert!(!c.due(now));
        assert!(c.finish(t));
        c.schedule(now, true);
        assert!(!c.due(now + Duration::from_secs(3599)));
        assert!(c.due(now + Duration::from_secs(3600)));
        c.schedule(now, false);
        assert!(!c.due(now + Duration::from_secs(299)));
        assert!(c.due(now + Duration::from_secs(300)));
    }
}
