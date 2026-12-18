//! Display aliases are derived from vault order, never used to launch or sync.
use super::{Account, Desk, Page};

impl Desk {
    pub(super) fn set_streamer(&mut self, enabled: bool) {
        if enabled == self.data.streamer {
            return;
        }
        let mut data = self.data.clone();
        data.streamer = enabled;
        if !self.persist(data) {
            return;
        }
        self.notice = None;
        self.reveal = false;
        self.search.clear();
        self.picker_query.clear();
        self.picker_cursor = 0;
        self.champion_query.clear();
        if self.page == Page::Edit {
            self.go(Page::Home);
        }
    }

    pub(crate) fn profile_number(&self, a: &Account) -> String {
        self.data
            .accounts
            .iter()
            .position(|x| x.id == a.id)
            .map(|index| format!("{:02}", index + 1))
            .unwrap_or_else(|| "—".into())
    }

    pub(crate) fn profile_name(&self, a: &Account) -> String {
        if self.data.streamer {
            format!("{} {}", self.l("Compte", "Account"), self.profile_number(a))
        } else {
            crate::ui::title(a)
        }
    }

    pub(crate) fn profile_id(&self, a: &Account) -> String {
        if self.data.streamer {
            format!("{}   ·   {}", self.profile_name(a), a.region)
        } else {
            crate::ui::riot_id(a)
        }
    }

    pub(crate) fn live_error(&self, error: &str) -> String {
        if self.data.streamer {
            self.l("Suivi indisponible", "Live tracking unavailable")
                .into()
        } else {
            self.tr(error)
        }
    }

    // Worker messages can contain arbitrary server text, names or local paths.
    // Redact at render time so messages queued before a toggle are covered too.
    pub(crate) fn notice_text(&self, message: &str, error: bool) -> String {
        if !self.data.streamer {
            return self.tr(message);
        }
        if error {
            self.l(
                "Échec de l’opération · Détails masqués",
                "Operation failed · Details hidden",
            )
        } else if message.ends_with(" synced.") {
            self.l("Synchronisation terminée", "Sync complete")
        } else {
            self.l(
                "Opération terminée · Détails masqués",
                "Operation complete · Details hidden",
            )
        }
        .into()
    }
}
