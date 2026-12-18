//! Key lifecycle. Riot issues keys on its own portal. A new candidate never
//! replaces a working key until the platform status request succeeds.
use super::{launcher, riot, Desk, ResultMsg};
#[cfg(test)]
use crate::Msg;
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
    last_success: Option<chrono::DateTime<chrono::Local>>,
    unavailable: bool,
    checking_saved: bool,
    pub pending: Option<Purpose>,
}

impl Checks {
    pub fn new(now: Instant) -> Self {
        Self {
            ticket: 0,
            generation: 0,
            next: now,
            accepted: false,
            last_success: None,
            unavailable: false,
            checking_saved: false,
            pending: None,
        }
    }
    pub fn due(&self, now: Instant) -> bool {
        self.pending.is_none() && now >= self.next
    }
    pub(super) fn begin(&mut self, purpose: Purpose) -> u64 {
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
        self.unavailable = !ok;
        if ok {
            self.last_success = Some(chrono::Local::now());
        }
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
    pub fn key_status(&self) -> &'static str {
        if self.data.api_key.is_empty() {
            self.l("Clé absente", "No key")
        } else if self.keys.pending.is_some() && self.keys.checking_saved {
            self.l("Vérification clé…", "Checking key…")
        } else if self.key_denied {
            self.l("Accès refusé", "Access denied")
        } else if self.keys.unavailable {
            self.l("Clé · test indisponible", "Key check unavailable")
        } else if self.keys.accepted {
            self.l("Clé vérifiée", "Key verified")
        } else {
            self.l("Clé enregistrée", "Key saved")
        }
    }
    pub fn key_checked(&self) -> String {
        match self.keys.last_success {
            Some(date) => format!(
                "{} · {}",
                self.l("Dernier contrôle réussi", "Last successful check"),
                date.format(if self.data.english {
                    "%Y-%m-%d %H:%M"
                } else {
                    "%d/%m/%Y %H:%M"
                })
            ),
            None => self
                .l(
                    "Aucun contrôle réussi cette session",
                    "No successful check this session",
                )
                .into(),
        }
    }
    pub fn diagnostic(&self) -> String {
        use crate::sync::Status::*;
        let states: Vec<_> = self
            .data
            .accounts
            .iter()
            .map(|a| self.sync_status(&a.id))
            .collect();
        let count = |status| states.iter().filter(|&&s| s == status).count();
        let mut lines = vec![format!(
            "League Desk {} · {} · {} {} s",
            env!("CARGO_PKG_VERSION"),
            self.key_status(),
            self.l("Délai Riot", "Riot cooldown"),
            riot::sync_wait()
        )];
        for group in [
            [
                (Queued, self.l("En file", "Queued")),
                (Running, self.l("En cours", "Running")),
                (Paused, self.l("En pause", "Paused")),
                (Failed, self.l("Échecs", "Failed")),
            ],
            [
                (Success, self.l("Réussites", "Successful")),
                (Waiting, self.l("Résultats attendus", "Awaiting results")),
                (Missing, self.l("Indisponibles", "Unavailable")),
                (Idle, self.l("Sans demande", "Idle")),
            ],
        ] {
            lines.push(
                group
                    .iter()
                    .map(|&(s, label)| format!("{label} {}", count(s)))
                    .collect::<Vec<_>>()
                    .join("   ·   "),
            );
        }
        lines.push(format!(
            "{} {}   ·   {} {}",
            self.l("Erreurs du direct", "Live errors"),
            self.live.values().filter(|v| v.is_err()).count(),
            self.l("Pages d’historique en attente", "Pending history pages"),
            self.older.len()
        ));
        lines.join("\n")
    }
    pub fn cancel_check(&mut self) {
        self.keys.cancel();
        self.validating = false;
    }

    pub fn check_key(&mut self, key: String, purpose: Purpose) {
        if key.is_empty() {
            self.notify("Enter a key or open the developer portal.", true);
            return;
        }
        self.keys.checking_saved = key == self.data.api_key;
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
        self.keys.last_success = None;
        self.keys.unavailable = false;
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
            self.resume_job(id);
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
    fn last_check_is_scoped_to_the_saved_key() {
        let mut d = fixture();
        let t = d.keys.begin(Purpose::Monitor);
        d.finish_key(t, Purpose::Monitor, "old-fixture".into(), Ok(()));
        let stamp = d.keys.last_success.unwrap();
        let t = d.keys.begin(Purpose::Preview);
        d.finish_key(
            t,
            Purpose::Preview,
            "candidate".into(),
            Err(riot::DENIED.into()),
        );
        assert!(d.keys.accepted && !d.key_denied);
        let t = d.keys.begin(Purpose::Monitor);
        d.finish_key(
            t,
            Purpose::Monitor,
            "old-fixture".into(),
            Err("timeout".into()),
        );
        assert_eq!(d.keys.last_success, Some(stamp));
        assert!(d.keys.unavailable && !d.key_denied);
        d.key_changed();
        assert!(d.keys.last_success.is_none());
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
