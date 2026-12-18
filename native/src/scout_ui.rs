//! Live comparison is descriptive. Only visible players with a public solo
//! record contribute to the displayed wins and losses.
use super::*;
use crate::model::{LivePlayer, LiveTeam};
use iced::widget::column;
use iced::widget::{tooltip, tooltip::Position};

fn visible(p: &LivePlayer) -> bool {
    !p.bot && !p.name.is_empty() && p.name != "Hidden player" && p.name != "—"
}

fn tally(team: &LiveTeam) -> (usize, usize, usize) {
    team.players
        .iter()
        .filter(|p| visible(p))
        .filter_map(|p| p.solo)
        .filter(|&(w, l)| w > 0 || l > 0)
        .fold((0, 0, 0), |(n, w, l), (wins, losses)| {
            (n + 1, w + wins as usize, l + losses as usize)
        })
}

fn tip(content: impl Into<El<'static>>, note: String) -> El<'static> {
    tooltip(content, label(note, 13, HI, false), Position::Top)
        .gap(4)
        .padding(10)
        .snap_within_viewport(true)
        .style(|_| surface(TOP, BORDER, 8.))
        .into()
}

impl Desk {
    fn team_name(&self, game: &Live, team: &LiveTeam) -> String {
        match team.id {
            None => self.l("Participants", "Participants").into(),
            Some(_) if team.players.iter().any(|p| p.is_me) => {
                self.l("Mon équipe", "My team").into()
            }
            Some(_) if game.teams.len() == 2 => self.l("Équipe adverse", "Opposing team").into(),
            Some(id) => format!("{} {id}", self.l("Équipe", "Team")),
        }
    }

    fn team_totals(&self, game: &Live) -> El<'static> {
        let mut list = column![row![
            label(
                self.l("BILANS SOLO / DUO", "SOLO QUEUE RECORDS"),
                12,
                HI,
                true
            ),
            horizontal_space(),
            label(self.l("Profils avec bilan", "With record"), 12, SOFT, false)
        ]
        .align_y(Center)]
        .spacing(8);
        for team in game.teams.iter().filter(|t| t.id.is_some()) {
            let mine = team.players.iter().any(|p| p.is_me);
            let fg = if mine { MINT } else { BLUE };
            let (n, w, l) = tally(team);
            let mut line =
                row![container(label(self.team_name(game, team), 13, fg, true))
                    .width(FillPortion(3)),]
                .spacing(8)
                .align_y(Center);
            if n > 0 {
                let score = format!("{w} {}   {l} {}", self.l("V", "W"), self.l("D", "L"));
                let share = ((w as u128 * 1000) / (w + l) as u128) as u16;
                let mut bar = row![].spacing(2);
                for (width, color) in [(share, fg), (1000 - share, BORDER)] {
                    if width > 0 {
                        bar = bar.push(
                            container(horizontal_space())
                                .height(5)
                                .width(FillPortion(width))
                                .style(move |_| surface(color, color, 3.)),
                        );
                    }
                }
                line = line.push(
                    column![label(score, 12, HI, true), bar]
                        .spacing(4)
                        .width(FillPortion(3)),
                );
            } else {
                line = line.push(container(sub("—")).width(FillPortion(3)));
            }
            line = line
                .push(
                    container(label(
                        stats::rate(w, w + l, self.data.english),
                        14,
                        fg,
                        true,
                    ))
                    .align_right(64),
                )
                .push(
                    container(label(
                        format!("{n} / {}", team.players.len()),
                        12,
                        SOFT,
                        true,
                    ))
                    .align_right(45),
                );
            list = list.push(line);
        }
        container(list)
            .width(Fill)
            .padding(13)
            .style(|_| surface(PANEL, BORDER, 11.))
            .into()
    }

    fn recent_games(&self, account_id: Option<&str>, p: &LivePlayer) -> El<'static> {
        if !visible(p) {
            return label("—", 12, SOFT, false);
        }
        if let Some(matches) = &p.recent {
            if matches.is_empty() {
                return label(self.l("Aucune", "No games"), 11, SOFT, false);
            }
            let mut strip = row![].spacing(3);
            for m in matches.iter().take(3) {
                let (bg, fg, tag) = if m.win {
                    (SEA, MINT, self.l("V", "W"))
                } else {
                    (0x452332, ROSE, self.l("D", "L"))
                };
                let note = format!(
                    "{}  ·  {}\n{}    {} / {} / {}   ·   {} min",
                    self.date(&m.ended),
                    self.tr(&m.queue),
                    m.champion,
                    m.kills,
                    m.deaths,
                    m.assists,
                    m.seconds / 60
                );
                let result = container(label(tag, 12, fg, true))
                    .center_x(20)
                    .center_y(23)
                    .style(move |_| surface(bg, bg, 5.));
                strip = strip.push(tip(result, note));
            }
            return strip.into();
        }
        let Some(id) = account_id.filter(|_| p.public_puuid.is_some()) else {
            return label("—", 12, SOFT, false);
        };
        if let Some((profile, name)) = &self.recent_loading {
            if profile == id && name == &p.name {
                return label(self.l("En cours…", "Loading…"), 11, BLUE, true);
            }
            return label(self.l("Attendre", "Wait"), 11, SOFT, false);
        }
        button(label(self.l("Charger", "Load"), 12, BLUE, true))
            .style(style(0))
            .padding([5, 8])
            .on_press(Msg::Recent(id.to_owned(), p.name.clone()))
            .into()
    }

    fn scout_identity(&self, p: &LivePlayer, number: &mut usize) -> (String, String) {
        let name = if p.is_me {
            self.l("Vous", "You").to_owned()
        } else if self.data.streamer {
            if p.bot {
                self.tr("Bot")
            } else if !visible(p) {
                self.tr("Hidden player")
            } else {
                *number += 1;
                format!("{} {number}", self.l("Joueur", "Player"))
            }
        } else if !visible(p) {
            self.tr(&p.name)
        } else {
            p.name.clone()
        };
        (short(&name, 20), format!("{} · {name}", p.champion))
    }

    fn live_player(
        &self,
        account_id: Option<&str>,
        p: &LivePlayer,
        fg: u32,
        number: &mut usize,
    ) -> El<'static> {
        let compact = self.compact_scout;
        let (name, note) = self.scout_identity(p, number);
        let color = if p.is_me { MINT } else { HI };
        let champion = label(
            short(&p.champion, 18),
            if compact { 12 } else { 14 },
            color,
            true,
        );
        let mut identity = column![champion].spacing(1).width(Fill);
        if !compact {
            identity = identity.push(label(name, 12, SOFT, false));
        }
        let mut line = row![
            self.portrait(&p.champion, if compact { 22. } else { 36. }),
            container(tip(identity, note)).width(Fill)
        ]
        .spacing(7)
        .align_y(Center);
        if !p.spells.is_empty() {
            let mut spells = row![].spacing(3).align_y(Center);
            for s in &p.spells {
                spells = spells.push(tip(
                    self.spell(s, if compact { 16. } else { 20. }),
                    self.tr(s),
                ));
            }
            line = line.push(spells);
        }
        let rank_color =
            if p.rank == "Unranked" || p.rank == "Unknown" || p.rank == "—" || !visible(p) {
                SOFT
            } else {
                fg
            };
        let rank = if visible(p) {
            self.tr(&p.rank)
        } else {
            "—".into()
        };
        let mut record = column![label(rank, if compact { 12 } else { 13 }, rank_color, true)]
            .spacing(1)
            .align_x(iced::Alignment::End);
        if !compact && visible(p) {
            if let Some((wins, losses)) = p.solo {
                let rate = stats::rate(
                    wins as usize,
                    wins as usize + losses as usize,
                    self.data.english,
                );
                record = record.push(label(
                    format!(
                        "{wins}{} {losses}{} · {rate}",
                        self.l("V", "W"),
                        self.l("D", "L")
                    ),
                    11,
                    SOFT,
                    true,
                ));
            }
        }
        line = line.push(container(record).align_right(if compact { 100 } else { 118 }));
        if !compact {
            line = line.push(container(self.recent_games(account_id, p)).align_right(70));
        }
        container(line)
            .padding(if compact { [3, 7] } else { [6, 8] })
            .width(Fill)
            .style(|_| surface(TOP, TOP, 7.))
            .into()
    }

    fn roster(&self, game: &Live, account_id: Option<&str>) -> El<'static> {
        let compact = self.compact_scout;
        let count: usize = game.teams.iter().map(|t| t.players.len()).sum();
        let mut list = column![row![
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
            )
        ]
        .spacing(10)
        .align_y(Center)]
        .spacing(if compact { 6 } else { 10 });
        if !compact && game.teams.iter().filter(|t| t.id.is_some()).count() >= 2 {
            list = list.push(self.team_totals(game));
        }
        let mut number = 0;
        for team in &game.teams {
            let mine = team.players.iter().any(|p| p.is_me);
            let (fg, bg) = if mine {
                (MINT, 0x103036)
            } else {
                (BLUE, 0x1B2B4A)
            };
            let mut head = row![
                label(
                    self.team_name(game, team),
                    if compact { 13 } else { 15 },
                    fg,
                    true
                ),
                label(team.players.len().to_string(), 12, fg, true),
                horizontal_space(),
                label(self.l("RANG SOLO", "SOLO RANK"), 10, SOFT, true)
            ]
            .align_y(Center)
            .spacing(8);
            if !compact {
                head = head.push(
                    container(label(self.l("RÉCENT", "RECENT"), 10, SOFT, true)).align_right(70),
                );
            }
            let mut rows = column![head.padding([0, 8])].spacing(if compact { 2 } else { 4 });
            for p in &team.players {
                rows = rows.push(self.live_player(account_id, p, fg, &mut number));
            }
            list = list.push(
                container(rows)
                    .width(Fill)
                    .padding(if compact { 7 } else { 10 })
                    .style(move |_| gradient(bg, PANEL, BORDER)),
            );
        }
        if !compact {
            list=list.push(label(self.l(
                "Les bilans cumulent les victoires et défaites classées publiques. Survolez les résultats récents pour voir les détails.",
                "Records combine public ranked wins and losses. Hover over recent results to see game details."
            ),12,SOFT,false));
        }
        list.into()
    }

    pub(super) fn companion_view(&self) -> El<'_> {
        let demo = self.demo;
        let mut page = column![row![
            h(self.l("En direct", "Live scout"), 22),
            horizontal_space(),
            action(
                if self.compact_scout {
                    self.l("Détails", "Full view")
                } else {
                    "Compact"
                },
                Msg::CompactScout(!self.compact_scout),
                if self.compact_scout { 5 } else { 0 }
            ),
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
        .spacing(7)
        .align_y(Center)]
        .spacing(if self.compact_scout { 8 } else { 12 });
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
                .push(self.roster(&scout::demo(mode), None))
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
            let top = row![
                h(self.profile_name(a), 16),
                horizontal_space(),
                self.status(a)
            ]
            .align_y(Center);
            match self.live.get(&a.id) {
                Some(Ok(Some(game))) => page = page.push(top).push(self.roster(game, Some(&a.id))),
                Some(Err(e)) => {
                    page = page.push(tile(
                        column![top, label(self.live_error(e), 13, GOLD, false)].spacing(6),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streamer_masks_scout_rows_tooltips_and_errors_in_both_languages() {
        let mut desk = crate::create_desk(
            Store::open(std::path::Path::new(":memory:")).unwrap(),
            Default::default(),
            Data::default(),
            std::sync::mpsc::channel().1,
        );
        let other = LivePlayer {
            name: "canary-name#TEST".into(),
            public_puuid: Some("canary-puuid".into()),
            champion: "Ashe".into(),
            ..Default::default()
        };
        for english in [false, true] {
            desk.data.english = english;
            desk.data.streamer = true;
            let mut number = 0;
            for (p, expected) in [
                (other.clone(), desk.l("Joueur 1", "Player 1")),
                (
                    LivePlayer {
                        is_me: true,
                        ..other.clone()
                    },
                    desk.l("Vous", "You"),
                ),
                (
                    LivePlayer {
                        bot: true,
                        ..other.clone()
                    },
                    desk.l("IA", "Bot"),
                ),
                (
                    LivePlayer {
                        name: "Hidden player".into(),
                        ..other.clone()
                    },
                    desk.l("Joueur masqué", "Hidden player"),
                ),
                (
                    LivePlayer {
                        name: "canary-second#TEST".into(),
                        ..other.clone()
                    },
                    desk.l("Joueur 2", "Player 2"),
                ),
            ] {
                let (name, tip) = desk.scout_identity(&p, &mut number);
                assert_eq!(name, expected);
                assert_eq!(tip, format!("Ashe · {expected}"));
            }
            assert!(!desk
                .live_error("Failure: canary-name#TEST")
                .contains("canary"));
            desk.data.streamer = false;
            assert_eq!(
                desk.scout_identity(&other, &mut number).0,
                "canary-name#TEST"
            );
        }
    }

    #[test]
    fn public_solo_totals_skip_bots_hidden_and_missing_games() {
        let mut team = LiveTeam::default();
        for (name, bot, solo) in [
            ("One#EUW", false, Some((5, 1))),
            ("Two#EUW", false, Some((1, 3))),
            ("Hidden player", false, Some((30, 0))),
            ("Bot", true, Some((10, 20))),
            ("Idle#EUW", false, Some((0, 0))),
            ("New#EUW", false, None),
        ] {
            team.players.push(LivePlayer {
                name: name.into(),
                bot,
                solo,
                ..Default::default()
            });
        }
        assert_eq!(tally(&team), (2, 6, 4));
    }
}
