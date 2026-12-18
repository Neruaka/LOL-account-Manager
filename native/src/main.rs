#![windows_subsystem = "windows"]
mod art;
mod autofill;
mod clip;
mod keys;
mod lang;
mod launcher;
mod model;
mod privacy;
mod progress;
mod recent;
#[cfg(test)]
mod reliability_tests;
mod riot;
mod scout;
mod session;
mod shortcut;
mod stats;
mod store;
mod sync;
mod tray;
mod trusted_client;
mod ui;
use iced::{window, Font, Size, Subscription, Task};
use model::{Account, Data, Live};
use std::{
    collections::{HashMap, HashSet},
    env,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
use store::Store;
use sync::Sort;
use window::Id;

const REGIONS: &[&str] = &[
    "EUW1", "EUN1", "NA1", "KR", "BR1", "JP1", "LA1", "LA2", "ME1", "OC1", "RU", "SG2", "TR1",
    "TW2", "VN2",
];
#[derive(Copy, Clone, PartialEq)]
enum Page {
    Progress,
    Home,
    Stats,
    Champions,
    Details,
    Edit,
    Settings,
    Delete,
    Import,
}
#[derive(Copy, Clone, PartialEq)]
enum Win {
    Main,
    Picker,
    Companion,
}
#[derive(Copy, Clone)]
enum Field {
    Label,
    Name,
    Tag,
    Region,
    User,
    Password,
    Key,
    Path,
    Poll,
    Timeout,
    Search,
    Champion,
}
#[derive(Clone)]
enum Msg {
    Goal(String, String),
    Period(i64),
    Session(Option<chrono::NaiveDate>),
    SessionWeek,
    MoreSession,
    Profile(String),
    Recent(String, String),
    CompactScout(bool),
    Tick,
    Frame(Instant),
    English(bool),
    Streamer(bool),
    Accent(u8),
    Open(Win),
    Closed(Id),
    Quit,
    Navigate(Page),
    Input(Field, String),
    New,
    Edit,
    Save,
    ConfirmDelete,
    Favorite(String),
    Details(String),
    ToggleWatch(bool),
    AutoSync(bool),
    Sort(Sort),
    SyncAll,
    Scope(sync::Scope),
    SelectVisible(bool),
    SelectSync(String, bool),
    SyncSelected,
    PauseSync(bool),
    RetryFailed,
    CheckForm,
    CheckUpdates,
    OpenRelease,
    AutoPortal(bool),
    Remember(String, bool),
    ToggleLive(bool),
    ToggleCompanion(bool),
    ShowPassword(bool),
    Autofill(bool),
    SubmitLogin(bool),
    CancelFill,
    Shortcut,
    Pick(String),
    PickerPin(String),
    PickerFilter(String),
    PickerChampion(bool),
    PickerDays(u32),
    PickerMin(usize),
    PickerSubmit,
    PickerCaptured(Id, iced::keyboard::Key),
    BackToPicker,
    FinishPick,
    Copy(String, bool),
    SaveSettings,
    Portal,
    Validate,
    PasteKey,
    ClipboardKey(Option<String>),
    Import,
    Sync(String),
    Older(String),
    Filter(stats::Filter),
    Refresh,
    Demo(Option<usize>),
    Dismiss,
    Keypress(Id, iced::keyboard::Key),
    Noop,
}
// Messages may contain credentials, so never log their contents.
impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("UI event")
    }
}
enum ResultMsg {
    History(recent::Reply),
    Artwork(art::Asset, Option<iced::widget::image::Handle>),
    Filled(u64, autofill::Outcome),
    Synced(u64, String, Result<Box<Account>, String>),
    Release(Result<Option<String>, ()>),
    Key(u64, keys::Purpose, String, Result<(), String>),
    Live(u64, String, Result<Option<Live>, String>),
}
#[derive(Default)]
struct Preferences {
    key: String,
    path: String,
    poll: String,
    timeout: String,
    watch: bool,
    auto_sync: bool,
    open_portal: bool,
    companion: bool,
}
impl From<&Data> for Preferences {
    fn from(d: &Data) -> Self {
        Self {
            key: d.api_key.clone(),
            path: d.client_path.clone(),
            poll: d.poll_seconds.to_string(),
            timeout: d.sign_in_timeout().to_string(),
            watch: d.watch,
            auto_sync: d.auto_sync,
            open_portal: d.open_portal,
            companion: d.companion,
        }
    }
}
struct Desk {
    store: Store,
    data: Data,
    legacy: PathBuf,
    main: Option<Id>,
    picker: Option<Id>,
    picker_query: String,
    picker_champion: bool,
    picker_days: u32,
    picker_min: usize,
    picker_cursor: usize,
    companion: Option<Id>,
    page: Page,
    selected: String,
    draft: Account,
    prefs: Preferences,
    search: String,
    champion_query: String,
    reveal: bool,
    notice: Option<(String, bool, Instant)>,
    picked: String,
    events: Receiver<tray::Event>,
    tx: Sender<ResultMsg>,
    rx: Receiver<ResultMsg>,
    syncing: HashSet<String>,
    older: HashSet<String>,
    refresh_after_page: HashSet<String>,
    filter: stats::Filter,
    pending_sync: std::collections::VecDeque<String>,
    active_sync: Option<String>,
    report: sync::Report,
    sort: Sort,
    scope: sync::Scope,
    checked: HashSet<String>,
    sync_paused: bool,
    checking_updates: bool,
    available_update: Option<String>,
    validating: bool,
    key_denied: bool,
    keys: keys::Checks,
    resume_sync: HashSet<String>,
    launch_ready: Instant,
    filling: Option<autofill::Cancel>,
    checking_form: bool,
    form_result: Option<autofill::Outcome>,
    switch_until: Option<Instant>,
    fill_ticket: u64,
    fill_deadline: Instant,
    focus_profile: String,
    days: i64,
    session_day: Option<chrono::NaiveDate>,
    session_week: bool,
    session_limit: usize,
    recent_loading: Option<(String, String)>,
    compact_scout: bool,
    live: HashMap<String, Result<Option<Live>, String>>,
    polling: HashSet<String>,
    epoch: u64,
    next_poll: Instant,
    demo: Option<usize>,
    running: bool,
    next_watch: Instant,
    suppress_until: Instant,
    detected_path: Option<String>,
    animation: Instant,
    progress: f32,
    images: HashMap<art::Asset, iced::widget::image::Handle>,
    requested: HashSet<art::Asset>,
    artwork: Sender<art::Asset>,
}
fn directory(name: &str) -> Result<PathBuf, String> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("Windows did not provide {name}."))
}
fn start() -> Result<(), String> {
    let play = env::args_os().any(|a| a == "--play");
    let events = tray::start(play)?;
    let store = Store::open(&directory("LOCALAPPDATA")?.join(r"LeagueDesk\vault.sqlite"))?;
    let legacy =
        directory("APPDATA")?.join(r"com.nerua.lolaccountmanager\lol-account-manager.sqlite");
    let mut data = store.load()?;
    if data.region.is_empty() {
        data.region = "EUW1".to_string();
        data.watch = true;
    }
    if data.poll_seconds == 0 {
        data.poll_seconds = 90;
    }
    tray::set_french(!data.english);
    let mut desk = create_desk(store, legacy, data, events);
    desk.load_art();
    if desk.data.auto_sync && !desk.data.api_key.is_empty() {
        desk.enqueue_all();
    }
    let task = desk.open(if play { Win::Picker } else { Win::Main });
    iced::daemon(Desk::title, Desk::update, Desk::view)
        .theme(|_, _| iced::Theme::Dark)
        .default_font(Font::with_name("Segoe UI"))
        .subscription(Desk::subscription)
        .run_with(move || (desk, task))
        .map_err(|e| e.to_string())
}
fn create_desk(
    store: Store,
    legacy: PathBuf,
    mut data: Data,
    events: Receiver<tray::Event>,
) -> Desk {
    stats::seed(&mut data.accounts);
    data.accounts.iter_mut().for_each(progress::sample);
    let now = Instant::now();
    let (tx, rx) = mpsc::channel();
    Desk {
        store,
        artwork: if cfg!(test) {
            mpsc::channel().0
        } else {
            art::worker(tx.clone())
        },
        images: HashMap::new(),
        requested: HashSet::new(),
        animation: now,
        progress: 0.,
        legacy,
        main: None,
        picker: None,
        picker_query: String::new(),
        picker_champion: false,
        picker_days: 0,
        picker_min: 10,
        picker_cursor: 0,
        companion: None,
        page: Page::Home,
        selected: String::new(),
        draft: Account::default(),
        prefs: Preferences::from(&data),
        search: String::new(),
        champion_query: String::new(),
        reveal: false,
        notice: None,
        picked: String::new(),
        events,
        tx,
        rx,
        syncing: HashSet::new(),
        older: HashSet::new(),
        refresh_after_page: HashSet::new(),
        filter: stats::Filter::default(),
        pending_sync: Default::default(),
        active_sync: None,
        report: Default::default(),
        sort: Sort::Default,
        scope: Default::default(),
        checked: HashSet::new(),
        sync_paused: false,
        checking_updates: false,
        available_update: None,
        validating: false,
        key_denied: false,
        keys: keys::Checks::new(now),
        resume_sync: HashSet::new(),
        launch_ready: now,
        filling: None,
        checking_form: false,
        form_result: None,
        switch_until: None,
        fill_ticket: 0,
        fill_deadline: now,
        live: HashMap::new(),
        days: 30,
        session_day: None,
        session_week: false,
        session_limit: 12,
        focus_profile: String::new(),
        recent_loading: None,
        compact_scout: false,
        polling: HashSet::new(),
        epoch: 0,
        next_poll: now,
        demo: None,
        running: launcher::is_running(),
        next_watch: now,
        suppress_until: now,
        detected_path: launcher::discover(),
        data,
    }
}
fn main() {
    let result = start();
    clip::clear();
    tray::stop();
    if let Err(message) = result {
        if !message.is_empty() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
            let localized = lang::translate(&message);
            let message = if localized == message {
                message
            } else {
                format!("{localized}\n{message}")
            };
            let msg: Vec<u16> = message.encode_utf16().chain([0]).collect();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    msg.as_ptr(),
                    windows_sys::w!("League Desk"),
                    MB_ICONERROR,
                );
            }
        }
    }
}
impl Desk {
    fn l(&self, fr: &'static str, en: &'static str) -> &'static str {
        if self.data.english {
            en
        } else {
            fr
        }
    }
    fn tr(&self, message: &str) -> String {
        if self.data.english {
            message.to_owned()
        } else {
            lang::translate(message)
        }
    }
    fn load_art(&mut self) {
        let mut needed: HashSet<_> = self
            .data
            .accounts
            .iter()
            .flat_map(art::Asset::for_account)
            .chain(
                stats::champions(&self.data.accounts)
                    .into_iter()
                    .map(art::Asset::champion),
            )
            .collect();
        for game in self
            .live
            .values()
            .filter_map(|r| r.as_ref().ok()?.as_ref())
            .chain(self.demo.map(scout::demo).as_ref())
        {
            for p in game.teams.iter().flat_map(|t| &t.players) {
                needed.insert(art::Asset::champion(&p.champion));
                needed.extend(p.spells.iter().filter_map(|s| art::spell_asset(s)));
            }
        }
        self.images.retain(|asset, _| needed.contains(asset));
        self.requested.retain(|asset| needed.contains(asset));
        for asset in needed {
            if !self.images.contains_key(&asset) && self.requested.insert(asset.clone()) {
                let _ = self.artwork.send(asset);
            }
        }
    }
    fn animate(&mut self) {
        self.animation = Instant::now();
        self.progress = 0.;
    }
    fn title(&self, id: Id) -> String {
        self.tr(if self.picker == Some(id) {
            "Choose account · League Desk"
        } else if self.companion == Some(id) {
            "Live companion · League Desk"
        } else {
            "League Desk"
        })
    }
    fn subscription(&self) -> Subscription<Msg> {
        let animation = if self.progress < 1. {
            iced::time::every(Duration::from_millis(16)).map(Msg::Frame)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            animation,
            iced::time::every(Duration::from_millis(380)).map(|_| Msg::Tick),
            window::close_events().map(Msg::Closed),
            iced::event::listen_with(|e, status, id| {
                // TextInput consumes Escape and F2 while focused. Forward only
                // these picker commands. Captured digits must remain typed text.
                if status == iced::event::Status::Captured {
                    use iced::keyboard::{key::Named, Key};
                    if let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key: key @ Key::Named(Named::Escape | Named::F2),
                        ..
                    }) = e
                    {
                        return Some(Msg::PickerCaptured(id, key));
                    }
                    return None;
                }
                if status == iced::event::Status::Ignored {
                    if let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key, ..
                    }) = e
                    {
                        return Some(Msg::Keypress(id, key));
                    }
                }
                None
            }),
        ])
    }
    fn open(&mut self, win: Win) -> Task<Msg> {
        if win == Win::Main && self.main.is_none() {
            self.animate();
        }
        let (slot, size, min) = match win {
            Win::Main => (&mut self.main, (1120., 740.), (930., 550.)),
            Win::Picker => (&mut self.picker, (580., 748.), (516., 540.)),
            Win::Companion => (&mut self.companion, (560., 690.), (430., 360.)),
        };
        if let Some(id) = *slot {
            return Task::batch([window::minimize(id, false), window::gain_focus(id)]);
        }
        if win == Win::Picker {
            self.picker_query.clear();
            self.picker_champion = false;
            self.picker_cursor = 0;
            self.picked.clear();
        }
        let icon = window::icon::from_rgba(
            include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
            64,
            64,
        )
        .ok();
        let (id, task) = window::open(window::Settings {
            size: Size::new(size.0, size.1),
            min_size: Some(Size::new(min.0, min.1)),
            position: window::Position::Centered,
            icon,
            level: if win == Win::Main {
                window::Level::Normal
            } else {
                window::Level::AlwaysOnTop
            },
            ..Default::default()
        });
        *slot = Some(id);
        task.map(|_| Msg::Noop)
    }
    fn notify(&mut self, text: impl Into<String>, error: bool) {
        self.notice = Some((
            text.into(),
            error,
            Instant::now() + Duration::from_secs(if error { 15 } else { 6 }),
        ));
    }
    fn persist(&mut self, d: Data) -> bool {
        if let Err(e) = self.store.save(&d) {
            self.notify(e, true);
            return false;
        }
        self.data = d;
        true
    }
    fn go(&mut self, p: Page) {
        self.filling = None;
        self.reveal = false;
        self.switch_until = None;
        self.animate();
        self.page = p;
        self.notice = None;
        if p != Page::Edit {
            self.draft = Account::default();
        }
        if p == Page::Settings {
            self.prefs = Preferences::from(&self.data);
            self.form_result = None;
        }
    }
    fn account(&self, id: &str) -> Option<&Account> {
        self.data.accounts.iter().find(|a| a.id == id)
    }
    fn refresh(&mut self) {
        self.next_poll =
            Instant::now() + Duration::from_secs(self.data.poll_seconds.clamp(15, 300));
        if self.data.api_key.is_empty() || self.key_denied {
            return;
        }
        let mut list = Vec::new();
        for a in &self.data.accounts {
            if a.live_enabled && !a.puuid.is_empty() && self.polling.insert(a.id.clone()) {
                list.push(Account {
                    id: a.id.clone(),
                    puuid: a.puuid.clone(),
                    region: a.region.clone(),
                    ..Default::default()
                });
            }
        }
        if list.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        let key = self.data.api_key.clone();
        let epoch = self.epoch;
        std::thread::spawn(move || {
            for a in list {
                let r = riot::live(&key, &a);
                let denied = r.as_ref().is_err_and(|e| e == riot::DENIED);
                if tx.send(ResultMsg::Live(epoch, a.id, r)).is_err() || denied {
                    break;
                }
            }
        });
    }
    fn discard_jobs(&mut self, id: &str) {
        if self.active_sync.as_deref() == Some(id) {
            // Keep the worker slot occupied until the stale reply arrives.
            self.keys.generation += 1;
            riot::cancel_sync();
        }
        self.resume_sync.remove(id);
        self.older.remove(id);
        self.refresh_after_page.remove(id);
        self.syncing.remove(id);
        self.pending_sync.retain(|pending| pending != id);
        self.checked.remove(id);
        self.forget_report(id);
    }
    fn invalidate(&mut self) {
        self.epoch += 1;
        self.polling.clear();
        self.live.clear();
        self.recent_loading = None;
        self.next_poll = Instant::now();
    }
    fn tick(&mut self) -> Task<Msg> {
        let now = Instant::now();
        let mut tasks = vec![];
        if self.switch_until.is_some_and(|until| now >= until) {
            self.switch_until = None;
            self.picked.clear();
            self.notify(
                "The account switch expired. Select the profile again.",
                true,
            );
        }
        // Give the worker time to return the specific reason for a timeout.
        if self.filling.is_some() && now >= self.fill_deadline + Duration::from_secs(2) {
            self.filling = None;
            let message =
                "Sign-in timed out. Check that the Riot sign-in form is visible and try again.";
            if self.checking_form {
                self.form_result = Some(Err(message));
            }
            self.notify(message, true);
        }
        if self.notice.as_ref().is_some_and(|n| n.2 < now) {
            self.notice = None;
        }
        while let Ok(event) = self.events.try_recv() {
            match event {
                tray::Event::Open => tasks.push(self.open(Win::Main)),
                tray::Event::Play => tasks.push(self.open(Win::Picker)),
                tray::Event::Quit => return iced::exit(),
            }
        }
        if now >= self.next_watch && (self.data.watch || self.switch_until.is_some()) {
            self.next_watch = now + Duration::from_secs(2);
            let running = launcher::is_running();
            if self.data.watch
                && self.switch_until.is_none()
                && running
                && !self.running
                && now >= self.suppress_until
                && !self.data.accounts.is_empty()
            {
                tasks.push(self.open(Win::Picker));
            }
            self.running = running;
        }
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                ResultMsg::Release(result) => self.finish_update_check(result),
                ResultMsg::Artwork(asset, handle) => {
                    if self.requested.contains(&asset) {
                        if let Some(image) = handle {
                            self.images.insert(asset, image);
                        }
                    }
                }
                ResultMsg::Filled(ticket, outcome)
                    if self.filling.is_some() && ticket == self.fill_ticket =>
                {
                    self.filling = None;
                    if self.checking_form {
                        self.form_result = Some(outcome);
                    }
                    match outcome {
                        Ok(info) => {
                            self.notify(info, false);
                            if !self.checking_form {
                                if let Some(id) = self.picker {
                                    tasks.push(window::close(id));
                                }
                            }
                        }
                        Err(e) => self.notify(e, true),
                    }
                }
                ResultMsg::Key(ticket, purpose, key, result) => {
                    self.finish_key(ticket, purpose, key, result);
                }
                ResultMsg::Synced(generation, id, result) => {
                    self.active_sync = None;
                    if generation != self.keys.generation {
                        continue;
                    }
                    self.syncing.remove(&id);
                    let older = self.older.remove(&id);
                    if older && self.refresh_after_page.remove(&id) {
                        self.enqueue_sync(id.clone());
                    }
                    let mut d = self.data.clone();
                    if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                        match result {
                            Ok(new) if older => {
                                if identity(a) != identity(&new)
                                    || a.puuid.is_empty()
                                    || a.puuid != new.puuid
                                {
                                    continue;
                                }
                                // An old page augments the archive. Keep the recent
                                // 20 games, current rank, LP and latest sync timestamp.
                                let before = a.record.stats("", &stats::Filter::default()).games;
                                a.record.merge_sync(new.record);
                                let added = a
                                    .record
                                    .stats("", &stats::Filter::default())
                                    .games
                                    .saturating_sub(before);
                                let done = a.record.exhausted();
                                if self.persist(d) {
                                    self.load_art();
                                    let status = if done {
                                        self.l(
                                            "Fin de l’historique disponible.",
                                            "End of available history.",
                                        )
                                    } else {
                                        self.l("Historique enrichi.", "History updated.")
                                    };
                                    self.notify(
                                        format!(
                                            "{status} +{added} {}",
                                            self.l("partie(s)", "game(s)")
                                        ),
                                        false,
                                    );
                                }
                            }
                            Ok(new) if identity(a) == identity(&new) => {
                                let reassigned = !a.puuid.is_empty() && a.puuid != new.puuid;
                                if reassigned {
                                    a.record = Default::default();
                                    a.progress = Default::default();
                                }
                                a.record.merge_sync(new.record);
                                a.record.capture(&new.matches);
                                a.puuid = new.puuid;
                                a.icon_id = new.icon_id;
                                a.rank = new.rank;
                                a.lp = new.lp;
                                a.matches = new.matches;
                                a.last_sync = new.last_sync;
                                progress::sample(a);
                                let name = a.name.clone();
                                let saved = self.persist(d);
                                if saved && reassigned {
                                    self.forget_report(&id);
                                    self.invalidate();
                                }
                                self.finish_refresh(&id, saved, now);
                                if saved {
                                    self.load_art();
                                    if self.sync_status(&id) == sync::Status::Success {
                                        self.notify(format!("{name} synced."), false);
                                    }
                                    if self.syncing.is_empty() {
                                        self.next_poll = now;
                                    }
                                }
                            }
                            Ok(_) => {}
                            Err(e) if e == riot::DENIED => {
                                if older {
                                    self.older.insert(id.clone());
                                    if self.syncing.contains(&id) {
                                        self.refresh_after_page.insert(id.clone());
                                    }
                                }
                                self.resume_sync.insert(id);
                                self.deny_key();
                            }
                            Err(e) => {
                                if !older {
                                    self.finish_refresh(&id, false, now);
                                }
                                self.notify(e, true);
                            }
                        }
                    }
                }
                ResultMsg::History(reply) => self.finish_recent(reply),
                ResultMsg::Live(epoch, id, r) if epoch == self.epoch => {
                    self.polling.remove(&id);
                    if r.as_ref().is_err_and(|e| e == riot::DENIED) {
                        self.deny_key();
                        continue;
                    }
                    let was_live = matches!(self.live.get(&id), Some(Ok(Some(_))));
                    let now_live = matches!(&r, Ok(Some(_)));
                    if let Ok(Some(game)) = &r {
                        if self
                            .account(&id)
                            .is_some_and(|a| a.record.is_new(&game.champion))
                        {
                            let mut d = self.data.clone();
                            if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                                a.record.observe(&game.champion);
                                if self.persist(d) {
                                    self.load_art();
                                }
                            }
                        }
                    }
                    if let Ok(game) = &r {
                        self.observe_game(&id, game.as_ref());
                    }
                    self.live.insert(id.clone(), r);
                    if now_live {
                        self.demo = None;
                    }
                    if was_live || now_live {
                        self.load_art();
                    }
                    if !was_live && now_live && self.data.companion && self.companion.is_none() {
                        tasks.push(self.open(Win::Companion));
                    }
                }
                _ => {}
            }
        }
        if self.keys.due(now)
            && !self.validating
            && !self.key_denied
            && !self.data.api_key.is_empty()
        {
            self.check_key(self.data.api_key.clone(), keys::Purpose::Monitor);
        }
        self.dispatch_due(now);
        self.dispatch_sync();
        if now >= self.next_poll {
            self.refresh();
        }
        Task::batch(tasks)
    }

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Noop => {}
            Msg::Frame(now) => {
                self.progress =
                    (now.saturating_duration_since(self.animation).as_secs_f32() / 0.24).min(1.);
            }
            Msg::Streamer(enabled) => self.set_streamer(enabled),
            Msg::Copy(..) | Msg::ShowPassword(_) | Msg::Save if self.data.streamer => {}
            Msg::English(english) => {
                let mut d = self.data.clone();
                d.english = english;
                if self.persist(d) {
                    tray::set_french(!english);
                    self.animate();
                }
            }
            Msg::Accent(index) => self.draft.accent = index,
            Msg::Tick => return self.tick(),
            Msg::Quit => return iced::exit(),
            Msg::Dismiss => self.notice = None,
            Msg::Open(w) => return self.open(w),
            Msg::Closed(id) => {
                if self.main == Some(id) {
                    self.main = None;
                    self.go(Page::Home);
                    self.prefs = Preferences::from(&self.data);
                }
                if self.picker == Some(id) {
                    self.filling = None;
                    self.switch_until = None;
                    self.picker = None;
                    self.picked.clear();
                }
                if self.companion == Some(id) {
                    self.companion = None;
                    self.demo = None;
                }
            }
            Msg::PickerFilter(value) => return self.picker_filter(value),
            Msg::PickerChampion(v) => {
                self.picker_champion = v;
                return self.picker_filter(String::new());
            }
            Msg::PickerDays(v) => {
                self.picker_days = v;
                return self.picker_filter(self.picker_query.clone());
            }
            Msg::PickerMin(v) => {
                self.picker_min = v;
                return self.picker_filter(self.picker_query.clone());
            }
            Msg::PickerPin(id) => return self.picker_pin(id),
            Msg::PickerSubmit => {
                return self.picker_key(iced::keyboard::Key::Named(
                    iced::keyboard::key::Named::Enter,
                ))
            }
            Msg::PickerCaptured(id, key) => {
                if self.picker == Some(id) {
                    return self.picker_key(key);
                }
            }
            Msg::Keypress(id, key) => {
                use iced::keyboard::{key::Named, Key};
                if self.picker == Some(id) {
                    return self.picker_key(key);
                }
                if self.main == Some(id) && key == Key::Named(Named::Escape) {
                    self.go(Page::Home);
                }
                if self.main == Some(id) && key == Key::Named(Named::Tab) {
                    return iced::widget::focus_next();
                }
            }
            Msg::Navigate(page) => {
                self.go(page);
                if let Some(id) = self.picker {
                    return Task::batch([window::close(id), self.open(Win::Main)]);
                }
                return self.open(Win::Main);
            }
            Msg::Input(f, v) => match f {
                Field::User => self.draft.username = v,
                Field::Password => self.draft.password = v,
                Field::Label => self.draft.label = v,
                Field::Name => self.draft.name = v,
                Field::Tag => self.draft.tag = v,
                Field::Region => self.draft.region = v,
                Field::Key => {
                    if self
                        .keys
                        .pending
                        .is_some_and(|p| p != keys::Purpose::Monitor)
                    {
                        self.cancel_check();
                    }
                    self.prefs.key = v;
                }
                Field::Path | Field::Timeout => {
                    // A check applies only to the settings used to run it.
                    if self.checking_form {
                        self.filling = None;
                    }
                    self.form_result = None;
                    if matches!(f, Field::Path) {
                        self.prefs.path = v;
                    } else {
                        self.prefs.timeout = v;
                    }
                }
                Field::Poll => self.prefs.poll = v,
                Field::Search => self.search = v,
                Field::Champion => self.champion_query = v,
            },
            Msg::New => {
                self.go(Page::Edit);
                self.draft = Account {
                    region: self.data.region.clone(),
                    live_enabled: true,
                    ..Default::default()
                };
                if let Some(id) = self.picker {
                    return Task::batch([window::close(id), self.open(Win::Main)]);
                }
            }
            Msg::Edit => {
                if let Some(a) = self.account(&self.selected).cloned() {
                    self.draft = a;
                    self.go(Page::Edit);
                }
            }
            Msg::Save => {
                let mut d = self.data.clone();
                match upsert(&mut d, self.draft.clone()) {
                    Ok(id) => {
                        let changed = self
                            .account(&id)
                            .zip(d.accounts.iter().find(|a| a.id == id))
                            .is_some_and(|(old, new)| identity(old) != identity(new));
                        if self.persist(d) {
                            self.load_art();
                            if changed {
                                self.discard_jobs(&id);
                            } else if !self.draft.live_enabled {
                                self.forget_game(&id);
                            }
                            self.selected = id;
                            self.search.clear();
                            self.go(Page::Details);
                            self.invalidate();
                            self.notify("Saved to your Windows vault.", false);
                        }
                    }
                    Err(e) => self.notify(e, true),
                }
            }
            Msg::ConfirmDelete => {
                if self.page != Page::Delete {
                    return Task::none();
                }
                let mut d = self.data.clone();
                d.accounts.retain(|a| a.id != self.selected);
                if d.last_id == self.selected {
                    d.last_id.clear();
                }
                if d.remembered_id == self.selected {
                    d.remembered_id.clear();
                }
                if self.persist(d) {
                    self.load_art();
                    self.discard_jobs(&self.selected.clone());
                    self.go(Page::Home);
                    self.invalidate();
                    self.notify("Account removed from this device.", false);
                }
            }
            Msg::Details(id) => {
                self.selected = id;
                self.go(Page::Details);
            }
            Msg::Favorite(id) => {
                let mut d = self.data.clone();
                if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                    a.favorite = !a.favorite;
                    self.persist(d);
                }
            }
            Msg::ToggleWatch(v) => self.prefs.watch = v,
            Msg::AutoSync(v) => self.prefs.auto_sync = v,
            Msg::Sort(order) => self.sort = order,
            Msg::SyncAll => self.enqueue_all(),
            Msg::Scope(scope) => self.scope = scope,
            Msg::PauseSync(paused) => self.sync_paused = paused,
            Msg::SelectVisible(v) => self.select_visible(v),
            Msg::SelectSync(id, v) => {
                if v && self.account(&id).is_some() {
                    self.checked.insert(id);
                } else {
                    self.checked.remove(&id);
                }
            }
            Msg::SyncSelected => self.sync_selected(),
            Msg::RetryFailed => self.retry_failed(),
            Msg::CheckForm if self.page == Page::Settings && self.filling.is_none() => {
                self.check_form()
            }
            Msg::CheckForm => {}
            Msg::CheckUpdates => self.check_updates(),
            Msg::OpenRelease => self.open_release(),
            Msg::AutoPortal(v) => self.prefs.open_portal = v,
            Msg::Remember(id, enabled) => {
                if self.account(&id).is_some() {
                    self.filling = None;
                    let mut d = self.data.clone();
                    if enabled {
                        if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                            a.autofill = false;
                            a.submit_login = false;
                        }
                    }
                    d.remembered_id = if enabled { id } else { String::new() };
                    if self.persist(d) {
                        self.notify(
                            if enabled {
                                "Quick launch enabled. Check the active Riot ID before playing."
                            } else {
                                "Quick launch disabled."
                            },
                            false,
                        );
                    }
                }
            }
            Msg::ToggleLive(v) => self.draft.live_enabled = v,
            Msg::ToggleCompanion(v) => self.prefs.companion = v,
            Msg::ShowPassword(v) => self.reveal = v,
            Msg::Autofill(v) => {
                self.draft.autofill = v;
                if !v {
                    self.draft.submit_login = false;
                }
            }
            Msg::SubmitLogin(v) => self.draft.submit_login = v && self.draft.autofill,
            Msg::Shortcut => match shortcut::create() {
                Ok(_) => self.notify("Desktop shortcut created.", false),
                Err(e) => self.notify(e, true),
            },
            Msg::CancelFill => {
                self.filling = None;
                self.notify("Autofill cancelled.", false);
            }
            Msg::Copy(id, pw) => {
                if let Some(a) = self.account(&id) {
                    match clip::copy(if pw { &a.password } else { &a.username }) {
                        Ok(()) => self.notify("Copied. Clipboard clears in 30 seconds.", false),
                        Err(e) => self.notify(e, true),
                    }
                }
            }
            Msg::BackToPicker => {
                self.switch_until = None;
                self.filling = None;
                self.picked.clear();
                self.notice = None;
                if let Some(id) = self.picker {
                    return window::change_level(id, window::Level::AlwaysOnTop);
                }
            }
            Msg::Pick(id) => {
                let now = Instant::now();
                if self.filling.is_some() || self.account(&id).is_none() || now < self.launch_ready
                {
                    return Task::none();
                }
                let route = session::route(&self.data.remembered_id, &id);
                let running = launcher::is_running();
                let filling = self.account(&id).is_some_and(|a| a.autofill);
                if running && (route == session::Route::Switch || filling) {
                    // Hold only the local profile ID. Observing process exit never starts sign-in.
                    let open = self.open(Win::Picker);
                    self.running = true;
                    self.picked = id;
                    self.switch_until = Some(now + Duration::from_secs(90));
                    self.notice = None;
                    return open;
                }
                if let Err(e) = session::launch(running, &self.data.client_path) {
                    self.notify(e, true);
                    return Task::none();
                }
                self.switch_until = None;
                self.launch_ready = now + Duration::from_secs(3);
                if !running {
                    self.suppress_until = now + Duration::from_secs(180);
                }
                let mut d = self.data.clone();
                d.last_id = id.clone();
                if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                    a.last_played = chrono::Utc::now().to_rfc3339();
                }
                if !self.persist(d) {
                    return Task::none();
                }
                if route == session::Route::Resume {
                    self.notify(session::hint(route), false);
                    return self.picker.map(window::close).unwrap_or_else(Task::none);
                }
                if filling {
                    self.begin_fill(&id);
                    return self
                        .picker
                        .map(|id| window::change_level(id, window::Level::Normal))
                        .unwrap_or_else(Task::none);
                }
                let task = if self.picker.is_none() {
                    self.open(Win::Picker)
                } else {
                    Task::none()
                };
                self.picked = id;
                self.notice = None;
                return task;
            }
            Msg::FinishPick => {
                self.filling = None;
                if let Some(id) = self.picker {
                    launcher::focus_client();
                    return window::close(id);
                }
            }
            Msg::SaveSettings => {
                let Ok(poll @ 15..=300) = self.prefs.poll.trim().parse::<u64>() else {
                    self.notify("Enter a polling interval between 15 and 300 seconds.", true);
                    return Task::none();
                };
                let mut d = self.data.clone();
                let Ok(timeout @ 10..=60) = self.prefs.timeout.trim().parse::<u64>() else {
                    self.notify("Choose a sign-in timeout between 10 and 60 seconds.", true);
                    return Task::none();
                };
                d.sign_in_seconds = timeout;
                d.poll_seconds = poll;
                d.watch = self.prefs.watch;
                d.auto_sync = self.prefs.auto_sync;
                d.companion = self.prefs.companion;
                d.open_portal = self.prefs.open_portal;
                // Saving visible preferences must not apply hidden drafts.
                let candidate = if d.streamer {
                    d.api_key.clone()
                } else {
                    d.client_path = self.prefs.path.trim().into();
                    self.prefs.key.trim().to_owned()
                };
                let changed = candidate != d.api_key;
                if candidate.is_empty() {
                    d.api_key.clear();
                }
                if self.persist(d) {
                    self.cancel_check();
                    self.invalidate();
                    if changed && candidate.is_empty() {
                        self.key_changed();
                        self.resume_sync.clear();
                        self.report = Default::default();
                        self.older.clear();
                        self.refresh_after_page.clear();
                        self.notify("Key removed. Sync paused.", false);
                    } else if changed || self.key_denied {
                        self.check_key(candidate, keys::Purpose::Replace);
                    } else {
                        self.notify("Settings saved.", false);
                    }
                }
            }
            Msg::Portal => {
                if let Err(e) = launcher::portal() {
                    self.notify(e, true)
                }
            }
            Msg::Validate => {
                let key = if self.data.streamer {
                    &self.data.api_key
                } else {
                    &self.prefs.key
                };
                self.check_key(key.trim().to_owned(), keys::Purpose::Preview);
            }
            Msg::PasteKey => return iced::clipboard::read().map(Msg::ClipboardKey),
            Msg::ClipboardKey(value) => {
                if self.page != Page::Settings {
                    return Task::none();
                }
                match value
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| keys::looks_like_key(s))
                {
                    Some(key) => {
                        self.prefs.key = key.to_owned();
                        self.check_key(key.to_owned(), keys::Purpose::Replace);
                    }
                    None => {
                        self.notify("Copy a Riot API key from the developer portal first.", true)
                    }
                }
            }
            Msg::Import => {
                if self.page != Page::Import || !self.data.accounts.is_empty() {
                    return Task::none();
                }
                match self.store.import_legacy(&self.legacy) {
                    Ok(mut old) => {
                        stats::seed(&mut old.accounts);
                        old.accounts.iter_mut().for_each(progress::sample);
                        old.watch = self.data.watch;
                        old.auto_sync = self.data.auto_sync;
                        old.english = self.data.english;
                        old.streamer = self.data.streamer;
                        old.sign_in_seconds = self.data.sign_in_seconds;
                        old.client_path = self.data.client_path.clone();
                        if !self.data.api_key.is_empty() {
                            old.api_key = self.data.api_key.clone();
                        }
                        if self.persist(old) {
                            self.cancel_check();
                            self.key_changed();
                            self.go(Page::Home);
                            self.invalidate();
                            self.prefs = Preferences::from(&self.data);
                            self.load_art();
                            self.notify("Imported. The original database is unchanged.", false);
                        }
                    }
                    Err(e) => self.notify(e, true),
                }
            }
            Msg::Sync(id) => self.enqueue_sync(id),
            Msg::Older(id) => self.enqueue_older(id),
            Msg::Filter(filter) => self.filter = filter,
            Msg::Demo(mode) => {
                self.demo = mode;
                self.load_art();
            }
            Msg::CompactScout(v) => self.compact_scout = v,
            Msg::Recent(id, name) => self.fetch_recent(id, name),
            Msg::Period(days) => self.days = days,
            Msg::Session(day) => {
                self.session_day = day;
                self.session_week = false;
                self.session_limit = 12;
            }
            Msg::SessionWeek => {
                self.session_day = None;
                self.session_week = true;
                self.session_limit = 12;
            }
            Msg::MoreSession => self.session_limit = self.session_limit.saturating_add(12),
            Msg::Profile(id) => self.focus_profile = id,
            Msg::Goal(id, goal) => {
                let mut d = self.data.clone();
                if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
                    if goal.is_empty() || stats::DIVISIONS.contains(&goal.as_str()) {
                        a.progress.goal = goal;
                        self.persist(d);
                    }
                }
            }
            Msg::Refresh => self.refresh(),
        }
        Task::none()
    }
}
fn identity(a: &Account) -> (String, String, String) {
    (
        a.name.trim().to_lowercase(),
        a.tag.trim().to_lowercase(),
        a.region.to_ascii_uppercase(),
    )
}
fn upsert(d: &mut Data, mut input: Account) -> Result<String, String> {
    input.name = input.name.trim().into();
    input.tag = input.tag.trim().trim_start_matches('#').into();
    input.label = input.label.trim().into();
    input.username = input.username.trim().into();
    if input.name.is_empty()
        || input.tag.is_empty()
        || input.name.contains('#')
        || input.tag.contains('#')
    {
        return Err("Enter a game name and tag in separate fields.".into());
    }
    if !REGIONS.contains(&input.region.as_str()) {
        return Err("Select a supported region.".into());
    }
    if d.accounts
        .iter()
        .any(|a| a.id != input.id && identity(a) == identity(&input))
    {
        return Err("That Riot ID is already saved in this region.".into());
    }
    if input.id.is_empty() {
        input.id = uuid::Uuid::new_v4().to_string();
    }
    let id = input.id.clone();
    if input.autofill {
        if input.username.is_empty()
            || input.password.is_empty()
            || input.username.contains('\0')
            || input.password.contains('\0')
        {
            return Err("Enter the login username and password or switch off autofill.".into());
        }
        if d.remembered_id == id {
            d.remembered_id.clear();
        }
    } else {
        input.submit_login = false;
    }
    if let Some(a) = d.accounts.iter_mut().find(|a| a.id == id) {
        if (identity(a) != identity(&input) || a.username != input.username)
            && d.remembered_id == id
        {
            d.remembered_id.clear();
        }
        if identity(a) != identity(&input) {
            input.icon_id = None;
            input.record = Default::default();
            input.progress = Default::default();
            input.puuid.clear();
            input.rank.clear();
            input.lp = 0;
            input.last_sync.clear();
            input.last_played.clear();
            if d.last_id == id {
                d.last_id.clear();
            }
            input.matches.clear();
        } else {
            input.record = a.record.clone();
            input.progress = a.progress.clone();
            input.icon_id = a.icon_id;
            input.puuid = a.puuid.clone();
            input.rank = a.rank.clone();
            input.lp = a.lp;
            input.last_sync = a.last_sync.clone();
            input.last_played = a.last_played.clone();
            input.matches = a.matches.clone();
        }
        input.favorite = a.favorite;
        *a = input;
    } else {
        d.accounts.push(input);
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Account {
        Account {
            name: " Hello ".into(),
            tag: "#EUW".into(),
            region: "EUW1".into(),
            ..Default::default()
        }
    }
    #[test]
    fn imported_profiles_do_not_arm_sign_in() {
        let a: Account =
            serde_json::from_str(r#"{"username":"fixture","password":"fixture"}"#).unwrap();
        assert!(!a.autofill && !a.submit_login);
    }
    #[test]
    fn form_requires_credentials_and_explicit_submit() {
        let mut d = Data::default();
        let mut a = profile();
        a.autofill = true;
        assert!(upsert(&mut d, a.clone()).is_err());
        a.username = "fixture".into();
        a.password = "fixture".into();
        let id = upsert(&mut d, a).unwrap();
        assert!(!d.accounts[0].submit_login);
        let mut a = d.accounts[0].clone();
        d.remembered_id = id;
        a.submit_login = true;
        upsert(&mut d, a.clone()).unwrap();
        assert!(d.remembered_id.is_empty() && d.accounts[0].submit_login);
        a.autofill = false;
        upsert(&mut d, a).unwrap();
        assert!(!d.accounts[0].submit_login);
    }
    #[test]
    fn duplicate_ignores_case_and_whitespace() {
        let mut d = Data::default();
        upsert(&mut d, profile()).unwrap();
        let mut a = profile();
        a.name = "hello".into();
        assert!(upsert(&mut d, a.clone()).is_err());
        a.region = "NA1".into();
        upsert(&mut d, a).unwrap();
        assert_eq!(d.accounts.len(), 2);
    }
    #[test]
    fn identity_change_drops_only_stale_stats() {
        let mut d = Data::default();
        upsert(&mut d, profile()).unwrap();
        let mut a = d.accounts[0].clone();
        d.accounts[0].puuid = "old".into();
        d.accounts[0].record.observe("Evelynn");
        d.accounts[0].favorite = true;
        d.remembered_id = a.id.clone();
        a.label = "Second".into();
        upsert(&mut d, a.clone()).unwrap();
        assert_eq!(d.accounts[0].puuid, "old");
        assert!(d.accounts[0].record.played("eve"));
        assert_eq!(d.remembered_id, a.id);
        a.tag = "NEW".into();
        upsert(&mut d, a).unwrap();
        assert!(d.accounts[0].puuid.is_empty() && d.accounts[0].favorite);
        assert!(!d.accounts[0].record.played("eve"));
        assert!(d.remembered_id.is_empty());
    }
    #[test]
    fn existing_vault_never_opts_in_implicitly() {
        let data: Data = serde_json::from_str(r#"{"last_id":"a","region":"EUW1"}"#).unwrap();
        assert!(data.remembered_id.is_empty() && !data.open_portal);
    }
}
