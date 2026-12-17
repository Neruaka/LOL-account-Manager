//! Search and keyboard navigation operate on the exact same order as the cards.
//! Selecting a row delegates to the existing, explicit launch flow.
use super::*;
use iced::keyboard::{key::Named, Key};
use iced::widget::column;

const SEARCH: &str = "profile-picker-search";
const LIST: &str = "profile-picker-results";
const HEIGHT: u16 = 108;
const GAP: u16 = 8;

fn matches(a: &Account, query: &str) -> bool {
    let words = query.to_lowercase();
    if words.trim().is_empty() {
        return true;
    }
    let fields = format!(
        "{} {}#{} {} {}",
        a.label,
        a.name,
        a.tag,
        a.region,
        a.matches.first().map_or("", |m| m.champion.as_str())
    )
    .to_lowercase();
    words.split_whitespace().all(|word| fields.contains(word))
}

fn scroll(index: usize) -> Task<Msg> {
    scrollable::scroll_to(
        scrollable::Id::new(LIST),
        scrollable::AbsoluteOffset {
            x: 0.,
            y: index.saturating_sub(1) as f32 * f32::from(HEIGHT + GAP),
        },
    )
}

impl Desk {
    fn picker_results(&self) -> Vec<&Account> {
        self.picker_accounts()
            .into_iter()
            .filter(|a| matches(a, &self.picker_query))
            .collect()
    }

    pub(crate) fn picker_filter(&mut self, value: String) -> Task<Msg> {
        self.picker_query = value;
        self.picker_cursor = 0;
        scroll(0)
    }

    pub(crate) fn picker_pin(&mut self, id: String) -> Task<Msg> {
        if self.picker.is_none() || !self.picked.is_empty() || self.filling.is_some() {
            return Task::none();
        }
        let task = self.update(Msg::Favorite(id.clone()));
        self.picker_cursor = self
            .picker_results()
            .iter()
            .position(|a| a.id == id)
            .unwrap_or_default();
        Task::batch([task, scroll(self.picker_cursor)])
    }

    pub(crate) fn picker_key(&mut self, key: Key) -> Task<Msg> {
        let Some(id) = self.picker else {
            return Task::none();
        };
        if key == Key::Named(Named::Escape) {
            return window::close(id);
        }
        if !self.picked.is_empty() || self.filling.is_some() {
            return Task::none();
        }
        if key == Key::Named(Named::Tab) || matches!(&key, Key::Character(c) if c.as_str() == "/") {
            return text_input::focus(text_input::Id::new(SEARCH));
        }
        let profiles = self.picker_results();
        let count = profiles.len();
        if count == 0 {
            return Task::none();
        }
        let cursor = self.picker_cursor.min(count - 1);
        self.picker_cursor = match key {
            Key::Named(Named::ArrowDown) => (cursor + 1) % count,
            Key::Named(Named::ArrowUp) => (cursor + count - 1) % count,
            Key::Named(Named::Home) => 0,
            Key::Named(Named::End) => count - 1,
            Key::Named(Named::Enter) => return self.update(Msg::Pick(profiles[cursor].id.clone())),
            Key::Named(Named::F2) => return self.picker_pin(profiles[cursor].id.clone()),
            // TextInput consumes typed digits. Only ignored events arrive here.
            Key::Character(c) => {
                if let Ok(n @ 1..=9) = c.parse::<usize>() {
                    if let Some(a) = profiles.get(n - 1) {
                        return self.update(Msg::Pick(a.id.clone()));
                    }
                }
                return Task::none();
            }
            _ => return Task::none(),
        };
        scroll(self.picker_cursor)
    }

    fn picker_card(&self, a: &Account, i: usize, active: bool) -> El<'static> {
        let (fg, _) = accent(a);
        let mut name = row![h(short(&title(a), 16), 16), horizontal_space()].align_y(Center);
        let mode = if a.autofill {
            if a.submit_login {
                self.l("Saisie et connexion", "Autofill + sign in")
            } else {
                self.l("Saisie seule", "Autofill only")
            }
        } else if self.data.remembered_id == a.id {
            self.l("Lancement rapide", "Quick launch")
        } else {
            ""
        };
        if !mode.is_empty() {
            name = name.push(label(mode, 12, MINT, true));
        }
        let mut ranked = row![label(
            self.tr(&rank(a)).replace("   ·   ", " · "),
            13,
            fg,
            true
        )]
        .spacing(12);
        if let Some(diff) = crate::progress::last_delta(a) {
            let color = if diff > 0 {
                MINT
            } else if diff < 0 {
                ROSE
            } else {
                SOFT
            };
            ranked = ranked.push(label(
                format!("{diff:+} {}", self.l("PL", "LP")),
                13,
                color,
                true,
            ));
        }
        let last: El<'static> = if let Some(m) = a.matches.first() {
            let date = if chrono::DateTime::parse_from_rfc3339(&m.ended).is_ok() {
                self.date(&m.ended)
            } else {
                "—".into()
            };
            row![
                label(short(&m.champion, 18), 13, HI, true),
                label(
                    if m.win {
                        self.l("Victoire", "Win")
                    } else {
                        self.l("Défaite", "Loss")
                    },
                    12,
                    if m.win { MINT } else { ROSE },
                    true
                ),
                horizontal_space(),
                label(date, 12, SOFT, false),
            ]
            .spacing(7)
            .align_y(Center)
            .into()
        } else {
            label(
                self.l("Aucune partie enregistrée", "No recorded games"),
                13,
                SOFT,
                false,
            )
        };
        let shortcut: El<'static> = if i < 9 {
            chip(
                (i + 1).to_string(),
                if active { MINT } else { HI },
                if active { SEA } else { BORDER },
            )
        } else {
            glyph("\u{E768}", 14, if active { MINT } else { SOFT })
        };
        let details = column![name, label(riot_id(a), 12, SOFT, false), ranked, last,]
            .spacing(4)
            .width(Fill);
        let card = button(
            row![container(shortcut).center_x(30), self.avatar(a), details,]
                .spacing(12)
                .align_y(Center),
        )
        .on_press(Msg::Pick(a.id.clone()))
        .width(Fill)
        .height(HEIGHT)
        .padding([10, 12])
        .style(move |theme, state| {
            let mut s = style(4)(theme, state);
            if active {
                s.background = Some(col(0x102C34).into());
                s.border = edge(MINT, 10.);
            }
            s
        });
        let star = button(glyph(
            if a.favorite { "\u{E735}" } else { "\u{E734}" },
            18,
            if a.favorite { GOLD } else { SOFT },
        ))
        .style(style(3))
        .padding(10)
        .on_press(Msg::PickerPin(a.id.clone()));
        row![card, star].spacing(8).align_y(Center).into()
    }

    pub(super) fn picker_view(&self) -> El<'_> {
        if self.account(&self.picked).is_some() {
            return scrollable(container(self.selected_profile()).width(Fill).padding(22))
                .height(Fill)
                .into();
        }
        let profiles = self.picker_results();
        let count = profiles.len();
        let selected = self.picker_cursor.min(count.saturating_sub(1));
        let search = text_input(
            self.l(
                "Profil, Riot ID, région ou dernier champion",
                "Profile, Riot ID, region or last champion",
            ),
            &self.picker_query,
        )
        .id(text_input::Id::new(SEARCH))
        .on_input(Msg::PickerFilter)
        .on_submit(Msg::PickerSubmit)
        .padding(11)
        .size(15)
        .style(|theme, s| {
            let mut st = text_input::default(theme, s);
            st.background = col(PANEL).into();
            st.value = col(HI);
            st.placeholder = col(SOFT);
            st.border = edge(
                if s == text_input::Status::Focused {
                    MINT
                } else {
                    BORDER
                },
                9.,
            );
            st
        });
        let mut find = row![search].spacing(8).align_y(Center);
        if !self.picker_query.is_empty() {
            find = find.push(action(
                self.l("Effacer", "Clear"),
                Msg::PickerFilter(String::new()),
                0,
            ));
        }
        let mut cards = column![].spacing(GAP).width(Fill);
        for (i, a) in profiles.into_iter().enumerate() {
            cards = cards.push(self.picker_card(a, i, i == selected));
        }
        if self.data.accounts.is_empty() {
            cards = cards.push(action(
                self.l("Ajouter votre premier compte", "Add your first account"),
                Msg::New,
                1,
            ));
        } else if count == 0 {
            cards = cards.push(tile(sub(self.l(
                "Aucun profil trouvé. Modifiez la recherche.",
                "No profile found. Try another search.",
            ))));
        }
        let list = scrollable(
            container(cards)
                .width(Fill)
                .padding(iced::Padding::default().right(11.)),
        )
        .id(scrollable::Id::new(LIST))
        .height(Fill);
        column![
            row![
                brand(),
                horizontal_space(),
                action(
                    self.l("Gestionnaire", "Manager"),
                    Msg::Navigate(Page::Home),
                    0
                )
            ]
            .align_y(Center),
            row![
                h(self.l("Choisissez votre compte", "Choose your account"), 24),
                chip(count.to_string(), MINT, SEA)
            ]
            .spacing(12)
            .align_y(Center),
            label(
                self.l(
                    "Déconnectez d’abord tout autre compte dans le client Riot.",
                    "Sign out of any other account in Riot Client first."
                ),
                13,
                SOFT,
                false
            ),
            find,
            list,
            row![
                column![
                    label(
                        self.l(
                            "↑ ↓  Choisir    Entrée  Jouer    1–9  Accès direct",
                            "↑ ↓  Select    Enter  Play    1–9  Quick select"
                        ),
                        12,
                        HI,
                        true
                    ),
                    label(
                        self.l(
                            "Tab  Recherche    F2  Favori    Échap  Fermer",
                            "Tab  Search    F2  Favorite    Esc  Close"
                        ),
                        12,
                        SOFT,
                        false
                    ),
                ]
                .spacing(4)
                .width(Fill),
                action(
                    self.l("Paramètres", "Settings"),
                    Msg::Navigate(Page::Settings),
                    0
                ),
            ]
            .spacing(8)
            .align_y(Center)
        ]
        .spacing(11)
        .padding(18)
        .height(Fill)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Desk {
        let accounts = ["EUW1", "NA1", "EUW1"]
            .into_iter()
            .enumerate()
            .map(|(i, region)| Account {
                id: i.to_string(),
                name: format!("Player {i}"),
                tag: "TEST".into(),
                label: format!("Sample {i}"),
                region: region.into(),
                matches: vec![model::Match {
                    champion: if i == 0 { "Evelynn" } else { "Ahri" }.into(),
                    ..Default::default()
                }],
                favorite: i == 2,
                ..Default::default()
            })
            .collect();
        let data = Data {
            accounts,
            ..Default::default()
        };
        let mut d = create_desk(
            Store::open(std::path::Path::new(":memory:")).unwrap(),
            Default::default(),
            data,
            mpsc::channel().1,
        );
        d.picker = Some(Id::unique());
        d
    }

    #[test]
    fn picker_search_is_independent_and_uses_visible_fields() {
        let mut d = fixture();
        d.search = "keep".into();
        assert_eq!(d.picker_results()[0].id, "2");
        let _ = d.picker_filter("player 0#test euw1 EVE".into());
        assert_eq!(d.picker_results().len(), 1);
        assert_eq!(d.picker_results()[0].id, "0");
        assert_eq!(d.search, "keep");
        let _ = d.picker_filter("none".into());
        assert!(d.picker_results().is_empty());
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 0);
    }

    #[test]
    fn picker_wraps_and_pins_without_launching() {
        let mut d = fixture();
        let _ = d.picker_key(Key::Named(Named::ArrowUp));
        assert_eq!(d.picker_cursor, 2);
        let _ = d.picker_key(Key::Named(Named::F2));
        assert!(d.account("1").unwrap().favorite);
        assert_eq!(d.picker_results()[d.picker_cursor].id, "1");
        let _ = d.picker_filter("ahri".into());
        assert_eq!(d.picker_cursor, 0);
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 1);
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 0);
        assert!(d.picked.is_empty());
    }
}
