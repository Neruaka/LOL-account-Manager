//! The remembered profile is a user preference. Only Riot Client knows
//! whether a saved session is still valid and which player is signed in.
use crate::launcher;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Route {
    Resume,
    Switch,
    Setup,
}

/// Compare local profile IDs exactly. A missing ID cannot identify a session.
pub fn route(remembered: &str, selected: &str) -> Route {
    if remembered.trim().is_empty() || selected.trim().is_empty() {
        Route::Setup
    } else if remembered == selected {
        Route::Resume
    } else {
        Route::Switch
    }
}

/// Success only means Windows accepted the launch or foreground request.
pub fn launch(running: bool, path: &str) -> Result<(), String> {
    open_with(running, launcher::focus_client, || launcher::launch(path))
}

fn open_with(
    running: bool,
    focus: impl FnOnce() -> bool,
    start: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if !running {
        return start();
    }
    if focus() {
        Ok(())
    } else {
        Err("League is running. Open Riot Client from the taskbar or tray, then check the signed-in account.".into())
    }
}

pub fn hint(route: Route) -> &'static str {
    match route {
        Route::Resume => "Check the Riot ID before clicking Play. If the session expired, sign in again and complete any verification.",
        Route::Switch => "Check the Riot ID. If it differs, sign out in Riot Client and sign in to this account. You can scan the QR code with Riot Mobile and confirm on your phone.",
        Route::Setup => "Check the Riot ID in Riot Client. Sign in if needed and complete any verification. On a trusted PC, choose Stay Signed In to reuse this session.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ids_are_required_to_resume() {
        for (remembered, selected) in [("", ""), (" ", " "), ("", "a"), ("a", "")] {
            assert_eq!(route(remembered, selected), Route::Setup);
        }
        assert_eq!(route("a", "a"), Route::Resume);
        assert_eq!(route("a", "b"), Route::Switch);
        assert_eq!(route("a", "A"), Route::Switch);
    }

    #[test]
    fn a_running_client_is_never_relaunched() {
        let unexpected = || -> Result<(), String> { panic!("duplicate launch") };
        assert!(open_with(true, || true, unexpected).is_ok());
        assert!(open_with(true, || false, unexpected).is_err());
    }

    #[test]
    fn a_cold_start_propagates_launch_errors_without_focusing() {
        let result = open_with(
            false,
            || panic!("unexpected focus"),
            || Err("missing client".into()),
        );
        assert_eq!(result, Err("missing client".into()));
    }
}
