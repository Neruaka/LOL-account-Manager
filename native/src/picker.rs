//! Search and keyboard navigation operate on the exact same order as the cards.
//! Selecting a row delegates to the existing, explicit launch flow.
use super::*;
use iced::keyboard::{key::Named, Key};
use iced::widget::column;

const SEARCH: &str = "profile-picker-search";
const LIST: &str = "profile-picker-results";
const HEIGHT: u16 = 108;
const GAP: u16 = 8;

struct Entry<'a> {
    account: &'a Account,
    performance: Option<(stats::Totals, Option<i64>)>,
}

fn scroll(index: usize) -> Task<Msg> {
    scrollable::scroll_to(
        scrollable::Id::new(LIST),
        scrollable::AbsoluteOffset {
            x: 0.,
            // A short window with the champion controls may fit only one card.
            y: index as f32 * f32::from(HEIGHT + GAP),
        },
    )
}

impl Desk {
    fn picker_results(&self) -> Vec<Entry<'_>> {
        let accounts = self.picker_accounts();
        if self.picker_champion {
            return stats::picker_rank(
                accounts,
                &self.picker_query,
                self.picker_days,
                self.picker_min,
            )
            .into_iter()
            .map(|(account, totals, last)| Entry {
                account,
                performance: Some((totals, last)),
            })
            .collect();
        }
        let query = self.picker_query.trim().to_lowercase();
        accounts
            .into_iter()
            .filter(|a| {
                if query.is_empty() {
                    return true;
                }
                let champion = a.matches.first().map_or("", |m| m.champion.as_str());
                let fields = format!("{} {champion}", self.profile_search_fields(a)).to_lowercase();
                query.split_whitespace().all(|word| fields.contains(word))
            })
            .map(|account| Entry {
                account,
                performance: None,
            })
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
            .position(|entry| entry.account.id == id)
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
            Key::Named(Named::Enter) => {
                return self.update(Msg::Pick(profiles[cursor].account.id.clone()))
            }
            Key::Named(Named::F2) => return self.picker_pin(profiles[cursor].account.id.clone()),
            // TextInput consumes typed digits. Only ignored events arrive here.
            Key::Character(c) => {
                if let Ok(n @ 1..=9) = c.parse::<usize>() {
                    if let Some(a) = profiles.get(n - 1) {
                        return self.update(Msg::Pick(a.account.id.clone()));
                    }
                }
                return Task::none();
            }
            _ => return Task::none(),
        };
        scroll(self.picker_cursor)
    }

    fn champion_controls(&self) -> El<'static> {
        let mut line = row![].spacing(5).align_y(Center);
        for days in [0, 7, 30, 90] {
            let caption = if days == 0 {
                self.l("Tout", "All").to_owned()
            } else {
                format!("{days} {}", self.l("j", "d"))
            };
            let selected = days == self.picker_days;
            line = line.push(
                button(label(caption, 13, if selected { MINT } else { HI }, true))
                    .padding([7, 10])
                    .style(style(if selected { 5 } else { 4 }))
                    .on_press(Msg::PickerDays(days)),
            );
        }
        line.push(horizontal_space())
            .push(label(self.l("Parties min.", "Min. games"), 13, SOFT, true))
            .push(
                pick_list([1, 5, 10, 20, 50], Some(self.picker_min), Msg::PickerMin)
                    .text_size(14)
                    .padding([7, 10])
                    .width(78),
            )
            .into()
    }

    fn champion_suggestions(&self) -> El<'static> {
        let names = stats::champions(&self.data.accounts);
        let query = stats::key(&self.picker_query);
        if names.is_empty() {
            return tile(sub(self.l(
                "Synchronisez un profil pour retrouver ses champions.",
                "Sync a profile to see its champions.",
            )));
        }
        if names.iter().any(|name| stats::key(name) == query) {
            return tile(sub(self.l(
                "Aucune partie sur cette période. Essayez « Tout ».",
                "No games in this period. Try All.",
            )));
        }
        let mut suggestions = column![sub(self.l(
            "Choisissez un champion enregistré",
            "Choose a recorded champion"
        ))]
        .spacing(6);
        let mut found = false;
        for name in names
            .into_iter()
            .filter(|name| stats::key(name).contains(&query))
        {
            found = true;
            suggestions = suggestions.push(
                button(h(name, 14))
                    .style(style(4))
                    .padding([8, 12])
                    .width(Fill)
                    .on_press(Msg::PickerFilter(name.to_owned())),
            );
        }
        if !found {
            return tile(sub(self.l(
                "Aucun champion trouvé dans l’historique.",
                "No matching champion in recorded games.",
            )));
        }
        suggestions.into()
    }

    fn picker_performance(&self, t: stats::Totals, last: Option<i64>) -> El<'static> {
        let date = last
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
            .map(|dt| {
                dt.with_timezone(&chrono::Local)
                    .format(self.l("%d/%m/%y", "%d %b %Y"))
                    .to_string()
            })
            .unwrap_or_else(|| "—".into());
        let ratio = match t.kda() {
            Some(v) if v.is_infinite() => "∞".into(),
            Some(v) if self.data.english => format!("{v:.2}"),
            Some(v) => format!("{v:.2}").replace('.', ","),
            None => "—".into(),
        };
        let eligible = t.games >= self.picker_min;
        let games = if t.games == 1 {
            self.l("partie", "game")
        } else {
            self.l("parties", "games")
        };
        column![
            row![
                label(
                    stats::rate(t.wins, t.games, self.data.english),
                    13,
                    if eligible { MINT } else { SOFT },
                    true
                ),
                label(format!("{} {games}", t.games), 13, HI, false),
                label(format!("KDA {ratio}"), 13, HI, false)
            ]
            .spacing(13)
            .align_y(Center),
            row![
                label(
                    format!("{} {date}", self.l("Dernière", "Last")),
                    12,
                    SOFT,
                    false
                ),
                horizontal_space(),
                label(
                    if eligible {
                        ""
                    } else {
                        self.l("Hors classement", "Below minimum")
                    },
                    12,
                    GOLD,
                    true
                )
            ]
            .align_y(Center)
        ]
        .spacing(4)
        .into()
    }

    fn picker_card(&self, entry: Entry<'_>, i: usize, active: bool) -> El<'static> {
        let a = entry.account;
        let (fg, _) = accent(a);
        let mut name =
            row![h(short(&self.profile_name(a), 16), 16), horizontal_space()].align_y(Center);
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
        let subtitle = self.profile_subtitle(a);
        let mut details = column![name, label(subtitle, 12, SOFT, false)]
            .spacing(4)
            .width(Fill);
        if let Some((totals, last)) = entry.performance {
            details = details.push(self.picker_performance(totals, last));
        } else {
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
            details = details.push(ranked).push(last);
        }
        let shortcut: El<'static> = if i < 9 {
            chip(
                (i + 1).to_string(),
                if active { MINT } else { HI },
                if active { SEA } else { BORDER },
            )
        } else {
            glyph("\u{E768}", 14, if active { MINT } else { SOFT })
        };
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
            if self.picker_champion {
                self.l("Nom du champion", "Champion name")
            } else if self.data.streamer {
                self.l(
                    "Alias, région ou dernier champion",
                    "Alias, region or last champion",
                )
            } else {
                self.l(
                    "Profil, Riot ID, région ou dernier champion",
                    "Profile, Riot ID, region or last champion",
                )
            },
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
        let mut controls = column![find].spacing(9);
        if self.picker_champion {
            controls = controls.push(self.champion_controls());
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
        } else if count == 0 && self.picker_champion {
            cards = cards.push(self.champion_suggestions());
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
                h(
                    if self.picker_champion {
                        self.l("Par champion", "By champion")
                    } else {
                        self.l("Choisissez votre compte", "Choose your account")
                    },
                    22
                ),
                chip(count.to_string(), MINT, SEA),
                horizontal_space(),
                action(
                    if self.picker_champion {
                        self.l("Par profil", "By profile")
                    } else {
                        self.l("Par champion", "By champion")
                    },
                    Msg::PickerChampion(!self.picker_champion),
                    4
                )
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
            controls,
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
        assert_eq!(d.picker_results()[0].account.id, "2");
        let _ = d.picker_filter("player 0#test euw1 EVE".into());
        assert_eq!(d.picker_results().len(), 1);
        assert_eq!(d.picker_results()[0].account.id, "0");
        assert_eq!(d.search, "keep");
        let _ = d.picker_filter("none".into());
        assert!(d.picker_results().is_empty());
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 0);
    }

    #[test]
    fn streamer_picker_matches_alias_region_and_champions_only() {
        let mut d = fixture();
        d.data.streamer = true;
        d.data.accounts[0].record.capture(&[model::Match {
            id: "demo".into(),
            champion: "Evelynn".into(),
            ..Default::default()
        }]);
        for (english, alias) in [(false, "compte 01"), (true, "account 01")] {
            d.data.english = english;
            for query in ["sample", "player", "test", "player 0#test"] {
                let _ = d.picker_filter(query.into());
                assert!(d.picker_results().is_empty());
            }
            let _ = d.picker_filter(format!("{alias} euw1 EVE"));
            assert_eq!(d.picker_results().len(), 1);
            assert_eq!(d.picker_results()[0].account.id, "0");
            let _ = d.update(Msg::PickerChampion(true));
            let _ = d.picker_filter("Evelynn".into());
            assert_eq!(d.picker_results()[0].account.id, "0");
            let _ = d.update(Msg::PickerChampion(false));
        }
        assert!(d.picked.is_empty());
    }

    #[test]
    fn champion_keys_follow_threshold_order_and_reset_on_filter_change() {
        let mut d = fixture();
        for (index, games) in [(1, 50), (2, 1)] {
            let rows = (0..games)
                .map(|i| model::Match {
                    id: format!("demo-{i}"),
                    champion: "Ahri".into(),
                    win: i < 30,
                    ..Default::default()
                })
                .collect::<Vec<_>>();
            d.data.accounts[index].record.capture(&rows);
        }
        let _ = d.update(Msg::PickerChampion(true));
        let _ = d.picker_filter("ahr".into());
        assert!(d.picker_results().is_empty());
        let _ = d.picker_key(Key::Named(Named::Enter));
        assert!(d.picked.is_empty());
        let _ = d.picker_filter("ahri".into());
        assert_eq!(d.picker_results()[0].account.id, "1");
        let _ = d.picker_key(Key::Named(Named::End));
        assert_eq!(d.picker_results()[d.picker_cursor].account.id, "2");
        let _ = d.picker_key(Key::Named(Named::F2));
        assert!(!d.account("2").unwrap().favorite);
        let _ = d.update(Msg::PickerMin(1));
        assert_eq!(d.picker_cursor, 0);
        assert_eq!(d.picker_results()[0].account.id, "2");
        let _ = d.update(Msg::PickerDays(7));
        assert!(d.picker_results().is_empty());
        let _ = d.update(Msg::PickerChampion(false));
        assert!(d.picker_query.is_empty());
        assert_eq!(d.picker_results().len(), 3);
        assert!(d.picked.is_empty());
    }

    #[test]
    fn picker_wraps_and_pins_without_launching() {
        let mut d = fixture();
        let _ = d.picker_key(Key::Named(Named::ArrowUp));
        assert_eq!(d.picker_cursor, 2);
        let _ = d.picker_key(Key::Named(Named::F2));
        assert!(d.account("1").unwrap().favorite);
        assert_eq!(d.picker_results()[d.picker_cursor].account.id, "1");
        let _ = d.picker_filter("ahri".into());
        assert_eq!(d.picker_cursor, 0);
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 1);
        let _ = d.picker_key(Key::Named(Named::ArrowDown));
        assert_eq!(d.picker_cursor, 0);
        assert!(d.picked.is_empty());
    }
}
