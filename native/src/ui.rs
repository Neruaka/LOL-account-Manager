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
const BASE: u32 = 0x090E19;
const PANEL: u32 = 0x131D30;
const TOP: u32 = 0x0F1626;
const BORDER: u32 = 0x26364F;
const HI: u32 = 0xEAF1FC;
const SOFT: u32 = 0x9BAEC6;
const MINT: u32 = 0x62E8CE;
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
    .padding([10, 13])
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
const COLORS: [(u32, u32); 6] = [
    (MINT, 0x123C3D),
    (BLUE, 0x1B3655),
    (0xC4A5FF, 0x372956),
    (GOLD, 0x403328),
    (0xFF9BAF, 0x462538),
    (0xAEEB8A, 0x213B32),
];
fn accent(a: &Account) -> (u32, u32) {
    let auto = a.name.bytes().fold(0usize, |x, b| x + b as usize);
    let index = a.accent.checked_sub(1).map(usize::from).unwrap_or(auto);
    COLORS[index % COLORS.len()]
}
fn gradient(start: u32, end: u32, border: u32) -> container::Style {
    let colors = iced::gradient::Linear::new(iced::Radians(1.32))
        .add_stop(0., col(start))
        .add_stop(0.85, col(end));
    container::Style {
        background: Some(iced::Background::Gradient(colors.into())),
        ..surface(end, border, 16.)
    }
}
impl Desk {
    fn avatar(&self, a: &Account) -> El<'static> {
        let (fg, bg) = accent(a);
        let art = a
            .icon_id
            .and_then(|id| self.images.get(&art::Asset::Profile(id)));
        let face: El<'static> = if let Some(handle) = art {
            iced::widget::image(handle.clone())
                .width(48)
                .height(48)
                .into()
        } else {
            label(
                title(a).chars().take(2).collect::<String>().to_uppercase(),
                17,
                fg,
                true,
            )
        };
        container(face)
            .center_x(54)
            .center_y(54)
            .style(move |_| surface(bg, fg, 6.))
            .into()
    }
    fn badge(&self, a: &Account) -> El<'static> {
        if let Some(handle) = art::Asset::rank(a).and_then(|key| self.images.get(&key)) {
            return iced::widget::image(handle.clone())
                .width(46)
                .height(46)
                .into();
        }
        let (fg, _) = accent(a);
        container(glyph("\u{E7C1}", 22, fg))
            .center_x(40)
            .center_y(46)
            .into()
    }
    fn palette(&self) -> El<'static> {
        let mut line = row![
            label(self.l("Couleur de la carte", "Card color"), 14, HI, true),
            horizontal_space(),
            action(
                "Auto",
                Msg::Accent(0),
                if self.draft.accent == 0 { 5 } else { 0 }
            )
        ]
        .align_y(Center)
        .spacing(10);
        for (i, (fg, bg)) in COLORS.into_iter().enumerate() {
            let item = i as u8 + 1;
            let selected = self.draft.accent == item;
            line = line.push(
                button(
                    container(if selected {
                        glyph("\u{E73E}", 14, BASE)
                    } else {
                        label("", 14, BASE, false)
                    })
                    .center_x(28)
                    .center_y(28),
                )
                .padding(2)
                .on_press(Msg::Accent(item))
                .style(move |_, status| button::Style {
                    background: Some(col(fg).into()),
                    border: edge(
                        if selected || status == button::Status::Hovered {
                            HI
                        } else {
                            bg
                        },
                        16.,
                    ),
                    ..Default::default()
                }),
            );
        }
        line.into()
    }
}
fn seconds_left(deadline: Instant) -> u64 {
    deadline
        .saturating_duration_since(Instant::now())
        .as_secs_f32()
        .ceil() as u64
}
impl Desk {
    fn date(&self, s: &str) -> String {
        chrono::DateTime::parse_from_rfc3339(s)
            .map(|d| {
                d.with_timezone(&chrono::Local)
                    .format(self.l("%d/%m  %H:%M", "%d %b  %H:%M"))
                    .to_string()
            })
            .unwrap_or_else(|_| self.l("Jamais", "No sync yet").into())
    }
    fn stats(&self, a: &Account) -> String {
        let games = a.matches.iter().take(20).count();
        let wins = a.matches.iter().take(20).filter(|m| m.win).count();
        if games == 0 {
            self.l("Aucune partie", "No matches").into()
        } else {
            format!(
                "{wins} {}   {} {}     {}%",
                self.l("V", "W"),
                games - wins,
                self.l("D", "L"),
                (100 * wins + games / 2) / games
            )
        }
    }
    pub fn view(&self, id: Id) -> El<'_> {
        let mut body = column![].width(Fill).height(Fill);
        let main = self.main == Some(id);
        if self.filling.is_some() && (main || self.picker == Some(id)) {
            let profile = self.account(&self.picked).map(riot_id).unwrap_or_default();
            body = body.push(
                container(
                    row![
                        container(
                            column![
                                label(
                                    format!(
                                        "{}  ·  {profile}",
                                        self.l("Saisie automatique", "Autofill")
                                    ),
                                    15,
                                    MINT,
                                    true
                                ),
                                sub(format!(
                                    "{} · {} s",
                                    self.l(
                                        "Affichez le formulaire Riot au premier plan",
                                        "Bring the Riot sign-in form to the front"
                                    ),
                                    seconds_left(self.fill_deadline)
                                ))
                            ]
                            .spacing(3)
                        )
                        .width(Fill),
                        action(self.l("Annuler", "Cancel"), Msg::CancelFill, 0)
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
                Page::Stats => self.overview(),
                Page::Champions => self.champion_view(),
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
                    .padding(if main {
                        iced::Padding::from([24, 26]).top(24. + 16. * (1. - self.progress).powi(3))
                    } else {
                        [22, 22].into()
                    })
                    .width(Fill),
            )
            .height(Fill),
        );
        if let Some((note, bad, _)) = &self.notice {
            let (bg, fg) = if *bad { (0x3B202D, ROSE) } else { (SEA, MINT) };
            body = body.push(
                container(
                    row![
                        container(label(self.tr(note), 14, fg, true)).width(Fill),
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
            container(row![self.sidebar(), body].height(Fill))
                .style(|_| surface(BASE, BASE, 0.))
                .into()
        } else {
            container(body).style(|_| surface(BASE, BASE, 0.)).into()
        }
    }
    fn sidebar(&self) -> El<'static> {
        let nav = |symbol, caption, selected, msg| {
            button(
                row![
                    glyph(symbol, 17, if selected { MINT } else { SOFT }),
                    label(caption, 15, if selected { MINT } else { HI }, true)
                ]
                .align_y(Center)
                .spacing(13),
            )
            .width(Fill)
            .padding([9, 14])
            .style(style(if selected { 5 } else { 3 }))
            .on_press(msg)
        };
        let key = if self.data.api_key.is_empty() {
            self.l("Clé API absente", "API key missing")
        } else if self.key_denied {
            self.l("Accès API refusé", "API access denied")
        } else if self.keys.accepted {
            self.l("Clé API vérifiée", "API key verified")
        } else {
            self.l("Clé API enregistrée", "API key saved")
        };
        let menu = column![
            brand(),
            label(
                concat!("VERSION   /   ", env!("CARGO_PKG_VERSION")),
                10,
                SOFT,
                true
            ),
            vertical_space().height(13),
            button(
                row![
                    glyph("\u{E768}", 15, BASE),
                    label(self.l("Jouer", "Play League"), 16, BASE, true)
                ]
                .spacing(12)
                .align_y(Center)
            )
            .width(Fill)
            .padding([13, 17])
            .style(style(1))
            .on_press(Msg::Open(Win::Picker)),
            vertical_space().height(3),
            nav(
                "\u{E716}",
                self.l("Comptes", "Accounts"),
                !matches!(self.page, Page::Stats | Page::Champions | Page::Settings),
                Msg::Navigate(Page::Home)
            ),
            nav(
                "\u{E9D2}",
                self.l("Statistiques", "Statistics"),
                self.page == Page::Stats,
                Msg::Navigate(Page::Stats)
            ),
            nav(
                "\u{E721}",
                "Champions",
                self.page == Page::Champions,
                Msg::Navigate(Page::Champions)
            ),
            nav(
                "\u{E9D9}",
                self.l("En direct", "Companion"),
                false,
                Msg::Open(Win::Companion)
            ),
            nav(
                "\u{E713}",
                self.l("Paramètres", "Settings"),
                self.page == Page::Settings,
                Msg::Navigate(Page::Settings)
            ),
            vertical_space(),
            row![
                glyph("\u{E72E}", 14, MINT),
                label(self.l("Coffre-fort Windows", "Windows vault"), 13, HI, true)
            ]
            .spacing(7)
            .align_y(Center),
            label(key, 13, if self.key_denied { ROSE } else { SOFT }, false),
            row![
                action(
                    "FR",
                    Msg::English(false),
                    if self.data.english { 3 } else { 5 }
                ),
                action(
                    "EN",
                    Msg::English(true),
                    if self.data.english { 5 } else { 3 }
                ),
                horizontal_space(),
                action(self.l("Quitter", "Quit"), Msg::Quit, 3)
            ]
            .align_y(Center),
            label(
                self.l(
                    "Après fermeture, l’application reste active.",
                    "Closing keeps League Desk in the tray"
                ),
                11,
                SOFT,
                false
            )
        ]
        .spacing(7)
        .height(Fill);
        container(menu)
            .width(212)
            .height(Fill)
            .padding([18, 16])
            .style(|_| surface(TOP, TOP, 0.))
            .into()
    }
    fn status(&self, a: &Account) -> El<'static> {
        if self.syncing.contains(&a.id) {
            return chip(
                if self.active_sync.as_deref() == Some(a.id.as_str()) {
                    self.l("Synchro…", "Syncing…")
                } else {
                    self.l("En attente", "Queued")
                },
                BLUE,
                0x20324D,
            );
        }
        if self.key_denied && a.live_enabled {
            return chip(self.l("Accès refusé", "No access"), ROSE, 0x3B202D);
        }
        if !a.live_enabled {
            return chip(self.l("En pause", "Paused"), SOFT, BORDER);
        }
        match self.live.get(&a.id) {
            Some(Ok(Some(_))) => chip(self.l("En partie", "In game"), MINT, SEA),
            Some(Ok(None)) => chip(self.l("Disponible", "Idle"), SOFT, BORDER),
            Some(Err(_)) => chip(self.l("Inconnu", "Unknown"), GOLD, 0x3B3225),
            None => chip(
                if self.polling.contains(&a.id) {
                    self.l("Vérification", "Checking")
                } else {
                    self.l("Hors ligne", "Offline")
                },
                SOFT,
                BORDER,
            ),
        }
    }
    fn card(&self, a: &Account) -> El<'static> {
        let id = &a.id;
        let (fg, bg) = accent(a);
        let star = button(glyph(
            if a.favorite { "\u{E735}" } else { "\u{E734}" },
            18,
            if a.favorite { GOLD } else { SOFT },
        ))
        .style(button::text)
        .on_press(Msg::Favorite(id.clone()));
        let mut results = row![].spacing(3);
        for i in 0..20 {
            let color = match a.matches.get(i) {
                Some(m) if m.win => MINT,
                Some(_) => ROSE,
                None => BORDER,
            };
            results = results.push(
                container(horizontal_space())
                    .height(6)
                    .width(FillPortion(1))
                    .style(move |_| surface(color, color, 3.)),
            );
        }
        let play = if a.submit_login {
            self.l("Connexion", "Sign in")
        } else if a.autofill {
            self.l("Remplir", "Fill")
        } else {
            self.l("Jouer", "Play")
        };
        let profile = row![
            self.avatar(a),
            column![
                h(short(&title(a), 18), 19),
                label(riot_id(a), 12, SOFT, false)
            ]
            .spacing(4)
            .width(Fill),
            star
        ]
        .align_y(Center)
        .spacing(12);
        let rating = row![
            self.badge(a),
            column![
                label(self.l("SOLO / DUO", "SOLO QUEUE"), 10, SOFT, true),
                label(self.tr(&rank(a)), 14, fg, true)
            ]
            .width(Fill)
            .spacing(3),
            self.status(a)
        ]
        .spacing(8)
        .align_y(Center);
        let details = column![
            profile,
            rating,
            row![
                label(self.l("20 DERNIÈRES", "LAST 20"), 11, SOFT, true),
                horizontal_space(),
                label(self.stats(a), 13, HI, true)
            ]
            .align_y(Center),
            results,
            row![
                action(self.l("Détails", "View"), Msg::Details(id.clone()), 0),
                horizontal_space(),
                row![
                    glyph("\u{E895}", 12, SOFT),
                    label(self.date(&a.last_sync), 12, SOFT, false)
                ]
                .spacing(6)
                .align_y(Center),
                horizontal_space(),
                action(play, Msg::Pick(id.clone()), 1)
            ]
            .align_y(Center)
        ]
        .spacing(13);
        container(details)
            .padding(18)
            .width(FillPortion(1))
            .style(move |_| gradient(bg, PANEL, bg))
            .into()
    }
    fn overview(&self) -> El<'_> {
        let profiles = &self.data.accounts;
        let totals = stats::summary(profiles);
        let metric = |caption: &str, value: String, detail: String, fg, bg| {
            container(
                column![
                    label(caption, 12, fg, true),
                    h(value, 24),
                    label(detail, 13, SOFT, false)
                ]
                .spacing(7),
            )
            .style(move |_| gradient(bg, PANEL, bg))
            .padding(16)
            .width(FillPortion(1))
        };
        let mut page=column![
            row![h(self.l("Statistiques","Statistics"),28),horizontal_space(),
                action(self.l("Par champion","By champion"),Msg::Navigate(Page::Champions),0)].align_y(Center),
            row![
                metric(self.l("COMPTES","ACCOUNTS"),profiles.len().to_string(),format!("{} {}",totals.ranked,self.l("classés en solo","ranked in solo")),BLUE,0x1B3655),
                metric(self.l("RANG MOYEN","AVERAGE RANK"),totals.average.map(|r|self.tr(r)).unwrap_or_else(||"—".into()),self.l("Divisions Solo/Duo","Solo/Duo divisions").into(),GOLD,0x403328),
                metric(self.l("VICTOIRES","WIN RATE"),stats::rate(totals.wins,totals.games,self.data.english),format!("{} / {} {}",totals.wins,totals.games,self.l("parties","games")),MINT,SEA)
            ].spacing(12),
            sub(self.l("Le rang moyen donne le même poids à chaque compte classé. Le taux de victoire inclut toutes les parties enregistrées, tous modes confondus.","Average rank weights ranked accounts equally. Win rate includes all recorded matches across modes.")),
            row![h(self.l("Classement des comptes","Account leaderboard"),21),horizontal_space(),label(self.l("RANG SOLO  /  PL","SOLO RANK  /  LP"),11,SOFT,true)].align_y(Center)
        ].spacing(14);
        if profiles.is_empty() {
            return page
                .push(action(
                    self.l("Ajouter un compte", "Add account"),
                    Msg::New,
                    1,
                ))
                .into();
        }
        for (i, a) in stats::leaderboard(profiles).into_iter().enumerate() {
            let (wins, total) = a.record.totals();
            let (fg, bg) = accent(a);
            let line = row![
                container(label(
                    format!("{:02}", i + 1),
                    14,
                    if i == 0 { GOLD } else { SOFT },
                    true
                ))
                .width(26),
                self.avatar(a),
                column![h(title(a), 16), label(riot_id(a), 12, SOFT, false)]
                    .spacing(4)
                    .width(FillPortion(4)),
                self.badge(a),
                container(label(
                    self.tr(&rank(a))
                        .replace("   ·   ", " · ")
                        .replace(" PL", "\u{a0}PL")
                        .replace(" LP", "\u{a0}LP"),
                    14,
                    fg,
                    true
                ))
                .width(FillPortion(3)),
                column![
                    label(
                        stats::rate(wins, total, self.data.english),
                        15,
                        if total > 0 { MINT } else { SOFT },
                        true
                    ),
                    label(format!("{wins} / {total}"), 12, SOFT, false)
                ]
                .spacing(3)
                .width(78),
                action(self.l("Détails", "View"), Msg::Details(a.id.clone()), 0)
            ]
            .spacing(10)
            .align_y(Center);
            page = page.push(
                container(line)
                    .padding([10, 14])
                    .width(Fill)
                    .style(move |_| gradient(bg, PANEL, BORDER)),
            );
        }
        page.into()
    }
    fn champion_view(&self) -> El<'_> {
        let q = self.champion_query.trim();
        let names = stats::champions(&self.data.accounts);
        let mut list=column![
            row![h("Champions",28),chip(names.len().to_string(),MINT,SEA),horizontal_space(),
                action(self.l("Statistiques","Statistics"),Msg::Navigate(Page::Stats),0)].spacing(12).align_y(Center),
            sub(self.l("Retrouvez les comptes sur lesquels vous avez joué un champion. Les cartes résument toutes les parties du compte.","Find accounts where you played a champion. Each card summarizes all games on that account.")),
            row![
                text_input(self.l("Rechercher un champion, par exemple Evelynn","Search for a champion, e.g. Evelynn"),&self.champion_query)
                    .padding(12).size(16).on_input(|s|Msg::Input(Field::Champion,s)),
                action(self.l("Effacer","Clear"),Msg::Input(Field::Champion,String::new()),0)
            ].spacing(10).align_y(Center)
        ].spacing(16);
        if names.is_empty() {
            return list
                .push(tile(
                    column![
                        h(
                            self.l("Aucun champion enregistré", "No champions recorded"),
                            19
                        ),
                        sub(self.l(
                            "Synchronisez un compte depuis sa fiche ou activez le suivi en direct.",
                            "Sync a profile from its details or enable live tracking."
                        )),
                        action(self.l("Comptes", "Accounts"), Msg::Navigate(Page::Home), 1)
                    ]
                    .spacing(12),
                ))
                .into();
        }
        let query = stats::key(q);
        let choices: Vec<_> = names
            .iter()
            .copied()
            .filter(|n| q.is_empty() || (!query.is_empty() && stats::key(n).contains(&query)))
            .collect();
        if q.is_empty() {
            for group in choices.chunks(4) {
                let mut row = row![].spacing(10);
                for name in group {
                    row = row.push(
                        container(action(
                            *name,
                            Msg::Input(Field::Champion, name.to_string()),
                            0,
                        ))
                        .width(FillPortion(1)),
                    );
                }
                for _ in group.len()..4 {
                    row = row.push(horizontal_space().width(FillPortion(1)));
                }
                list = list.push(row);
            }
            return list.into();
        }
        let exact = choices.iter().any(|name| stats::key(name) == query);
        let accounts: Vec<_> = self
            .sorted()
            .into_iter()
            .filter(|a| {
                if exact {
                    a.record.exact(q)
                } else {
                    a.record.played(q)
                }
            })
            .collect();
        if accounts.is_empty() {
            return list
                .push(sub(self.l(
                    "Aucun compte trouvé pour ce champion.",
                    "No account found for this champion.",
                )))
                .into();
        }
        if !exact {
            let mut suggestions = row![].spacing(8);
            for name in choices.into_iter().take(4) {
                suggestions =
                    suggestions.push(action(name, Msg::Input(Field::Champion, name.into()), 5));
            }
            list = list.push(suggestions);
        }
        list = list.push(label(
            format!(
                "{}   /   {}",
                self.l("COMPTES TROUVÉS", "MATCHING ACCOUNTS"),
                accounts.len()
            ),
            12,
            MINT,
            true,
        ));
        list.push(self.card_grid(&accounts)).into()
    }
    fn card_grid(&self, accounts: &[&Account]) -> El<'static> {
        let mut list = column![].spacing(16);
        for pair in accounts.chunks(2) {
            let mut cards = row![self.card(pair[0])].spacing(16);
            if pair.len() == 2 {
                cards = cards.push(self.card(pair[1]));
            } else {
                cards = cards.push(horizontal_space().width(FillPortion(1)));
            }
            list = list.push(cards);
        }
        list.into()
    }
    fn account_tools(&self) -> El<'static> {
        let mut tools = row![glyph("\u{E8CB}", 16, SOFT)].spacing(6).align_y(Center);
        for (sort, caption) in [
            (Sort::Default, self.l("Favoris", "Favorites")),
            (Sort::Rank, self.l("Rang", "Rank")),
            (Sort::WinRate, self.l("Taux de victoire", "Win rate")),
            (Sort::Region, self.l("Région", "Region")),
            (Sort::Recent, self.l("Récents", "Recent")),
        ] {
            let selected = self.sort == sort;
            tools = tools.push(
                button(label(caption, 13, if selected { MINT } else { HI }, true))
                    .padding([8, 10])
                    .style(style(if selected { 5 } else { 4 }))
                    .on_press(Msg::Sort(sort)),
            );
        }
        let remaining = self.syncing.len();
        let sync: El<'static> = if remaining == 0 {
            button(
                row![
                    glyph("\u{E895}", 15, MINT),
                    h(self.l("Tout synchroniser", "Sync all"), 14)
                ]
                .align_y(Center)
                .spacing(8),
            )
            .padding([8, 13])
            .style(style(0))
            .on_press(Msg::SyncAll)
            .into()
        } else {
            let wait = riot::sync_wait();
            let caption = if wait > 0 {
                format!("{} {wait} s", self.l("Reprise dans", "Resuming in"))
            } else {
                self.l("Synchronisation", "Sync in progress").into()
            };
            row![
                label(caption, 13, if wait > 0 { GOLD } else { BLUE }, true),
                chip(
                    format!(
                        "{remaining} {}",
                        match remaining {
                            1 => self.l("restant", "left"),
                            _ => self.l("restants", "left"),
                        }
                    ),
                    BLUE,
                    0x20324D
                )
            ]
            .spacing(8)
            .align_y(Center)
            .into()
        };
        tools.push(horizontal_space()).push(sync).into()
    }

    fn home(&self) -> El<'_> {
        let count = self.data.accounts.len();
        let mut head = row![
            h(self.l("Comptes", "Accounts"), 30),
            chip(count.to_string(), BLUE, 0x20324D),
            horizontal_space()
        ]
        .align_y(Center)
        .spacing(14);
        if count > 0 {
            head = head.push(
                text_input(
                    self.l("Rechercher un compte", "Search accounts"),
                    &self.search,
                )
                .on_input(|s| Msg::Input(Field::Search, s))
                .padding(10)
                .size(14)
                .width(206),
            );
            head = head.push(action(
                self.l("+   Ajouter un compte", "+   Add account"),
                Msg::New,
                1,
            ));
        }
        let mut list = column![head].spacing(16);
        if count > 0 {
            list = list.push(self.account_tools());
        }
        if self.key_denied {
            list = list.push(tile(
                row![
                    column![
                        label(self.l("Accès à l’API Riot refusé","Riot denied API access"), 16, GOLD, true),
                        sub(self.l("Vérifiez les autorisations ou remplacez la clé pour reprendre la synchronisation.","Check permissions or replace your key to resume sync."))
                    ]
                    .spacing(4),
                    horizontal_space(),
                    action(self.l("Gérer la clé","Manage key"), Msg::Navigate(Page::Settings), 1)
                ]
                .spacing(10)
                .align_y(Center),
            ));
        }
        if count == 0 {
            let mut buttons = row![action(
                self.l("+   Ajouter un compte", "+   Add account"),
                Msg::New,
                1
            )]
            .spacing(12);
            if self.legacy.is_file() {
                buttons = buttons.push(action(
                    self.l("Importer mes anciens comptes", "Import previous accounts"),
                    Msg::Navigate(Page::Import),
                    0,
                ));
            }
            let empty = column![
                container(glyph("\u{E716}", 38, MINT))
                    .center_x(80)
                    .center_y(80)
                    .style(|_| surface(SEA, SEA, 26.)),
                h(self.l("Ajoutez votre premier compte League","Add your first League account"), 25),
                sub(
                    self.l("Commencez avec un ID Riot et une région. Les identifiants de connexion et la clé API sont facultatifs.","Start with a Riot ID and region. Sign-in details and API access are optional.")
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
                    .style(|_| gradient(0x133C43, 0x212944, 0x2E505F)),
            );
            let card = |symbol, heading, info| {
                container(column![glyph(symbol, 22, BLUE), h(heading, 16), sub(info)].spacing(8))
                    .width(FillPortion(1))
                    .padding(16)
                    .style(|_| surface(PANEL, BORDER, 14.))
            };
            list = list.push(
                row![
                    card(
                        "\u{E768}",
                        self.l("Choisir avant de jouer","Choose before launch"),
                        self.l("Cliquez sur Jouer pour choisir un profil et ouvrir le client Riot.","Use Play League to pick a profile and open Riot Client.")
                    ),
                    card(
                        "\u{E895}",
                        self.l("Suivre vos parties","Track matches"),
                        self.l("Ajoutez une clé dans les paramètres pour afficher le rang solo et l’historique.","Add a key in Settings for Solo Queue rank and match history.")
                    ),
                    card(
                        "\u{E72E}",
                        self.l("Vos données sur ce PC","Keep it local"),
                        self.l("Windows protège votre coffre-fort sur cet appareil.","Windows protects your vault on this PC.")
                    )
                ]
                .spacing(12),
            );
        } else {
            let query = self.search.trim().to_lowercase();
            let accounts: Vec<_> = self
                .sorted()
                .into_iter()
                .filter(|a| {
                    format!("{} {}", a.label, riot_id(a))
                        .to_lowercase()
                        .contains(&query)
                })
                .collect();
            if !accounts.is_empty() {
                list = list.push(self.card_grid(&accounts));
            }
            if accounts.is_empty() {
                list = list.push(sub(self.l(
                    "Aucun compte ne correspond à la recherche.",
                    "No accounts match your search.",
                )));
            }
            if self.data.api_key.is_empty() {
                list = list.push(
                    row![
                        sub(self.l(
                            "Ajoutez une clé API Riot pour synchroniser les rangs et l’historique.",
                            "Add a Riot API key to sync ranks and match history."
                        )),
                        horizontal_space(),
                        action(
                            self.l("Paramètres", "Open settings"),
                            Msg::Navigate(Page::Settings),
                            0
                        )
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
            label(self.l("Serveur", "Server"), 14, HI, true),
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
                input(
                    self.l("Pseudo", "Game name"),
                    self.l("ID Riot avant le #", "Riot ID before #"),
                    &a.name,
                    Field::Name,
                    false
                ),
                input("Tag", "EUW", &a.tag, Field::Tag, false),
                region
            ]
            .spacing(16),
            input(
                self.l("Nom du profil  ·  facultatif", "Account label  ·  optional"),
                self.l(
                    "Principal, entraînement, jungle…",
                    "Main, practice, jungle…"
                ),
                &a.label,
                Field::Label,
                false
            ),
            self.palette(),
            checkbox(
                self.l("Suivre les parties en direct", "Check live game status"),
                a.live_enabled
            )
            .on_toggle(Msg::ToggleLive)
            .size(18)
            .text_size(14)
        ]
        .spacing(15);
        let mut credentials=column![
            h(self.l("Identifiants de connexion  ·  facultatifs","Sign-in details  ·  optional"),17),
            sub(self.l("Windows chiffre ces champs. La saisie automatique démarre uniquement quand vous choisissez ce profil pour jouer.","Windows encrypts these fields. Autofill only runs when you select this profile to play.")),
            row![
                input(self.l("Nom d’utilisateur","Login username"),self.l("Identifiant privé","Private username"),&a.username,Field::User,false),
                input(self.l("Mot de passe","Password"),self.l("Mot de passe","Password"),&a.password,Field::Password,!self.reveal)
            ].spacing(16),
            checkbox(self.l("Afficher le mot de passe","Show password"),self.reveal).on_toggle(Msg::ShowPassword).size(18).text_size(14),
            checkbox(self.l("Remplir le formulaire du client Riot quand je choisis ce compte","Fill the Riot Client sign-in form when I select this account"),a.autofill).on_toggle(Msg::Autofill).size(18).text_size(14)
        ].spacing(12);
        if a.autofill {
            credentials=credentials.push(checkbox(self.l("Cliquer une fois sur « Se connecter » si le bouton est reconnu","Also press Sign in once if the button is recognized"),a.submit_login).on_toggle(Msg::SubmitLogin).size(18).text_size(14))
                .push(label(self.l("Fonction expérimentale et non officielle. Consultez les règles de Riot. Déconnectez-vous puis désactivez « Rester connecté ». Cette option remplace le lancement rapide pour ce profil.","Experimental and unofficial. Check Riot’s rules before use. Sign out first and leave Stay Signed In off. This replaces quick launch for this account."),13,GOLD,false));
        }
        column![
            row![
                h(if new { self.l("Ajouter un compte","Add account") } else { self.l("Modifier le compte","Edit account") }, 28),
                horizontal_space(),
                action(self.l("Annuler","Cancel"), cancel, 0),
                action(self.l("Enregistrer","Save account"), Msg::Save, 1)
            ]
            .spacing(10)
            .align_y(Center),
            tile(info),
            tile(credentials),
            sub(if new {
                self.l("Ajoutez une clé API dans les paramètres pour synchroniser ce profil.","You can sync this profile after adding an API key in Settings.")
            } else {
                self.l("Modifier l’ID Riot ou la région efface les statistiques de ce profil sur le PC.","Changing the Riot ID or region clears cached stats for this profile.")
            })
        ]
        .spacing(16)
        .into()
    }
    fn copy_row(&self, a: &Account) -> El<'static> {
        let mut line = row![].spacing(10);
        if !a.username.is_empty() {
            line = line.push(action(
                self.l("Copier l’identifiant", "Copy username"),
                Msg::Copy(a.id.clone(), false),
                0,
            ));
        }
        if !a.password.is_empty() {
            line = line.push(action(
                self.l("Copier le mot de passe", "Copy password"),
                Msg::Copy(a.id.clone(), true),
                0,
            ));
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
                (SEA, MINT, self.l("Victoire", "Victory"))
            } else {
                (0x3B202D, ROSE, self.l("Défaite", "Defeat"))
            };
            let line = row![
                container(chip(score, fg, bg)).width(90),
                container(h(&m.champion, 15)).width(Fill),
                container(sub(self.tr(&m.queue))).width(Fill),
                container(label(
                    format!("{} / {} / {}", m.kills, m.deaths, m.assists),
                    15,
                    HI,
                    true
                ))
                .width(130),
                container(sub(format!("{}m {}s", m.seconds / 60, m.seconds % 60))).width(98),
                sub(self.date(&m.ended))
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
                self.l("Aucune partie enregistrée. Synchronisez ce profil pour charger les parties récentes.","No matches saved yet. Sync to load your most recent games."),
            ));
        }
        let mut summary = column![
            row![
                self.avatar(a),
                column![h(title(a), 21), sub(riot_id(a))]
                    .width(Fill)
                    .spacing(3),
                self.status(a),
                action(self.l("Modifier", "Edit"), Msg::Edit, 0),
                action(
                    if a.submit_login {
                        self.l("Connexion", "Sign in")
                    } else if a.autofill {
                        self.l("Remplir le formulaire", "Fill sign-in form")
                    } else {
                        self.l("Jouer", "Play League")
                    },
                    Msg::Pick(a.id.clone()),
                    1
                )
            ]
            .align_y(Center)
            .spacing(12),
            row![
                self.badge(a),
                column![
                    sub(self.l("Solo / Duo", "Solo Queue")),
                    h(self.tr(&rank(a)), 17)
                ]
                .spacing(5)
                .width(Fill),
                column![
                    sub(self.l("20 dernières parties", "Last 20 matches")),
                    h(self.stats(a), 17)
                ]
                .spacing(5)
                .width(Fill),
                column![
                    sub(self.l("Dernière synchro", "Last sync")),
                    h(self.date(&a.last_sync), 17)
                ]
                .spacing(5)
                .width(Fill)
            ]
            .spacing(20)
        ]
        .spacing(20);
        if !a.last_played.is_empty() {
            summary = summary.push(sub(format!(
                "{}   ·   {}",
                self.l("Dernier lancement", "Last launch"),
                self.date(&a.last_played)
            )));
        }
        if !a.username.is_empty() || !a.password.is_empty() {
            summary = summary.push(self.copy_row(a));
        }
        summary = summary.push(self.remember_option(a));
        if let Some(Err(e)) = self.live.get(&a.id) {
            summary = summary.push(label(self.tr(e), 14, GOLD, false));
        }
        column![
            row![
                action(
                    self.l("Retour aux comptes", "Back to accounts"),
                    Msg::Navigate(Page::Home),
                    0
                ),
                horizontal_space(),
                action(
                    self.l("Supprimer le compte", "Remove account"),
                    Msg::Navigate(Page::Delete),
                    2
                )
            ]
            .align_y(Center),
            tile(summary),
            row![
                h(self.l("Historique des parties", "Match history"), 22),
                horizontal_space(),
                action(
                    if self.syncing.contains(&a.id) {
                        self.l("Synchro…", "Syncing…")
                    } else {
                        self.l("Synchroniser", "Sync now")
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
            self.l("Vérification…", "Checking…")
        } else if self.key_denied {
            self.l("Accès refusé", "Access denied")
        } else if self.keys.accepted {
            self.l("Vérifiée", "Verified")
        } else if self.data.api_key.is_empty() {
            self.l("Sans clé", "No key")
        } else {
            self.l("Enregistrée", "Saved")
        };
        let keys=column![
            row![h(self.l("API Riot","Riot API"),19),chip(status,if self.key_denied{ROSE}else{BLUE},BORDER),horizontal_space(),action(self.l("Portail développeur","Open developer portal"),Msg::Portal,0),action(self.l("Coller et activer","Paste & activate"),Msg::PasteKey,1)].spacing(10).align_y(Center),
            row![input(self.l("Clé API","API key"),self.l("Collez votre clé API Riot","Paste your Riot API key"),&p.key,Field::Key,true),action(if self.validating{self.l("Vérification…","Checking…")}else{self.l("Vérifier la clé","Validate key")},Msg::Validate,0)].spacing(12).align_y(iced::Alignment::End),
            sub(self.l("Renouvelez la clé de développement toutes les 24 h sur le portail Riot. Copiez-la puis cliquez sur « Coller et activer » pour la vérifier, l’enregistrer et reprendre la synchronisation.","Renew the development key in Riot’s portal every 24 hours. Copy it, then use Paste & activate to verify, save and resume sync.")),
            checkbox(self.l("Ouvrir le portail une fois si Riot refuse la clé enregistrée","Open the portal once when Riot denies the saved key"),p.open_portal).on_toggle(Msg::AutoPortal).size(18).text_size(14),
            sub(self.l("Vérification au démarrage puis toutes les heures. Si la nouvelle clé est refusée, l’ancienne reste enregistrée.","Checks run at startup and hourly. A rejected replacement leaves your saved key unchanged."))
        ].spacing(12);
        let keys = keys.push(
            checkbox(
                self.l(
                    "Synchroniser tous les comptes au démarrage de League Desk",
                    "Sync all accounts when League Desk starts",
                ),
                p.auto_sync,
            )
            .on_toggle(Msg::AutoSync)
            .size(18)
            .text_size(14),
        );
        let path = self
            .detected_path
            .as_deref()
            .unwrap_or(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
        let game = column![
            row![
                h(
                    self.l("Lancement et suivi en direct", "Launcher and live tracking"),
                    19
                ),
                horizontal_space(),
                action(
                    self.l("Créer un raccourci Bureau", "Create desktop shortcut"),
                    Msg::Shortcut,
                    0
                )
            ]
            .align_y(Center),
            row![
                container(input(
                    self.l("Délai de connexion (s)", "Sign-in timeout (s)"),
                    "25",
                    &p.timeout,
                    Field::Timeout,
                    false
                ))
                .width(190),
                sub(self.l(
                    "De 10 à 60 secondes. Gardez le formulaire Riot au premier plan.",
                    "10 to 60 seconds. Keep the Riot form in the foreground."
                ))
            ]
            .spacing(16)
            .align_y(Center),
            checkbox(
                self.l(
                    "Afficher le sélecteur de comptes au démarrage de League",
                    "Show the account picker when League starts"
                ),
                p.watch
            )
            .on_toggle(Msg::ToggleWatch)
            .size(18)
            .text_size(15),
            checkbox(
                self.l(
                    "Ouvrir le suivi en direct au début d’une partie",
                    "Open the companion when a game starts"
                ),
                p.companion
            )
            .on_toggle(Msg::ToggleCompanion)
            .size(18)
            .text_size(15),
            row![
                input(
                    self.l(
                        "Chemin du client Riot  ·  vide pour la détection automatique",
                        "Riot Client path  ·  leave blank for automatic detection"
                    ),
                    path,
                    &p.path,
                    Field::Path,
                    false
                ),
                container(input(
                    self.l("Intervalle de suivi (s)", "Poll interval (seconds)"),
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
        let update: El<'static> = if self.checking_updates {
            chip(self.l("Vérification…", "Checking…"), BLUE, 0x20324D)
        } else if let Some(tag) = &self.available_update {
            action(
                format!("{} {tag}", self.l("Voir la version", "View release")),
                Msg::OpenRelease,
                5,
            )
        } else {
            action(
                self.l("Vérifier sur GitHub", "Check GitHub"),
                Msg::CheckUpdates,
                0,
            )
        };
        let updates = row![
            column![
                h(self.l("Mises à jour", "Updates"), 18),
                sub(concat!("League Desk   ·   ", env!("CARGO_PKG_VERSION")))
            ]
            .spacing(4),
            horizontal_space(),
            update,
        ]
        .align_y(Center);
        let mut page = column![
            row![
                h(self.l("Paramètres", "Settings"), 28),
                horizontal_space(),
                action(self.l("Enregistrer", "Save settings"), Msg::SaveSettings, 1)
            ]
            .align_y(Center),
            tile(keys),
            tile(updates),
            tile(game)
        ]
        .spacing(16);
        if self.data.accounts.is_empty() && self.legacy.is_file() {
            page = page.push(action(
                self.l("Importer mes anciens comptes", "Import previous accounts"),
                Msg::Navigate(Page::Import),
                0,
            ));
        }
        page.push(sub(
            self.l("Riot Games ne soutient pas League Desk. Ce projet indépendant ne reflète pas les opinions de Riot Games ou de ses partenaires. Riot Games et ses propriétés associées sont des marques de Riot Games, Inc.","League Desk is independent of Riot Games. Riot does not endorse this project or share responsibility for its views. Riot Games and related properties are trademarks of Riot Games, Inc."),
        ))
        .into()
    }
    fn confirm(&self, import: bool) -> El<'_> {
        let (heading, info, msg, button_name) = if import {
            (self.l("Importer vos anciens comptes ?","Import your previous accounts?").to_string(),self.l("Les profils, identifiants, historiques et paramètres seront copiés dans le coffre-fort chiffré. La base d’origine restera en clair. Une clé enregistrée active les requêtes vers l’API Riot.","This copies your accounts, credentials, history and settings into the encrypted vault. The original database will still contain unencrypted data. A saved key enables Riot API requests."),Msg::Import,self.l("Importer les comptes","Import accounts"))
        } else {
            (format!("{} {} ?",self.l("Supprimer","Remove"),self.account(&self.selected).map(title).unwrap_or_default()),self.l("Le profil local, ses identifiants et son historique seront définitivement supprimés. Votre compte Riot restera intact.","This permanently removes the local profile, its sign-in details and saved match history. Your Riot account is unaffected."),Msg::ConfirmDelete,self.l("Supprimer le compte","Remove account"))
        };
        tile(
            column![
                h(heading, 24),
                sub(info),
                row![
                    action(
                        self.l("Annuler", "Cancel"),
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
                self.l("Saisie et demande de connexion uniques activées. Utilisez Modifier pour les changer.","Autofill and one sign-in request enabled. Change this in Edit.")
            } else {
                self.l(
                    "Saisie automatique activée. Confirmez la connexion dans le client Riot.",
                    "Autofill enabled. Confirm sign-in yourself in Riot Client.",
                )
            });
        }
        let id = a.id.clone();
        column![
            checkbox(self.l("Lancement rapide avec la session Riot enregistrée","Quick launch with Riot’s remembered session"),self.data.remembered_id==a.id)
                .on_toggle(move |enabled|Msg::Remember(id.clone(),enabled)).size(18).text_size(14),
            sub(self.l("Activez cette option après avoir coché « Rester connecté » dans le client Riot. Un seul profil peut utiliser le lancement rapide. Vérifiez toujours l’ID Riot actif.","Enable only after choosing Stay Signed In for this account in Riot Client. One profile can use quick launch. Always check the active Riot ID."))
        ].spacing(6).into()
    }
    fn picker_view(&self) -> El<'_> {
        let mut list = column![
            row![
                brand(),
                horizontal_space(),
                action(self.l("Gestionnaire","Manager"), Msg::Navigate(Page::Home), 0)
            ]
            .align_y(Center),
            h(self.l("Choisissez votre compte","Choose your account"), 26),
            sub(self.l("Sélectionnez un profil ou appuyez sur 1 à 9. Déconnectez d’abord tout autre compte dans le client Riot.","Select a profile or press 1–9. Sign out of any other account in Riot Client first."))
        ]
        .spacing(14);
        if let Some(a) = self.account(&self.picked) {
            if let Some(until) = self.switch_until {
                let mut step = column![
                    label(self.l("CHANGEMENT DE COMPTE","SWITCH ACCOUNT"), 12, MINT, true),
                    h(riot_id(a), 19),
                    sub(self.l("Déconnectez-vous dans le client Riot et fermez League. Gardez le client Riot ouvert. Continuez après la déconnexion.","Sign out in Riot Client and close League. Keep Riot Client open. Continue only after signing out.")),
                    sub(format!("{} · {} s", self.l("Temps restant","Time remaining"), seconds_left(until)))
                ].spacing(12);
                step = if self.running {
                    step.push(label(
                        self.l(
                            "En attente de la fermeture de League…",
                            "Waiting for League to close…",
                        ),
                        14,
                        GOLD,
                        true,
                    ))
                } else {
                    step.push(action(
                        self.l("Continuer", "Continue"),
                        Msg::Pick(a.id.clone()),
                        1,
                    ))
                };
                return list
                    .push(tile(step))
                    .push(action(self.l("Annuler", "Cancel"), Msg::BackToPicker, 0))
                    .into();
            }
            return list
                .push(tile(
                    column![
                        row![
                            label(self.l("PROFIL SÉLECTIONNÉ","SELECTED PROFILE"), 12, MINT, true),
                            horizontal_space(),
                            action(self.l("Terminé","Done"), Msg::FinishPick, 1)
                        ]
                        .align_y(Center),
                        h(riot_id(a), 18),
                        self.copy_row(a),
                        if a.autofill{sub(self.l("Riot vérifie votre identité. Déconnectez-vous avant de choisir un autre compte.","Riot handles account verification. Sign out before choosing a different account."))}else{sub(self.tr(session::hint(session::route(
                            &self.data.remembered_id,
                            &a.id
                        ))))},
                        self.remember_option(a)
                    ]
                    .spacing(10),
                ))
                .push(action(self.l("Choisir un autre profil","Choose another profile"), Msg::BackToPicker, 0))
                .into();
        }
        for (i, a) in self.picker_accounts().into_iter().enumerate() {
            let line = row![
                self.avatar(a),
                column![
                    h(title(a), 17),
                    sub(riot_id(a)),
                    if a.autofill {
                        label(
                            if a.submit_login {
                                self.l("Saisie et connexion", "Autofill + sign in")
                            } else {
                                self.l("Saisie seule", "Autofill only")
                            },
                            13,
                            MINT,
                            true,
                        )
                    } else if self.data.remembered_id == a.id {
                        label(self.l("Lancement rapide", "Quick launch"), 13, MINT, true)
                    } else {
                        label(self.tr(&rank(a)), 13, BLUE, true)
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
            list = list.push(action(
                self.l("Ajouter votre premier compte", "Add your first account"),
                Msg::New,
                1,
            ));
        }
        list.push(action(
            self.l("Paramètres du lanceur", "Launcher settings"),
            Msg::Navigate(Page::Settings),
            0,
        ))
        .into()
    }
    fn roster(&self, game: &Live) -> El<'static> {
        let mut list = column![].spacing(10);
        let count: usize = game.teams.iter().map(|t| t.players.len()).sum();
        list = list.push(
            row![
                chip(self.tr(&game.queue), MINT, SEA),
                label(
                    format!(
                        "{}  ·  {} {}",
                        game.champion,
                        count,
                        self.l("joueurs", "players")
                    ),
                    13,
                    SOFT,
                    false
                ),
                horizontal_space(),
                label(self.l("RANG SOLO", "SOLO RANK"), 11, SOFT, true)
            ]
            .spacing(10)
            .align_y(Center),
        );
        for team in &game.teams {
            let mine = team.players.iter().any(|p| p.is_me);
            let (fg, bg) = if mine {
                (MINT, 0x103036)
            } else {
                (BLUE, 0x1B2B4A)
            };
            let title = match team.id {
                None => self.l("Participants", "Participants").to_owned(),
                Some(_) if mine => self.l("Mon équipe", "My team").to_owned(),
                Some(_) if game.teams.len() == 2 => {
                    self.l("Équipe adverse", "Opposing team").to_owned()
                }
                Some(id) => format!("{} {id}", self.l("Équipe", "Team")),
            };
            let mut rows = column![row![
                label(title, 15, fg, true),
                horizontal_space(),
                label(team.players.len().to_string(), 13, fg, true)
            ]
            .align_y(Center)]
            .spacing(6);
            for p in &team.players {
                let name = if p.is_me {
                    self.l("Vous", "You").into()
                } else if p.bot || p.name == "Hidden player" {
                    self.tr(&p.name)
                } else {
                    short(&p.name, 20)
                };
                let mut details = column![label(
                    &p.champion,
                    14,
                    if p.is_me { MINT } else { HI },
                    true
                )]
                .width(FillPortion(5));
                if !p.spells.is_empty() {
                    details = details.push(label(
                        p.spells
                            .iter()
                            .map(|s| self.tr(s))
                            .collect::<Vec<_>>()
                            .join(" · "),
                        11,
                        SOFT,
                        false,
                    ));
                }
                let line = row![
                    details,
                    container(label(name, 13, if p.is_me { MINT } else { SOFT }, p.is_me))
                        .width(FillPortion(4)),
                    container(label(
                        self.tr(&p.rank),
                        13,
                        if p.rank == "Unranked" || p.rank == "—" {
                            SOFT
                        } else {
                            fg
                        },
                        true
                    ))
                    .align_right(98)
                ]
                .spacing(7)
                .align_y(Center);
                rows = rows.push(
                    container(line)
                        .padding([4, 8])
                        .style(|_| surface(TOP, TOP, 7.)),
                );
            }
            list = list.push(
                container(rows)
                    .width(Fill)
                    .padding(12)
                    .style(move |_| gradient(bg, PANEL, BORDER)),
            );
        }
        list.into()
    }
    fn companion_view(&self) -> El<'_> {
        let demo = self.demo;
        let mut page = column![row![
            h(self.l("En direct", "Live scout"), 24),
            horizontal_space(),
            action(
                if demo.is_some() {
                    self.l("Quitter la démo", "Exit demo")
                } else {
                    self.l("Démo", "Demo")
                },
                Msg::Demo(if demo.is_some() { None } else { Some(0) }),
                0
            )
        ]
        .align_y(Center)]
        .spacing(12);
        if let Some(mode) = demo {
            let mut tabs = row![].spacing(6);
            for (i, title) in ["5v5", "ARAM", self.l("Arène", "Arena"), "Swarm"]
                .iter()
                .enumerate()
            {
                tabs = tabs.push(action(
                    *title,
                    Msg::Demo(Some(i)),
                    if mode == i { 5 } else { 0 },
                ));
            }
            return page
                .push(label(
                    self.l("DÉMO   /   Données fictives", "DEMO   /   Sample data"),
                    12,
                    GOLD,
                    true,
                ))
                .push(tabs)
                .push(self.roster(&scout::demo(mode)))
                .into();
        }
        if self.key_denied || self.data.api_key.is_empty() {
            let info = if self.key_denied {
                self.l(
                    "Suivi suspendu. Vérifiez la clé dans les paramètres.",
                    "Live checks paused. Check your key in Settings.",
                )
            } else {
                self.l("Ajoutez une clé API Riot, puis synchronisez vos profils. La démo fonctionne sans clé.","Add a Riot API key, then sync your profiles. The demo works without a key.")
            };
            return page
                .push(tile(
                    column![
                        h(self.l("Suivre une partie", "Track a game"), 19),
                        sub(info),
                        action(
                            self.l("Paramètres", "Settings"),
                            Msg::Navigate(Page::Settings),
                            1
                        )
                    ]
                    .spacing(12),
                ))
                .into();
        }
        if self.data.accounts.is_empty() {
            return page
                .push(action(
                    self.l("Ajouter un compte", "Add account"),
                    Msg::Navigate(Page::Home),
                    1,
                ))
                .into();
        }
        page = page.push(
            row![
                sub(format!(
                    "{} {} s",
                    self.l("Suivi toutes les", "Checks every"),
                    self.data.poll_seconds
                )),
                horizontal_space(),
                action(
                    if self.polling.is_empty() {
                        self.l("Actualiser", "Refresh")
                    } else {
                        self.l("Vérification…", "Checking…")
                    },
                    Msg::Refresh,
                    0
                )
            ]
            .align_y(Center),
        );
        let mut accounts = self.sorted();
        accounts.sort_by_key(|a| !matches!(self.live.get(&a.id), Some(Ok(Some(_)))));
        for a in accounts {
            let top = row![h(title(a), 16), horizontal_space(), self.status(a)].align_y(Center);
            match self.live.get(&a.id) {
                Some(Ok(Some(game))) => page = page.push(top).push(self.roster(game)),
                Some(Err(e)) => {
                    page = page.push(tile(
                        column![top, label(self.tr(e), 13, GOLD, false)].spacing(6),
                    ))
                }
                _ if a.puuid.is_empty() && a.live_enabled => {
                    page = page.push(tile(
                        column![
                            top,
                            action(
                                self.l("Synchroniser", "Sync account"),
                                Msg::Sync(a.id.clone()),
                                0
                            )
                        ]
                        .spacing(8),
                    ))
                }
                _ => {
                    page = page.push(
                        container(top)
                            .padding(12)
                            .width(Fill)
                            .style(|_| surface(PANEL, BORDER, 10.)),
                    )
                }
            }
        }
        page.push(sub(self.l(
            "Les groupes et joueurs visibles dépendent des données Riot. TFT est exclu.",
            "Groups and visible players depend on Riot data. TFT is excluded.",
        )))
        .into()
    }
}
