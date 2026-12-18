//! Session-only outcomes for recent-history refreshes. Spectator errors never
//! replace the last confirmed game. Nothing here is written to the vault.
use crate::{Desk, Live};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Status {
    #[default]
    Idle,
    Queued,
    Running,
    Paused,
    Success,
    Failed,
    Waiting,
    Missing,
}

#[derive(Default)]
pub struct Report {
    profiles: HashMap<String, Profile>,
}

#[derive(Default)]
struct Profile {
    outcome: Status,
    live: Option<Playing>,
    // Two games can finish while the same profile is still in the queue.
    checks: Vec<Check>,
}

struct Playing(Option<u64>);

struct Check {
    target: Option<String>,
    retries: usize,
    phase: Phase,
}

#[derive(PartialEq)]
enum Phase {
    Ready,
    Running,
    Later(Instant),
    Manual,
}

impl Report {
    pub(super) fn begin_refresh(&mut self, id: &str) {
        if let Some(profile) = self.profiles.get_mut(id) {
            for check in &mut profile.checks {
                if check.phase == Phase::Ready {
                    check.phase = Phase::Running;
                }
            }
        }
    }
}

impl Desk {
    pub fn sync_status(&self, id: &str) -> Status {
        let older = self.older.contains(id);
        if !older || self.refresh_after_page.contains(id) {
            if self.resume_sync.contains(id) {
                return Status::Paused;
            }
            if self.syncing.contains(id) {
                // A cancelled worker can still own the slot while a job for
                // the new key or identity waits with the same local ID.
                return if !older
                    && self.active_sync.as_deref() == Some(id)
                    && !self.pending_sync.iter().any(|queued| queued == id)
                {
                    Status::Running
                } else {
                    Status::Queued
                };
            }
        }
        self.report
            .profiles
            .get(id)
            .map_or(Status::Idle, |p| p.outcome)
    }

    pub fn retry_failed(&mut self) {
        let ids: Vec<_> = self
            .data
            .accounts
            .iter()
            .filter(|a| self.sync_status(&a.id) == Status::Failed)
            .map(|a| a.id.clone())
            .collect();
        for id in ids {
            self.enqueue_sync(id);
        }
    }

    pub fn forget_report(&mut self, id: &str) {
        self.report.profiles.remove(id);
    }

    pub fn forget_game(&mut self, id: &str) {
        if let Some(p) = self.report.profiles.get_mut(id) {
            p.live = None;
            p.checks.clear();
            if matches!(p.outcome, Status::Waiting | Status::Missing) {
                p.outcome = Status::Idle;
            }
        }
    }

    /// Only call this for successful Spectator replies, including confirmed idle.
    pub fn observe_game(&mut self, id: &str, game: Option<&Live>) {
        let Some(account) = self.data.accounts.iter().find(|a| a.id == id) else {
            return;
        };
        let p = self.report.profiles.entry(id.to_owned()).or_default();
        let previous = p.live.take();
        if let Some(game) = game {
            let current = game.game_id.filter(|n| *n != 0);
            let last = previous.as_ref().and_then(|g| g.0);
            p.live = Some(Playing(current.or(last)));
            // A missing numeric ID on one poll doesn't prove a change of game.
            if !matches!((last, current), (Some(a), Some(b)) if a != b) {
                return;
            }
        }
        let Some(Playing(ended)) = previous else {
            return;
        };
        let target = ended.map(|n| format!("{}_{n}", account.region.to_ascii_uppercase()));
        if target.is_some() && p.checks.iter().any(|c| c.target == target) {
            return;
        }
        // A terminal result belongs to the previous game only.
        p.checks.retain(|c| c.phase != Phase::Manual);
        p.checks.push(Check {
            target,
            retries: 0,
            phase: Phase::Ready,
        });
        p.outcome = Status::Waiting;
        self.enqueue_sync(id.to_owned());
    }

    pub fn dispatch_due(&mut self, now: Instant) {
        if self.key_denied || self.data.api_key.is_empty() {
            return;
        }
        let mut due = Vec::new();
        for (id, p) in &mut self.report.profiles {
            let mut queue = false;
            for c in &mut p.checks {
                if matches!(c.phase, Phase::Later(at) if at <= now) {
                    c.phase = Phase::Ready;
                    queue = true;
                }
            }
            if queue {
                due.push(id.clone());
            }
        }
        for id in due {
            self.enqueue_sync(id);
        }
    }

    /// Read the committed record only. Neither an unrelated game nor an
    /// uncommitted worker reply can confirm a result.
    pub fn finish_refresh(&mut self, id: &str, success: bool, now: Instant) {
        const DELAYS: [u64; 3] = [30, 60, 120];
        let Some(account) = self.data.accounts.iter().find(|a| a.id == id) else {
            return;
        };
        let p = self.report.profiles.entry(id.to_owned()).or_default();
        p.checks.retain_mut(|c| {
            // A manual refresh may have committed the expected result while
            // the next scheduled check became ready. Do not queue it again.
            if success
                && c.target
                    .as_ref()
                    .is_some_and(|t| account.record.known_game(t))
            {
                return false;
            }
            if c.phase == Phase::Running {
                c.phase = Phase::Manual;
                if success && c.target.is_some() {
                    if let Some(&delay) = DELAYS.get(c.retries) {
                        c.retries += 1;
                        c.phase = Phase::Later(now + Duration::from_secs(delay));
                    }
                }
            }
            true
        });
        p.outcome = if !success {
            Status::Failed
        } else if p.checks.is_empty() {
            Status::Success
        } else if p.checks.iter().any(|c| c.phase != Phase::Manual) {
            Status::Waiting
        } else {
            Status::Missing
        };
        if p.checks.iter().any(|c| c.phase == Phase::Ready) {
            self.enqueue_sync(id.to_owned());
        }
    }
}
