//! User-initiated password manager action, scoped to one signed Riot Client
//! window. No clipboard, global keystrokes, session files or private endpoints.
use crate::{launcher, trusted_client::Client};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{BSTR, VARIANT},
    Win32::{Foundation::HWND, System::Com::*, UI::Accessibility::*},
};
use zeroize::Zeroizing;

const STOP: &str = "Autofill stopped. Check the sign-in form in Riot Client.";
const TIMEOUT: &str =
    "No compatible Riot sign-in form found. If signed in, sign out in Riot Client first.";
const WINDOW: &str =
    "Riot Client was not detected in the foreground. Check the configured installation.";
const INACCESSIBLE: &str = "Riot Client detected. Windows cannot access the sign-in fields.";
const READ_ONLY: &str =
    "Riot Client detected. The sign-in fields do not support filling. Enter them manually.";
const CHECKED: &str =
    "Riot form recognized. Windows reports two writable fields. Nothing was entered.";
const FILLED: &str = "Fields filled. Confirm sign-in in Riot Client.";
const SUBMITTED: &str = "Sign-in requested once. Complete any verification in Riot Client.";
pub type Outcome = Result<&'static str, &'static str>;

struct Credentials {
    user: Zeroizing<String>,
    password: Zeroizing<String>,
    submit: bool,
}

impl crate::Desk {
    pub fn check_form(&mut self) {
        let Ok(timeout @ 10..=60) = self.prefs.timeout.trim().parse::<u64>() else {
            self.notify("Choose a sign-in timeout between 10 and 60 seconds.", true);
            return;
        };
        self.form_result = None;
        let path = if self.data.streamer {
            &self.data.client_path
        } else {
            &self.prefs.path
        };
        self.start_form(path.clone(), timeout, None);
    }
    pub fn begin_fill(&mut self, id: &str) {
        let Some(profile) = self.account(id).filter(|a| a.autofill) else {
            return;
        };
        let user = Zeroizing::new(profile.username.clone());
        let password = Zeroizing::new(profile.password.clone());
        let submit = profile.submit_login;
        self.picked = id.to_owned();
        self.start_form(
            self.data.client_path.clone(),
            self.data.sign_in_timeout(),
            Some(Credentials {
                user,
                password,
                submit,
            }),
        );
    }
    fn start_form(&mut self, path: String, timeout: u64, credentials: Option<Credentials>) {
        self.checking_form = credentials.is_none();
        let tx = self.tx.clone();
        self.fill_ticket += 1;
        let ticket = self.fill_ticket;
        let guard = Cancel::new();
        let cancel = guard.flag();
        self.filling = Some(guard);
        let end = Instant::now() + Duration::from_secs(timeout);
        self.fill_deadline = end;
        self.notice = None;
        thread::spawn(move || {
            let result = run(path, credentials, cancel, end);
            let _ = tx.send(crate::ResultMsg::Filled(ticket, result));
        });
    }
}

pub struct Cancel(Arc<AtomicBool>);
impl Cancel {
    pub fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }
    pub fn flag(&self) -> Arc<AtomicBool> {
        self.0.clone()
    }
}
impl Drop for Cancel {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: constructed once after a successful CoInitializeEx on this thread.
        unsafe { CoUninitialize() }
    }
}
fn can_submit(name: &str) -> bool {
    matches!(
        name.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
            .replace('’', "'")
            .as_str(),
        "sign in" | "log in" | "connexion" | "se connecter" | "s'identifier"
    )
}

struct Form {
    login: IUIAutomationElement,
    secret: IUIAutomationElement,
}
fn visible(e: &IUIAutomationElement, pid: u32) -> bool {
    // SAFETY: this worker owns the COM apartment and all element interfaces.
    unsafe {
        e.CurrentProcessId().ok() == Some(pid as i32)
            && e.CurrentIsEnabled().is_ok_and(|b| b.as_bool())
            && e.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool())
    }
}
fn expected_field(id: &str, protected: bool, password: bool) -> bool {
    protected == password && id == if password { "password" } else { "username" }
}
// Some Chromium accessibility trees expose a localized label but no ID.
// Never override a different ID or use the position or value of a field.
fn labeled_field(name: &str, protected: bool, password: bool) -> bool {
    let label = name.trim().to_lowercase().replace('’', "'");
    protected == password
        && if password {
            matches!(label.as_str(), "password" | "mot de passe")
        } else {
            matches!(label.as_str(), "username" | "nom d'utilisateur")
        }
}
fn field(e: &IUIAutomationElement, pid: u32, password: bool) -> bool {
    unsafe {
        visible(e, pid)
            && e.CurrentControlType().ok() == Some(UIA_EditControlTypeId)
            && e.CurrentIsPassword().is_ok_and(|b| {
                e.CurrentAutomationId().is_ok_and(|id| {
                    if id.is_empty() {
                        e.CurrentName().is_ok_and(|name| {
                            labeled_field(&name.to_string(), b.as_bool(), password)
                        })
                    } else {
                        expected_field(&id.to_string(), b.as_bool(), password)
                    }
                })
            })
    }
}
fn elements(
    automation: &IUIAutomation,
    root: &IUIAutomationElement,
    kind: UIA_CONTROLTYPE_ID,
) -> Option<Vec<IUIAutomationElement>> {
    unsafe {
        let filter = automation
            .CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0))
            .ok()?;
        let results = root.FindAll(TreeScope_Descendants, &filter).ok()?;
        let n = results.Length().ok()?;
        if !(1..=64).contains(&n) {
            return None;
        }
        (0..n).map(|i| results.GetElement(i).ok()).collect()
    }
}
fn form(
    automation: &IUIAutomation,
    root: &IUIAutomationElement,
    pid: u32,
) -> Result<Form, &'static str> {
    let edits = elements(automation, root, UIA_EditControlTypeId).ok_or(INACCESSIBLE)?;
    let fields: Vec<_> = edits.into_iter().filter(|e| visible(e, pid)).collect();
    if fields.len() != 2 {
        return Err(TIMEOUT);
    }
    let login = fields
        .iter()
        .find(|e| field(e, pid, false))
        .ok_or(TIMEOUT)?
        .clone();
    let secret = fields
        .iter()
        .find(|e| field(e, pid, true))
        .ok_or(TIMEOUT)?
        .clone();
    // Check both patterns without reading either field's contents.
    for e in [&login, &secret] {
        let writable = unsafe {
            e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .and_then(|p| p.CurrentIsReadOnly())
                .is_ok_and(|b| !b.as_bool())
        };
        if !writable {
            return Err(READ_ONLY);
        }
    }
    Ok(Form { login, secret })
}
fn submit_button(
    automation: &IUIAutomation,
    root: &IUIAutomationElement,
    pid: u32,
) -> Option<IUIAutomationElement> {
    let buttons = elements(automation, root, UIA_ButtonControlTypeId)?;
    let mut matching = buttons.into_iter().filter(|e| unsafe {
        visible(e, pid)
            && e.CurrentName()
                .is_ok_and(|name| can_submit(&name.to_string()))
    });
    let candidate = matching.next()?;
    matching.next().is_none().then_some(candidate)
}

trait Target {
    fn ready(&self) -> bool;
    fn username(&self, value: &str) -> bool;
    fn username_matches(&self, value: &str) -> bool;
    fn password(&self, value: &str) -> bool;
    fn submit(&self, user: &str) -> bool;
}
fn handle_form(target: &impl Target, credentials: Option<&Credentials>) -> Outcome {
    match credentials {
        None if target.ready() => Ok(CHECKED),
        None => Err(STOP),
        Some(c) => deliver(target, &c.user, &c.password, c.submit),
    }
}
fn deliver(target: &impl Target, user: &str, password: &str, submit: bool) -> Outcome {
    if user.is_empty() || password.is_empty() || user.contains('\0') || password.contains('\0') {
        return Err("Save the login username and password first.");
    }
    if !target.ready()
        || !target.username(user)
        || !target.username_matches(user)
        || !target.ready()
    {
        return Err(STOP);
    }
    if !target.password(password) {
        return Err(STOP);
    }
    if submit && target.username_matches(user) && target.ready() && target.submit(user) {
        Ok(SUBMITTED)
    } else {
        Ok(FILLED)
    }
}

struct Login<'a> {
    automation: &'a IUIAutomation,
    root: &'a IUIAutomationElement,
    form: Form,
    client: &'a Client,
    cancel: &'a AtomicBool,
    end: Instant,
}
impl Login<'_> {
    fn active(&self) -> bool {
        !self.cancel.load(Ordering::SeqCst) && Instant::now() < self.end && self.client.active()
    }
    fn set(&self, e: &IUIAutomationElement, value: &str, password: bool) -> bool {
        // Set only the exact UIA element. Never fall back to keyboard input.
        unsafe {
            let Ok(pattern) =
                e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            else {
                return false;
            };
            if !pattern.CurrentIsReadOnly().is_ok_and(|b| !b.as_bool())
                || !field(e, self.client.pid, password)
                || !self.active()
            {
                return false;
            }
            pattern.SetValue(&BSTR::from(value)).is_ok()
        }
    }
}
impl Target for Login<'_> {
    fn ready(&self) -> bool {
        self.active()
            && field(&self.form.login, self.client.pid, false)
            && field(&self.form.secret, self.client.pid, true)
            && self.active()
    }
    fn username(&self, value: &str) -> bool {
        self.set(&self.form.login, value, false)
    }
    fn password(&self, value: &str) -> bool {
        self.set(&self.form.secret, value, true)
    }
    fn username_matches(&self, value: &str) -> bool {
        unsafe {
            self.active()
                && field(&self.form.login, self.client.pid, false)
                && self
                    .form
                    .login
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .and_then(|p| p.CurrentValue())
                    .is_ok_and(|s| s == value)
        }
    }
    fn submit(&self, user: &str) -> bool {
        // A missing, localized or ambiguous button leaves confirmation to the user.
        thread::sleep(Duration::from_millis(180));
        if !self.ready() {
            return false;
        }
        let Some(button) = submit_button(self.automation, self.root, self.client.pid) else {
            return false;
        };
        unsafe {
            let Ok(invoke) =
                button.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
            else {
                return false;
            };
            visible(&button, self.client.pid)
                && self.username_matches(user)
                && button
                    .CurrentName()
                    .is_ok_and(|name| can_submit(&name.to_string()))
                && self.ready()
                && invoke.Invoke().is_ok()
        }
    }
}

fn run(
    path: String,
    credentials: Option<Credentials>,
    cancel: Arc<AtomicBool>,
    end: Instant,
) -> Outcome {
    let services = if path.trim().is_empty() {
        launcher::discover().ok_or("Configure Riot Client in Settings.")?
    } else {
        path.trim().trim_matches('"').to_owned()
    };
    let services = PathBuf::from(services);
    // SAFETY: dedicated MTA thread. Interfaces are dropped before the apartment.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| STOP)?;
    }
    let _apartment = Apartment;
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|_| STOP)? };
    let mut client: Option<Client> = None;
    let mut reason = WINDOW;
    while !cancel.load(Ordering::SeqCst) && Instant::now() < end {
        thread::sleep(Duration::from_millis(300));
        if client.is_none() {
            client = Client::find(&services)?;
        }
        let Some(current) = client.as_ref() else {
            continue;
        };
        if !current.active() {
            // The splash screen may be replaced before either field is ready.
            // Reverify the new window from scratch before any delivery.
            client = None;
            reason = WINDOW;
            continue;
        }
        reason = INACCESSIBLE;
        let Ok(root) = (unsafe { automation.ElementFromHandle(HWND(current.window)) }) else {
            continue;
        };
        if unsafe { root.CurrentProcessId().ok() } != Some(current.pid as i32) {
            continue;
        }
        match form(&automation, &root, current.pid) {
            Err(message) => reason = message,
            Ok(fields) => {
                let login = Login {
                    automation: &automation,
                    root: &root,
                    form: fields,
                    client: current,
                    cancel: &cancel,
                    end,
                };
                return handle_form(&login, credentials.as_ref());
            }
        }
    }
    Err(reason)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[derive(Default)]
    struct Mock {
        changed: bool,
        mismatch: bool,
        button: bool,
        fields: Cell<u8>,
        submits: Cell<u8>,
    }
    impl Target for Mock {
        fn ready(&self) -> bool {
            !(self.changed && self.fields.get() > 0)
        }
        fn username(&self, _: &str) -> bool {
            self.fields.set(self.fields.get() + 1);
            true
        }
        fn username_matches(&self, _: &str) -> bool {
            !self.mismatch
        }
        fn password(&self, _: &str) -> bool {
            self.fields.set(self.fields.get() + 1);
            true
        }
        fn submit(&self, _: &str) -> bool {
            self.submits.set(self.submits.get() + 1);
            self.button
        }
    }
    #[test]
    fn form_check_does_not_type_or_submit() {
        let t = Mock {
            button: true,
            ..Default::default()
        };
        assert_eq!(handle_form(&t, None), Ok(CHECKED));
        assert_eq!((t.fields.get(), t.submits.get()), (0, 0));
    }
    #[test]
    fn exact_accessibility_labels_still_require_protection() {
        for name in ["Password", "Mot de passe"] {
            assert!(labeled_field(name, true, true));
            assert!(!labeled_field(name, false, true));
        }
        for name in ["USERNAME", "Nom d’utilisateur"] {
            assert!(labeled_field(name, false, false));
            assert!(!labeled_field(name, true, false));
        }
        for name in [
            "",
            "OTP",
            "Confirm password",
            "Nouveau mot de passe",
            "Search",
        ] {
            assert!(!labeled_field(name, true, true));
            assert!(!labeled_field(name, false, false));
        }
    }
    #[test]
    fn no_secret_after_focus_loss_or_username_mismatch() {
        for t in [
            Mock {
                changed: true,
                ..Default::default()
            },
            Mock {
                mismatch: true,
                ..Default::default()
            },
        ] {
            assert!(deliver(&t, "demo", "fixture", true).is_err());
            assert_eq!(t.fields.get(), 1);
            assert_eq!(t.submits.get(), 0);
        }
    }
    #[test]
    fn only_submits_once_with_explicit_opt_in() {
        let t = Mock {
            button: true,
            ..Default::default()
        };
        assert_eq!(deliver(&t, "demo", "fixture", false), Ok(FILLED));
        assert_eq!(t.submits.get(), 0);
        assert_eq!(deliver(&t, "demo", "fixture", true), Ok(SUBMITTED));
        assert_eq!(t.submits.get(), 1);
    }
    #[test]
    fn ambiguous_actions_require_user() {
        assert_eq!(
            deliver(&Mock::default(), "demo", "fixture", true),
            Ok(FILLED)
        );
        assert!(can_submit("Se connecter"));
        for label in [
            "",
            "Register",
            "Sign in with Google",
            "Play",
            "Confirm",
            "Log out",
        ] {
            assert!(!can_submit(label));
        }
    }
    #[test]
    fn protected_field_is_required_for_password() {
        assert!(expected_field("password", true, true));
        assert!(expected_field("username", false, false));
        assert!(!expected_field("password", false, true));
        assert!(!expected_field("username", true, true));
        assert!(!expected_field("otp", true, true));
        assert!(!expected_field("username", true, false));
    }
    #[test]
    fn dropping_request_cancels_worker() {
        let c = Cancel::new();
        let flag = c.flag();
        drop(c);
        assert!(flag.load(Ordering::SeqCst));
    }
}
