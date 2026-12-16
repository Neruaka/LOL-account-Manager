use super::*;
use iced::{
    font::Weight,
    widget::{
        button, checkbox, column, container, horizontal_space, pick_list, row, scrollable, text,
        text_input, vertical_space, Column,
    },
    Alignment::Center,
    Border, Color, Element,
    Length::{Fill, FillPortion},
    Theme,
};

type El<'a> = Element<'a, Msg>;
const BASE: u32 = 0x0C111B;
const PANEL: u32 = 0x141D2B;
const TOP: u32 = 0x101824;
const BORDER: u32 = 0x263344;
const HI: u32 = 0xEAF1FC;
const SOFT: u32 = 0x9BAEC6;
const MINT: u32 = 0x69E6BE;
const SEA: u32 = 0x163833;
const BLUE: u32 = 0x87B8FF;
const ROSE: u32 = 0xFF98A7;
const GOLD: u32 = 0xF5CC82;
fn col(n: u32) -> Color {
    Color::from_rgb8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
fn edge(c: u32, r: f32) -> Border {
    Border {
        color: col(c),
        width: 1.,
        radius: r.into(),
    }
}
fn surface(bg: u32, b: u32, r: f32) -> container::Style {
    container::Style {
        background: Some(col(bg).into()),
        border: edge(b, r),
        text_color: Some(col(HI)),
        ..Default::default()
    }
}
fn label<'a>(s: impl Into<String>, size: u16, c: u32, bold: bool) -> El<'a> {
    text(s.into())
        .font(Font {
            weight: if bold {
                Weight::Semibold
            } else {
                Weight::Normal
            },
            ..Font::with_name("Segoe UI")
        })
        .size(size)
        .color(col(c))
        .into()
}
fn h<'a>(s: impl Into<String>, size: u16) -> El<'a> {
    label(s, size, HI, true)
}
fn sub<'a>(s: impl Into<String>) -> El<'a> {
    label(s, 14, SOFT, false)
}
fn glyph<'a>(s: &'static str, size: u16, c: u32) -> El<'a> {
    text(s)
        .size(size)
        .font(Font::with_name("Segoe MDL2 Assets"))
        .color(col(c))
        .into()
}
fn brand<'a>() -> El<'a> {
    row![glyph("\u{E9D2}", 24, MINT), h("League Desk", 20)]
        .spacing(10)
        .align_y(Center)
        .into()
}
fn style(kind: u8) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, state| {
        let hot = matches!(state, button::Status::Hovered | button::Status::Pressed);
        let (bg, fg, b) = match kind {
            1 => (if hot { 0x91F4D6 } else { MINT }, 0x0D2925, MINT),
            2 => (if hot { 0x552B38 } else { 0x381E2A }, ROSE, 0x60303F),
            3 => (
                if hot { BORDER } else { TOP },
                if hot { HI } else { SOFT },
                if hot { BORDER } else { TOP },
            ),
            4 => (
                if hot { 0x213247 } else { PANEL },
                HI,
                if hot { MINT } else { BORDER },
            ),
            5 => (SEA, MINT, SEA),
            _ => (
                if hot { 0x2C3B50 } else { 0x1C2839 },
                HI,
                if hot { 0x435A75 } else { 0x304157 },
            ),
        };
        button::Style {
            background: Some(col(bg).into()),
            text_color: col(fg),
            border: edge(b, 9.),
            ..Default::default()
        }
    }
}
fn action<'a>(s: impl Into<String>, m: Msg, k: u8) -> El<'a> {
    button(text(s.into()).size(14).font(Font {
        weight: Weight::Semibold,
        ..Font::with_name("Segoe UI")
    }))
    .padding([10, 16])
    .style(style(k))
    .on_press(m)
    .into()
}
fn tile<'a>(content: impl Into<El<'a>>) -> El<'a> {
    container(content)
        .width(Fill)
        .padding(20)
        .style(|_| surface(PANEL, BORDER, 14.))
        .into()
}
fn chip<'a>(s: impl Into<String>, fg: u32, bg: u32) -> El<'a> {
    container(label(s, 12, fg, true))
        .padding([5, 10])
        .style(move |_| surface(bg, bg, 7.))
        .into()
}
fn input<'a>(title: &str, placeholder: &str, value: &str, field: Field, hidden: bool) -> El<'a> {
    column![
        label(title, 14, HI, true),
        text_input(placeholder, value)
            .secure(hidden)
            .on_input(move |s| Msg::Input(field, s))
            .padding(11)
            .size(15)
            .style(|theme, s| {
                let mut base = text_input::default(theme, s);
                base.background = col(BASE).into();
                base.value = col(HI);
                base.placeholder = col(0x788BA4);
                base.border = edge(
                    if s == text_input::Status::Focused {
                        MINT
                    } else {
                        BORDER
                    },
                    8.,
                );
                base
            })
    ]
    .spacing(7)
    .width(Fill)
    .into()
}
fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.into()
    }
}
fn title(a: &Account) -> String {
    short(
        if a.label.is_empty() {
            &a.name
        } else {
            &a.label
        },
        22,
    )
}
fn riot_id(a: &Account) -> String {
    format!(
        "{}#{}   ·   {}",
        short(&a.name, 18),
        short(&a.tag, 7),
        a.region
    )
}
fn rank(a: &Account) -> String {
    if a.rank.is_empty() {
        "Not synced".into()
    } else if a.rank.eq_ignore_ascii_case("unranked") {
        "Unranked".into()
    } else {
        format!("{}   ·   {} LP", a.rank, a.lp)
    }
}
fn avatar<'a>(a: &Account) -> El<'a> {
    let (fg, bg) = match a.name.bytes().fold(0usize, |x, b| x + b as usize) % 4 {
        0 => (MINT, SEA),
        1 => (BLUE, 0x20324D),
        2 => (0xCCB5FF, 0x32284A),
        _ => (GOLD, 0x3B3225),
    };
    container(label(
        title(a).chars().take(2).collect::<String>().to_uppercase(),
        17,
        fg,
        true,
    ))
    .center_x(48)
    .center_y(48)
    .style(move |_| surface(bg, bg, 14.))
    .into()
}
fn seconds_left(deadline: Instant) -> u64 {
    deadline
        .saturating_duration_since(Instant::now())
        .as_secs_f32()
        .ceil() as u64
}
fn date(s: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%d %b  %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| "No sync yet".into())
}
fn stats(a: &Account) -> String {
    let games = a.matches.iter().take(20).count();
    let wins = a.matches.iter().take(20).filter(|m| m.win).count();
    if games == 0 {
        "No matches".into()
    } else {
        format!(
            "{wins} W   {} L     {}%",
            games - wins,
            (100 * wins + games / 2) / games
        )
    }
}
impl Desk {
    pub fn view(&self, id: Id) -> El<'_> {
        let mut body = column![].width(Fill).height(Fill);
        let main = self.main == Some(id);
        if main {
            let nav = row![
                brand(),
                horizontal_space(),
                action(
                    "Accounts",
                    Msg::Navigate(Page::Home),
                    if self.page != Page::Settings { 5 } else { 3 }
                ),
                action("Companion", Msg::Open(Win::Companion), 3),
                action(
                    "Settings",
                    Msg::Navigate(Page::Settings),
                    if self.page == Page::Settings { 5 } else { 3 }
                ),
                action("Play League", Msg::Open(Win::Picker), 1)
            ]
            .align_y(Center)
            .spacing(10);
            body = body.push(
                container(nav)
                    .padding([17, 32])
                    .style(|_| surface(TOP, TOP, 0.)),
            );
        }
        if self.filling.is_some() && (main || self.picker == Some(id)) {
            let profile = self.account(&self.picked).map(riot_id).unwrap_or_default();
            body = body.push(
                container(
                    row![
                        container(
                            column![
                                label(format!("Autofill  ·  {profile}"), 15, MINT, true),
                                sub(format!(
                                    "Bring the Riot sign-in form to the front · {} s",
                                    seconds_left(self.fill_deadline)
                                ))
                            ]
                            .spacing(3)
                        )
                        .width(Fill),
                        action("Cancel", Msg::CancelFill, 0)
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .padding([14, 18])
                .width(Fill)
                .style(|_| surface(SEA, SEA, 0.)),
            );
        }
        let content = if main {
            match self.page {
                Page::Home => self.home(),
                Page::Settings => self.settings(),
                Page::Details => self.details(),
                Page::Edit => self.editor(),
                Page::Import => self.confirm(true),
                Page::Delete => self.confirm(false),
            }
        } else if self.companion == Some(id) {
            self.companion_view()
        } else {
            self.picker_view()
        };
        body = body.push(
            scrollable(
                container(content)
                    .padding(if main { [24, 32] } else { [22, 22] })
                    .width(Fill),
            )
            .height(Fill),
        );
        if let Some((note, bad, _)) = &self.notice {
            let (bg, fg) = if *bad { (0x3B202D, ROSE) } else { (SEA, MINT) };
            body = body.push(
                container(
                    row![
                        container(label(note, 14, fg, true)).width(Fill),
                        button(glyph("\u{E711}", 14, fg))
                            .style(button::text)
                            .on_press(Msg::Dismiss)
                    ]
                    .align_y(Center)
                    .spacing(8),
                )
                .padding([10, 20])
                .width(Fill)
                .style(move |_| surface(bg, bg, 0.)),
            );
        }
        if main {
            let key = if self.data.api_key.is_empty() {
                "API key missing"
            } else if self.key_denied {
                "API access denied"
            } else if self.keys.accepted {
                "API key verified"
            } else {
                "API key saved"
            };
            let foot = row![
                glyph("\u{E72E}", 14, MINT),
                sub("Windows vault"),
                sub("  /  "),
                sub(key),
                horizontal_space(),
                sub("Closing keeps League Desk in the tray"),
                action("Quit", Msg::Quit, 3)
            ]
            .spacing(8)
            .align_y(Center);
            body = body.push(
                container(foot)
                    .padding([4, 32])
                    .style(|_| surface(TOP, TOP, 0.)),
            );
        }
        container(body).style(|_| surface(BASE, BASE, 0.)).into()
    }
    fn status(&self, a: &Account) -> El<'static> {
        if self.syncing.contains(&a.id) {
            return chip("Syncing…", BLUE, 0x20324D);
        }
        if self.key_denied && a.live_enabled {
            return chip("No access", ROSE, 0x3B202D);
        }
        if !a.live_enabled {
            return chip("Paused", SOFT, BORDER);
        }
        match self.live.get(&a.id) {
            Some(Ok(Some(_))) => chip("In game", MINT, SEA),
            Some(Ok(None)) => chip("Idle", SOFT, BORDER),
            Some(Err(_)) => chip("Unknown", GOLD, 0x3B3225),
            None => chip(
                if self.polling.contains(&a.id) {
                    "Checking"
                } else {
                    "Offline"
                },
                SOFT,
                BORDER,
            ),
        }
    }
    fn home(&self) -> El<'_> {
        let count = self.data.accounts.len();
        let mut head = row![
            h("Accounts", 30),
            chip(count.to_string(), BLUE, 0x20324D),
            horizontal_space()
        ]
        .align_y(Center)
        .spacing(14);
        if count > 0 {
            head = head.push(
                text_input("Search accounts", &self.search)
                    .on_input(|s| Msg::Input(Field::Search, s))
                    .padding(10)
                    .size(14)
                    .width(206),
            );
            head = head.push(action("+   Add account", Msg::New, 1));
        }
        let mut list = column![head].spacing(16);
        if self.key_denied {
            list = list.push(tile(
                row![
                    column![
                        label("Riot denied API access", 16, GOLD, true),
                        sub("Check permissions or replace your key to resume sync.")
                    ]
                    .spacing(4),
                    horizontal_space(),
                    action("Manage key", Msg::Navigate(Page::Settings), 1)
                ]
                .spacing(10)
                .align_y(Center),
            ));
        }
        if count == 0 {
            let mut buttons = row![action("+   Add account", Msg::New, 1)].spacing(12);
            if self.legacy.is_file() {
                buttons = buttons.push(action(
                    "Import previous accounts",
                    Msg::Navigate(Page::Import),
                    0,
                ));
            }
            let empty = column![
                container(glyph("\u{E716}", 38, MINT))
                    .center_x(80)
                    .center_y(80)
                    .style(|_| surface(SEA, SEA, 26.)),
                h("Add your first League account", 25),
                sub(
                    "Start with a Riot ID and region. Sign-in details and API access are optional."
                ),
                vertical_space().height(4),
                buttons
            ]
            .align_x(Center)
            .spacing(14);
            list = list.push(
                container(empty)
                    .center_x(Fill)
                    .center_y(302)
                    .style(|_| surface(PANEL, BORDER, 18.)),
            );
            let card = |symbol, heading, info| {
                container(column![glyph(symbol, 22, BLUE), h(heading, 16), sub(info)].spacing(8))
                    .width(FillPortion(1))
                    .padding(16)
            };
            list = list.push(
                row![
                    card(
                        "\u{E768}",
                        "Choose before launch",
                        "Use Play League to pick a profile and open Riot Client."
                    ),
                    card(
                        "\u{E895}",
                        "Track matches",
                        "Add a key in Settings for Solo Queue rank and match history."
                    ),
                    card(
                        "\u{E72E}",
                        "Keep it local",
                        "Windows protects your vault on this PC."
                    )
                ]
                .spacing(12),
            );
        } else {
            let query = self.search.trim().to_lowercase();
            let mut shown = 0;
            for a in self.sorted() {
                if !format!("{} {}", a.label, riot_id(a))
                    .to_lowercase()
                    .contains(&query)
                {
                    continue;
                }
                shown += 1;
                let id = &a.id;
                let name = column![h(title(a), 18), sub(riot_id(a))]
                    .spacing(4)
                    .width(FillPortion(4));
                let recent = column![
                    label("LAST 20", 11, SOFT, true),
                    label(stats(a), 14, HI, true)
                ]
                .spacing(6)
                .width(FillPortion(3));
                let rating = column![
                    label("SOLO QUEUE", 11, SOFT, true),
                    label(rank(a), 14, BLUE, true)
                ]
                .spacing(6)
                .width(FillPortion(3));
                let star = button(glyph(
                    if a.favorite { "\u{E735}" } else { "\u{E734}" },
                    18,
                    if a.favorite { GOLD } else { SOFT },
                ))
                .style(button::text)
                .on_press(Msg::Favorite(id.clone()));
                let line = row![
                    star,
                    avatar(a),
                    name,
                    rating,
                    recent,
                    self.status(a),
                    action("View", Msg::Details(id.clone()), 0),
                    action(
                        if a.submit_login {
                            "Sign in"
                        } else if a.autofill {
                            "Fill"
                        } else {
                            "Play"
                        },
                        Msg::Pick(id.clone()),
                        1
                    )
                ]
                .align_y(Center)
                .spacing(13);
                list = list.push(tile(line));
            }
            if shown == 0 {
                list = list.push(sub("No accounts match your search."));
            }
            if self.data.api_key.is_empty() {
                list = list.push(
                    row![
                        sub("Add a Riot API key to sync ranks and match history."),
                        horizontal_space(),
                        action("Open settings", Msg::Navigate(Page::Settings), 0)
                    ]
                    .align_y(Center),
                );
            }
        }
        list.into()
    }

    fn editor(&self) -> El<'_> {
        let a = &self.draft;
        let new = a.id.is_empty();
        let cancel = Msg::Navigate(if new { Page::Home } else { Page::Details });
        let region = column![
            label("Server", 14, HI, true),
            pick_list(REGIONS, Some(a.region.as_str()), |v| Msg::Input(
                Field::Region,
                v.to_string()
            ))
            .padding(11)
            .text_size(15)
            .width(138)
        ]
        .spacing(7);
        let info = column![
            row![
                input("Game name", "Riot ID before #", &a.name, Field::Name, false),
                input("Tag", "EUW", &a.tag, Field::Tag, false),
                region
            ]
            .spacing(16),
            input(
                "Account label  ·  optional",
                "Main, practice, jungle…",
                &a.label,
                Field::Label,
                false
            ),
            checkbox("Check live game status", a.live_enabled)
                .on_toggle(Msg::ToggleLive)
                .size(18)
                .text_size(14)
        ]
        .spacing(15);
        let mut credentials=column![
            h("Sign-in details  ·  optional",17),
            sub("Windows encrypts these fields. Autofill only runs when you select this profile to play."),
            row![
                input("Login username","Private username",&a.username,Field::User,false),
                input("Password","Password",&a.password,Field::Password,!self.reveal)
            ].spacing(16),
            checkbox("Show password",self.reveal).on_toggle(Msg::ShowPassword).size(18).text_size(14),
            checkbox("Fill the Riot Client sign-in form when I select this account",a.autofill).on_toggle(Msg::Autofill).size(18).text_size(14)
        ].spacing(12);
        if a.autofill {
            credentials=credentials.push(checkbox("Also press Sign in once if the button is recognized",a.submit_login).on_toggle(Msg::SubmitLogin).size(18).text_size(14))
                .push(label("Experimental and unofficial. Check Riot’s rules before use. Sign out first and leave Stay Signed In off. This replaces quick launch for this account.",13,GOLD,false));
        }
        column![
            row![
                h(if new { "Add account" } else { "Edit account" }, 28),
                horizontal_space(),
                action("Cancel", cancel, 0),
                action("Save account", Msg::Save, 1)
            ]
            .spacing(10)
            .align_y(Center),
            tile(info),
            tile(credentials),
            sub(if new {
                "You can sync this profile after adding an API key in Settings."
            } else {
                "Changing the Riot ID or region clears cached stats for this profile."
            })
        ]
        .spacing(16)
        .into()
    }
    fn copy_row(&self, a: &Account) -> El<'static> {
        let mut line = row![].spacing(10);
        if !a.username.is_empty() {
            line = line.push(action("Copy username", Msg::Copy(a.id.clone(), false), 0));
        }
        if !a.password.is_empty() {
            line = line.push(action("Copy password", Msg::Copy(a.id.clone(), true), 0));
        }
        line.into()
    }
    fn details(&self) -> El<'_> {
        let Some(a) = self.account(&self.selected) else {
            return self.home();
        };
        let mut history = Column::new().spacing(10);
        for m in a.matches.iter().take(20) {
            let (bg, fg, score) = if m.win {
                (SEA, MINT, "Victory")
            } else {
                (0x3B202D, ROSE, "Defeat")
            };
            let line = row![
                container(chip(score, fg, bg)).width(90),
                container(h(&m.champion, 15)).width(Fill),
                container(sub(&m.queue)).width(Fill),
                container(label(
                    format!("{} / {} / {}", m.kills, m.deaths, m.assists),
                    15,
                    HI,
                    true
                ))
                .width(130),
                container(sub(format!("{}m {}s", m.seconds / 60, m.seconds % 60))).width(98),
                sub(date(&m.ended))
            ]
            .spacing(8)
            .align_y(Center);
            history = history.push(
                container(line)
                    .padding([12, 16])
                    .style(|_| surface(PANEL, BORDER, 8.)),
            );
        }
        if a.matches.is_empty() {
            history = history.push(sub(
                "No matches saved yet. Sync to load your most recent games.",
            ));
        }
        let mut summary = column![
            row![
                avatar(a),
                column![h(title(a), 21), sub(riot_id(a))].spacing(3),
                self.status(a),
                horizontal_space(),
                action("Edit", Msg::Edit, 0),
                action(
                    if a.submit_login {
                        "Sign in"
                    } else if a.autofill {
                        "Fill sign-in form"
                    } else {
                        "Play League"
                    },
                    Msg::Pick(a.id.clone()),
                    1
                )
            ]
            .align_y(Center)
            .spacing(12),
            row![
                column![sub("Solo Queue"), h(rank(a), 17)]
                    .spacing(5)
                    .width(Fill),
                column![sub("Last 20 matches"), h(stats(a), 17)]
                    .spacing(5)
                    .width(Fill),
                column![sub("Last sync"), h(date(&a.last_sync), 17)]
                    .spacing(5)
                    .width(Fill)
            ]
            .spacing(20)
        ]
        .spacing(20);
        if !a.username.is_empty() || !a.password.is_empty() {
            summary = summary.push(self.copy_row(a));
        }
        summary = summary.push(self.remember_option(a));
        if let Some(Err(e)) = self.live.get(&a.id) {
            summary = summary.push(label(e, 14, GOLD, false));
        }
        column![
            row![
                action("Back to accounts", Msg::Navigate(Page::Home), 0),
                horizontal_space(),
                action("Remove account", Msg::Navigate(Page::Delete), 2)
            ]
            .align_y(Center),
            tile(summary),
            row![
                h("Match history", 22),
                horizontal_space(),
                action(
                    if self.syncing.contains(&a.id) {
                        "Syncing…"
                    } else {
                        "Sync now"
                    },
                    Msg::Sync(a.id.clone()),
                    0
                )
            ]
            .align_y(Center),
            history
        ]
        .spacing(18)
        .into()
    }
    fn settings(&self) -> El<'_> {
        let p = &self.prefs;
        let status = if self.validating {
            "Checking…"
        } else if self.key_denied {
            "Access denied"
        } else if self.keys.accepted {
            "Verified"
        } else if self.data.api_key.is_empty() {
            "No key"
        } else {
            "Saved"
        };
        let keys=column![
            row![h("Riot API",19),chip(status,if self.key_denied{ROSE}else{BLUE},BORDER),horizontal_space(),action("Open developer portal",Msg::Portal,0),action("Paste & activate",Msg::PasteKey,1)].spacing(10).align_y(Center),
            row![input("API key","Paste your Riot API key",&p.key,Field::Key,true),action(if self.validating{"Checking…"}else{"Validate key"},Msg::Validate,0)].spacing(12).align_y(iced::Alignment::End),
            sub("Renew the development key in Riot’s portal every 24 hours. Copy it, then use Paste & activate to verify, save and resume sync."),
            checkbox("Open the portal once when Riot denies the saved key",p.open_portal).on_toggle(Msg::AutoPortal).size(18).text_size(14),
            sub("Checks run at startup and hourly. A rejected replacement leaves your saved key unchanged.")
        ].spacing(12);
        let path = self
            .detected_path
            .as_deref()
            .unwrap_or(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
        let game = column![
            row![
                h("Launcher and live tracking", 19),
                horizontal_space(),
                action("Create desktop shortcut", Msg::Shortcut, 0)
            ]
            .align_y(Center),
            row![
                container(input(
                    "Sign-in timeout (s)",
                    "25",
                    &p.timeout,
                    Field::Timeout,
                    false
                ))
                .width(190),
                sub("10 to 60 seconds. Keep the Riot form in the foreground.")
            ]
            .spacing(16)
            .align_y(Center),
            checkbox("Show the account picker when League starts", p.watch)
                .on_toggle(Msg::ToggleWatch)
                .size(18)
                .text_size(15),
            checkbox("Open the companion when a game starts", p.companion)
                .on_toggle(Msg::ToggleCompanion)
                .size(18)
                .text_size(15),
            row![
                input(
                    "Riot Client path  ·  leave blank for automatic detection",
                    path,
                    &p.path,
                    Field::Path,
                    false
                ),
                container(input(
                    "Poll interval (seconds)",
                    "90",
                    &p.poll,
                    Field::Poll,
                    false
                ))
                .width(190)
            ]
            .spacing(16)
        ]
        .spacing(14);
        let mut page = column![
            row![
                h("Settings", 28),
                horizontal_space(),
                action("Save settings", Msg::SaveSettings, 1)
            ]
            .align_y(Center),
            tile(keys),
            tile(game)
        ]
        .spacing(16);
        if self.data.accounts.is_empty() && self.legacy.is_file() {
            page = page.push(action(
                "Import previous accounts",
                Msg::Navigate(Page::Import),
                0,
            ));
        }
        page.push(sub(
            "League Desk is an independent project. Riot Games does not endorse it.",
        ))
        .into()
    }
    fn confirm(&self, import: bool) -> El<'_> {
        let (heading, info, msg, button_name) = if import {
            ("Import your previous accounts?".to_string(),"This copies your accounts, credentials, history and settings into the encrypted vault. The original database will still contain unencrypted data. A saved key enables Riot API requests.",Msg::Import,"Import accounts")
        } else {
            (format!("Remove {}?",self.account(&self.selected).map(title).unwrap_or_default()),"This permanently removes the local profile, its sign-in details and saved match history. Your Riot account is unaffected.",Msg::ConfirmDelete,"Remove account")
        };
        tile(
            column![
                h(heading, 24),
                sub(info),
                row![
                    action(
                        "Cancel",
                        Msg::Navigate(if import { Page::Home } else { Page::Details }),
                        0
                    ),
                    action(button_name, msg, if import { 1 } else { 2 })
                ]
                .spacing(10)
            ]
            .spacing(18),
        )
    }
    fn remember_option(&self, a: &Account) -> El<'static> {
        if a.autofill {
            return sub(if a.submit_login {
                "Autofill and one sign-in request enabled. Change this in Edit."
            } else {
                "Autofill enabled. Confirm sign-in yourself in Riot Client."
            });
        }
        let id = a.id.clone();
        column![
            checkbox("Quick launch with Riot’s remembered session",self.data.remembered_id==a.id)
                .on_toggle(move |enabled|Msg::Remember(id.clone(),enabled)).size(18).text_size(14),
            sub("Enable only after choosing Stay Signed In for this account in Riot Client. One profile can use quick launch. Always check the active Riot ID.")
        ].spacing(6).into()
    }
    fn picker_view(&self) -> El<'_> {
        let mut list = column![
            row![
                brand(),
                horizontal_space(),
                action("Manager", Msg::Navigate(Page::Home), 0)
            ]
            .align_y(Center),
            h("Choose your account", 26),
            sub("Select a profile or press 1–9. Sign out of any other account in Riot Client first.")
        ]
        .spacing(14);
        if let Some(a) = self.account(&self.picked) {
            if let Some(until) = self.switch_until {
                let mut step = column![
                    label("SWITCH ACCOUNT", 12, MINT, true),
                    h(riot_id(a), 19),
                    sub("Sign out in Riot Client and close League. Keep Riot Client open. Continue only after signing out."),
                    sub(format!("Time remaining · {} s", seconds_left(until)))
                ].spacing(12);
                step = if self.running {
                    step.push(label("Waiting for League to close…", 14, GOLD, true))
                } else {
                    step.push(action("Continue", Msg::Pick(a.id.clone()), 1))
                };
                return list
                    .push(tile(step))
                    .push(action("Cancel", Msg::BackToPicker, 0))
                    .into();
            }
            return list
                .push(tile(
                    column![
                        row![
                            label("SELECTED PROFILE", 12, MINT, true),
                            horizontal_space(),
                            action("Done", Msg::FinishPick, 1)
                        ]
                        .align_y(Center),
                        h(riot_id(a), 18),
                        self.copy_row(a),
                        if a.autofill{sub("Riot handles account verification. Sign out before choosing a different account.")}else{sub(session::hint(session::route(
                            &self.data.remembered_id,
                            &a.id
                        )))},
                        self.remember_option(a)
                    ]
                    .spacing(10),
                ))
                .push(action("Choose another profile", Msg::BackToPicker, 0))
                .into();
        }
        for (i, a) in self.sorted().into_iter().enumerate() {
            let line = row![
                avatar(a),
                column![
                    h(title(a), 17),
                    sub(riot_id(a)),
                    if a.autofill {
                        label(
                            if a.submit_login {
                                "Autofill + sign in"
                            } else {
                                "Autofill only"
                            },
                            13,
                            MINT,
                            true,
                        )
                    } else if self.data.remembered_id == a.id {
                        label("Quick launch", 13, MINT, true)
                    } else {
                        label(rank(a), 13, BLUE, true)
                    }
                ]
                .spacing(3)
                .width(Fill),
                if i < 9 {
                    chip((i + 1).to_string(), HI, BORDER)
                } else {
                    horizontal_space().width(2).into()
                },
                glyph("\u{E768}", 18, MINT)
            ]
            .align_y(Center)
            .spacing(14);
            list = list.push(
                button(line)
                    .on_press(Msg::Pick(a.id.clone()))
                    .width(Fill)
                    .padding(15)
                    .style(style(4)),
            );
        }
        if self.data.accounts.is_empty() {
            list = list.push(action("Add your first account", Msg::New, 1));
        }
        list.push(action(
            "Launcher settings",
            Msg::Navigate(Page::Settings),
            0,
        ))
        .into()
    }
    fn companion_view(&self) -> El<'_> {
        let mut page = column![row![
            h("Live companion", 23),
            horizontal_space(),
            action(
                if self.polling.is_empty() {
                    "Refresh"
                } else {
                    "Checking…"
                },
                Msg::Refresh,
                0
            )
        ]
        .align_y(Center)]
        .spacing(14);
        if self.key_denied {
            return page
                .push(sub(
                    "Live checks paused. Validate or replace the key in Settings.",
                ))
                .push(action("Settings", Msg::Navigate(Page::Settings), 1))
                .into();
        }
        if self.data.api_key.is_empty() {
            return page
                .push(sub(
                    "Add a Riot API key, then sync your profiles to see live games.",
                ))
                .push(action("Settings", Msg::Navigate(Page::Settings), 1))
                .into();
        }
        if self.data.accounts.is_empty() {
            return page
                .push(sub("Add an account in the manager first."))
                .push(action("Open manager", Msg::Navigate(Page::Home), 0))
                .into();
        }
        for a in self.sorted() {
            let mut item =
                column![row![h(title(a), 18), horizontal_space(), self.status(a)].align_y(Center)]
                    .spacing(12);
            match self.live.get(&a.id) {
                Some(Ok(Some(game))) => {
                    item = item
                        .push(label(
                            format!("{}   /   {}", game.champion, game.queue),
                            15,
                            MINT,
                            true,
                        ))
                        .push(sub("Opponents"));
                    for enemy in &game.opponents {
                        item = item.push(
                            row![
                                column![h(short(&enemy.name, 22), 14), sub(&enemy.champion)]
                                    .spacing(3)
                                    .width(Fill),
                                label(&enemy.rank, 13, BLUE, true)
                            ]
                            .spacing(10)
                            .align_y(Center),
                        );
                    }
                }
                Some(Err(e)) => item = item.push(label(e, 14, GOLD, false)),
                _ if a.puuid.is_empty() && a.live_enabled => {
                    item = item.push(action("Sync account", Msg::Sync(a.id.clone()), 0))
                }
                _ => {}
            }
            page = page.push(tile(item));
        }
        page.push(sub(format!(
            "Checks every {} seconds",
            self.data.poll_seconds
        )))
        .into()
    }
}
