//! Champion results use only games attributable to the selected champion.
//! Mastery is Riot's latest lifetime reading regardless of the match filters.
use super::*;
use crate::stats::{Filter, Totals};
use iced::widget::column;

#[derive(Clone, PartialEq, Eq)]
struct Choice(String, Filter);

impl std::fmt::Display for Choice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

fn menu(choices: Vec<Choice>, selected: &Filter, width: u16) -> El<'static> {
    let choice = choices.iter().find(|c| &c.1 == selected).cloned();
    pick_list(choices, choice, |v| Msg::Filter(v.1))
        .width(FillPortion(width))
        .text_size(14)
        .padding([9, 12])
        .style(|_, state| pick_list::Style {
            background: col(PANEL).into(),
            border: edge(
                if matches!(state, pick_list::Status::Active) {
                    BORDER
                } else {
                    MINT
                },
                9.,
            ),
            text_color: col(HI),
            placeholder_color: col(SOFT),
            handle_color: col(MINT),
        })
        .into()
}

fn ratio(totals: Totals, english: bool) -> String {
    match totals.kda() {
        Some(n) if n.is_infinite() => "∞".into(),
        Some(n) if english => format!("{n:.2}"),
        Some(n) => format!("{n:.2}").replace('.', ","),
        None => "—".into(),
    }
}

fn split_bar(t: Totals) -> El<'static> {
    // Limit the weight to iced's u16 layout range, even for large archives.
    let wins = (t.wins as u128 * 10000 / (t.games.max(1) as u128)) as u16;
    let mut bar = row![].spacing(3);
    for (weight, color) in [(wins, MINT), (10000 - wins, ROSE)] {
        if weight > 0 {
            bar = bar.push(
                container(horizontal_space())
                    .height(6)
                    .width(FillPortion(weight))
                    .style(move |_| surface(color, color, 3.)),
            );
        }
    }
    bar.into()
}

fn choose(name: &str) -> Msg {
    Msg::Input(Field::Champion, name.into())
}

impl Desk {
    pub(super) fn older_button(&self, a: &Account) -> El<'static> {
        if a.record.exhausted() {
            return chip(
                self.l("Fin de l’historique", "No earlier games"),
                SOFT,
                BORDER,
            );
        }
        let text = self.l("Parties précédentes", "Load earlier games");
        if self.syncing.contains(&a.id)
            || a.puuid.is_empty()
            || a.last_sync.is_empty()
            || self.data.api_key.is_empty()
            || self.key_denied
        {
            button(label(text, 14, SOFT, true))
                .padding([10, 13])
                .style(style(3))
                .into()
        } else {
            action(text, Msg::Older(a.id.clone()), 0)
        }
    }

    fn filters(&self) -> El<'static> {
        let f = &self.filter;
        let accounts = &self.data.accounts;
        let periods = [0, 7, 30, 90, 365]
            .into_iter()
            .map(|days| {
                let text = if days == 0 {
                    self.l("Toute période", "All time").to_owned()
                } else {
                    format!("{days} {}", self.l("derniers jours", "days"))
                };
                Choice(text, Filter { days, ..f.clone() })
            })
            .collect();
        let mut years = stats::seasons(accounts);
        if f.season != 0 && !years.contains(&f.season) {
            years.push(f.season);
        }
        let seasons = std::iter::once(0)
            .chain(years)
            .map(|season| {
                let text = if season == 0 {
                    self.l("Toutes les saisons", "All seasons").to_owned()
                } else {
                    format!("{} {season}", self.l("Saison", "Season"))
                };
                Choice(
                    text,
                    Filter {
                        season,
                        ..f.clone()
                    },
                )
            })
            .collect();
        let mut queues = stats::queues(accounts);
        if !f.queue.is_empty() && !queues.contains(&f.queue) {
            queues.push(f.queue.clone());
        }
        let modes = std::iter::once(String::new())
            .chain(queues)
            .map(|queue| {
                let text = if queue.is_empty() {
                    self.l("Tous les modes", "All modes").to_owned()
                } else {
                    self.tr(&queue)
                };
                Choice(text, Filter { queue, ..f.clone() })
            })
            .collect();
        let mut line = row![menu(periods, f, 5), menu(seasons, f, 5), menu(modes, f, 6)]
            .spacing(10)
            .align_y(Center);
        if *f != Filter::default() {
            line = line.push(action(
                self.l("Réinitialiser", "Reset"),
                Msg::Filter(Filter::default()),
                0,
            ));
        }
        line.into()
    }

    fn score(&self, t: Totals) -> String {
        format!(
            "{} {}   {} {}",
            t.wins,
            self.l("V", "W"),
            t.games - t.wins,
            self.l("D", "L")
        )
    }

    pub(super) fn champion_numbers(&self, a: &Account, name: &str) -> El<'static> {
        let t = a.record.stats(name, &self.filter);
        let mastery = match a.record.mastery(name) {
            Some(m) => format!(
                "{} {}  ·  {} pts",
                self.l("Maîtrise", "Mastery"),
                m.level,
                m.points
            ),
            None => self
                .l("Maîtrise indisponible", "Mastery unavailable")
                .to_owned(),
        };
        let mut body = column![row![
            label(short(name, 18), 14, HI, true),
            horizontal_space(),
            label(mastery, 12, GOLD, true)
        ]
        .spacing(8)
        .align_y(Center)]
        .spacing(9);
        if t.games > 0 {
            body = body
                .push(
                    row![
                        label(
                            format!("{} {}", t.games, self.l("parties", "games")),
                            13,
                            SOFT,
                            true
                        ),
                        horizontal_space(),
                        label(self.score(t), 13, HI, true),
                        label(
                            stats::rate(t.wins, t.games, self.data.english),
                            13,
                            MINT,
                            true
                        ),
                        label(
                            format!("{} KDA", ratio(t, self.data.english)),
                            13,
                            BLUE,
                            true
                        ),
                    ]
                    .align_y(Center)
                    .spacing(10),
                )
                .push(split_bar(t));
        } else {
            body = body.push(sub(self.l(
                "Aucun résultat détaillé pour ce champion.",
                "No detailed results for this champion.",
            )));
        }
        body.into()
    }

    fn champion_total(&self, name: &str) -> El<'static> {
        let accounts = &self.data.accounts;
        let t = stats::champion(accounts, name, &self.filter);
        let heading = |caption: &str, value: String, note: String, color| {
            column![
                label(caption, 11, color, true),
                h(value, 20),
                label(note, 12, SOFT, false)
            ]
            .spacing(5)
            .width(FillPortion(1))
        };
        let best = stats::best(accounts, name, &self.filter);
        let best_text = best
            .map(|a| short(&self.profile_name(a), 15))
            .unwrap_or_else(|| "—".into());
        let best_score = best
            .map(|a| {
                let values = a.record.stats(name, &self.filter);
                format!(
                    "{}  ·  {}",
                    stats::rate(values.wins, values.games, self.data.english),
                    self.score(values)
                )
            })
            .unwrap_or_else(|| self.l("Aucun résultat", "No results").to_owned());
        let full = row![
            self.portrait(name, 60.),
            heading(
                "CHAMPION",
                name.into(),
                format!("{} {}", t.games, self.l("parties", "games")),
                HI
            ),
            heading(
                self.l("VICTOIRES", "WIN RATE"),
                stats::rate(t.wins, t.games, self.data.english),
                self.score(t),
                MINT
            ),
            heading(
                "KDA",
                ratio(t, self.data.english),
                format!("{} / {} / {}", t.kills, t.deaths, t.assists),
                BLUE
            ),
            heading(
                self.l("MEILLEUR COMPTE", "BEST ACCOUNT"),
                best_text,
                best_score,
                GOLD
            )
        ]
        .spacing(12)
        .align_y(Center);
        container(full)
            .width(Fill)
            .padding(18)
            .style(|_| gradient(0x173E40, PANEL, 0x275254))
            .into()
    }

    fn champion_table(&self) -> El<'static> {
        let top = stats::top(&self.data.accounts, &self.filter);
        let mut list = column![row![
            h(self.l("Les 10 plus joués", "Top 10 by games"), 20),
            horizontal_space(),
            label(self.l("TOUS LES COMPTES", "ALL ACCOUNTS"), 11, SOFT, true)
        ]
        .align_y(Center)]
        .spacing(8);
        if top.is_empty() {
            return list
                .push(sub(self.l(
                    "Aucune partie détaillée pour cette sélection.",
                    "No detailed games for these filters.",
                )))
                .into();
        }
        let max = top[0].1.games;
        for (i, (name, t)) in top.into_iter().enumerate() {
            let dot = if i == 0 { GOLD } else { SOFT };
            let weight = ((t.games as u128 * 1000 / max as u128) as u16).max(1);
            let mut bar = row![container(horizontal_space())
                .height(5)
                .width(FillPortion(weight))
                .style(|_| surface(MINT, MINT, 3.))];
            if weight < 1000 {
                bar = bar.push(
                    container(horizontal_space())
                        .height(5)
                        .width(FillPortion(1000 - weight))
                        .style(|_| surface(BORDER, BORDER, 3.)),
                );
            }
            let cells = row![
                container(label(format!("{:02}", i + 1), 14, dot, true)).width(22),
                self.portrait(&name, 36.),
                container(h(&name, 16)).width(FillPortion(4)),
                column![
                    label(
                        format!("{} {}", t.games, self.l("parties", "games")),
                        13,
                        HI,
                        true
                    ),
                    bar
                ]
                .spacing(6)
                .width(FillPortion(4)),
                container(label(self.score(t), 13, SOFT, true)).width(90),
                container(label(
                    stats::rate(t.wins, t.games, self.data.english),
                    15,
                    MINT,
                    true
                ))
                .width(72),
                container(label(
                    format!("{} KDA", ratio(t, self.data.english)),
                    14,
                    BLUE,
                    true
                ))
                .width(80),
                glyph("\u{E76C}", 12, SOFT)
            ]
            .spacing(12)
            .align_y(Center);
            list = list.push(
                button(cells)
                    .style(style(4))
                    .width(Fill)
                    .padding([9, 14])
                    .on_press(choose(&name)),
            );
        }
        list.into()
    }

    fn champion_tiles(&self, names: &[&str]) -> El<'static> {
        let mut grid = column![].spacing(8);
        for group in names.chunks(4) {
            let mut line = row![].spacing(8);
            for name in group {
                line = line.push(
                    button(
                        row![self.portrait(name, 28.), h(*name, 14)]
                            .align_y(Center)
                            .spacing(8),
                    )
                    .padding([7, 9])
                    .width(FillPortion(1))
                    .style(style(4))
                    .on_press(choose(name)),
                );
            }
            for _ in group.len()..4 {
                line = line.push(horizontal_space().width(FillPortion(1)));
            }
            grid = grid.push(line);
        }
        grid.into()
    }

    pub(super) fn champion_view(&self) -> El<'_> {
        let q = self.champion_query.trim();
        let profiles = &self.data.accounts;
        let names = stats::champions(profiles);
        let mut list = column![
            row![
                h("Champions", 28),
                chip(names.len().to_string(), MINT, SEA),
                horizontal_space(),
                action(
                    self.l("Statistiques", "Statistics"),
                    Msg::Navigate(Page::Stats),
                    0
                )
            ]
            .spacing(12)
            .align_y(Center),
            row![
                text_input(
                    self.l(
                        "Rechercher un champion, par exemple Evelynn",
                        "Search for a champion, e.g. Evelynn"
                    ),
                    &self.champion_query
                )
                .padding(12)
                .size(16)
                .on_input(|s| Msg::Input(Field::Champion, s))
                .style(|theme, s| {
                    let mut base = text_input::default(theme, s);
                    base.background = col(PANEL).into();
                    base.border = edge(
                        if s == text_input::Status::Focused {
                            MINT
                        } else {
                            BORDER
                        },
                        9.,
                    );
                    base.value = col(HI);
                    base.placeholder = col(SOFT);
                    base
                }),
                action(self.l("Effacer", "Clear"), choose(""), 0)
            ]
            .spacing(10)
            .align_y(Center)
        ]
        .spacing(16);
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
        list = list.push(self.filters());
        if q.is_empty() {
            return list
                .push(self.champion_table())
                .push(h(
                    self.l("Tous les champions observés", "All observed champions"),
                    20,
                ))
                .push(self.champion_tiles(&names))
                .into();
        }
        let query = stats::key(q);
        let choices: Vec<_> = names
            .into_iter()
            .filter(|n| !query.is_empty() && stats::key(n).contains(&query))
            .collect();
        let exact = choices
            .iter()
            .copied()
            .find(|name| stats::key(name) == query);
        let filtered = self.filter != Filter::default();
        let accounts: Vec<_> = self
            .sorted()
            .into_iter()
            .filter(|a| {
                if let Some(name) = exact {
                    a.record.exact(name)
                        && (!filtered || a.record.stats(name, &self.filter).games > 0)
                } else {
                    a.record.played(q)
                        && (!filtered
                            || choices
                                .iter()
                                .any(|name| a.record.stats(name, &self.filter).games > 0))
                }
            })
            .collect();
        if let Some(name) = exact {
            list = list.push(self.champion_total(name));
        } else if !choices.is_empty() {
            list = list
                .push(sub(self.l(
                    "Sélectionnez un champion pour comparer les comptes.",
                    "Choose a champion to compare accounts.",
                )))
                .push(self.champion_tiles(&choices));
        }
        if accounts.is_empty() {
            return list
                .push(sub(self.l(
                    "Aucun compte pour cette recherche et ces filtres.",
                    "No accounts match this search and these filters.",
                )))
                .into();
        }
        list = list.push(
            row![
                h(
                    format!("{}   ·   {}", self.l("Comptes", "Accounts"), accounts.len()),
                    19
                ),
                horizontal_space(),
                label(
                    if exact.is_some() {
                        self.l("Maîtrise toutes saisons", "Lifetime mastery")
                    } else {
                        self.l("Résultats généraux des comptes", "Overall account results")
                    },
                    13,
                    SOFT,
                    false
                )
            ]
            .align_y(Center),
        );
        list.push(self.card_grid(&accounts, exact)).into()
    }
}
