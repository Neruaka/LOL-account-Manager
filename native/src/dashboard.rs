use super::*;
use crate::progress;
use chrono::{DateTime, Datelike, Duration, Local, Utc};
use iced::widget::{column, tooltip, tooltip::Position};

#[derive(Clone, PartialEq, Eq)]
struct Choice(String, String);
impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}

fn picker(
    choices: Vec<Choice>,
    selected: &str,
    msg: impl Fn(Choice) -> Msg + 'static,
) -> El<'static> {
    let choice = choices.iter().find(|c| c.0 == selected).cloned();
    pick_list(choices, choice, msg)
        .text_size(14)
        .width(Fill)
        .padding(10)
        .style(|_, _| pick_list::Style {
            background: col(TOP).into(),
            border: edge(BORDER, 8.),
            text_color: col(HI),
            handle_color: col(MINT),
            placeholder_color: col(SOFT),
        })
        .into()
}
fn hours(seconds: u64) -> String {
    format!("{} h {:02}", seconds / 3600, seconds % 3600 / 60)
}
fn metric(caption: &str, value: String, footer: String, tint: u32, bg: u32) -> El<'static> {
    container(
        column![
            label(caption.to_owned(), 12, tint, true),
            h(value, 24),
            label(footer, 13, SOFT, false)
        ]
        .spacing(6),
    )
    .style(move |_| gradient(bg, PANEL, bg))
    .padding(15)
    .width(FillPortion(1))
    .into()
}

fn chart(series: &[(i64, i32)]) -> iced::widget::image::Handle {
    // One cached raster, invalidated by a different set of readings.
    use iced::widget::image::Handle;
    use std::sync::Mutex;
    static LAST: Mutex<Option<(Vec<(i64, i32)>, Handle)>> = Mutex::new(None);
    if let Ok(cache) = LAST.lock() {
        if let Some((points, handle)) = cache.as_ref() {
            if points == series {
                return handle.clone();
            }
        }
    }
    const W: usize = 1060;
    const H: usize = 278;
    let mut px = vec![0u8; W * H * 4];
    let mut plot = |x: usize, y: usize, color: [u8; 4]| {
        if x < W && y < H {
            let i = (y * W + x) * 4;
            px[i..i + 4].copy_from_slice(&color)
        }
    };
    for y in [12, H / 2, H - 13] {
        for x in 0..W {
            if x % 14 < 8 {
                plot(x, y, [112, 149, 190, 75])
            }
        }
    }
    let min = series.iter().map(|p| p.1).min().unwrap_or(0);
    let max = series.iter().map(|p| p.1).max().unwrap_or(0);
    let first = series[0].0;
    let span = (series[series.len() - 1].0 - first).max(1);
    let points: Vec<_> = series
        .iter()
        .map(|(t, v)| {
            let x = 12 + ((t - first) * (W as i64 - 25) / span) as usize;
            let y = if max == min {
                H / 2
            } else {
                12 + (max - v) as usize * (H - 25) / (max - min) as usize
            };
            (x, y)
        })
        .collect();
    for pair in points.windows(2) {
        let ((x, y), (xx, yy)) = (pair[0], pair[1]);
        let n = (xx - x).max(y.abs_diff(yy)).max(1);
        for i in 0..=n {
            let col = x + (xx - x) * i / n;
            let row = (y * (n - i) + yy * i) / n;
            for k in row + 3..H {
                plot(col, k, [48, 208, 186, (64 * (H - k) / H) as u8])
            }
            for dy in row - 2..=row + 2 {
                for dx in col - 2..=col + 2 {
                    plot(dx, dy, [98, 232, 206, 255])
                }
            }
        }
    }
    for (i, &(x, y)) in points.iter().enumerate() {
        if points.len() > 45 && i != 0 && i + 1 != points.len() {
            continue;
        }
        let r = if i + 1 == points.len() { 9 } else { 6 };
        for a in x - r..=x + r {
            for b in y - r..=y + r {
                let d = a.abs_diff(x).pow(2) + b.abs_diff(y).pow(2);
                if d <= r * r {
                    plot(
                        a,
                        b,
                        if d < (r - 3) * (r - 3) {
                            [20, 37, 55, 255]
                        } else {
                            [115, 249, 221, 255]
                        },
                    )
                }
            }
        }
    }
    let handle = Handle::from_rgba(W as u32, H as u32, px);
    if let Ok(mut cache) = LAST.lock() {
        *cache = Some((series.to_vec(), handle.clone()))
    }
    handle
}

impl Desk {
    fn activity(&self) -> El<'static> {
        let today = Local::now().date_naive();
        let start = today - Duration::days(12 * 7 + today.weekday().num_days_from_monday() as i64);
        let last_day = today.signed_duration_since(start).num_days();
        let mut counts = [0usize; 91];
        for a in &self.data.accounts {
            for g in a.record.timeline() {
                if let Some(t) = DateTime::<Utc>::from_timestamp(g.ended, 0) {
                    let i = t
                        .with_timezone(&Local)
                        .date_naive()
                        .signed_duration_since(start)
                        .num_days();
                    if (0..=last_day).contains(&i) {
                        counts[i as usize] += 1;
                    }
                }
            }
        }
        let mut weeks = row![].spacing(3);
        for w in 0..13 {
            let mut days = column![].spacing(3).width(FillPortion(1));
            for d in 0..7 {
                let i = w * 7 + d;
                let date = start + Duration::days(i as i64);
                if date > today {
                    days = days.push(vertical_space().height(14));
                    continue;
                }
                let color = match counts[i] {
                    0 => 0x233349,
                    1 => 0x20565C,
                    2..=3 => 0x25857C,
                    4..=6 => 0x39B79D,
                    _ => MINT,
                };
                let selected = if self.session_week {
                    date >= today - Duration::days(6)
                } else {
                    date == self.session_day.unwrap_or(today)
                };
                let cell = button(horizontal_space())
                    .width(Fill)
                    .height(14)
                    .padding(0)
                    .style(move |_, status| {
                        let hovered =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);
                        let outline = if hovered {
                            HI
                        } else if selected {
                            GOLD
                        } else if date == today {
                            HI
                        } else {
                            color
                        };
                        button::Style {
                            background: Some(col(color).into()),
                            border: Border {
                                width: if selected || hovered { 2. } else { 1. },
                                ..edge(outline, 3.)
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(Msg::Session(Some(date)));
                days = days.push(tooltip(
                    cell,
                    container(label(
                        format!(
                            "{}   ·   {} {}",
                            date.format(self.l("%d/%m/%Y", "%d %b %Y")),
                            counts[i],
                            if counts[i] == 1 {
                                self.l("partie", "game")
                            } else {
                                self.l("parties", "games")
                            }
                        ),
                        13,
                        HI,
                        false,
                    ))
                    .padding(7)
                    .style(|_| surface(BASE, BORDER, 5.)),
                    Position::Top,
                ));
            }
            weeks = weeks.push(days);
        }
        let games = counts.iter().sum::<usize>();
        let period = |caption: &str, active, msg| {
            button(label(caption, 12, if active { MINT } else { HI }, true))
                .padding([7, 9])
                .style(style(if active { 5 } else { 0 }))
                .on_press(msg)
        };
        tile(
            column![
                h(self.l("Activité", "Activity"), 18),
                sub(self.l("Tous les comptes · 13 semaines", "All accounts · 13 weeks")),
                weeks,
                label(
                    format!(
                        "{games} {}   ·   {} {}",
                        self.l("parties", "games"),
                        counts.iter().filter(|n| **n > 0).count(),
                        self.l("jours actifs", "active days")
                    ),
                    12,
                    MINT,
                    true
                ),
                row![
                    period(
                        self.l("Aujourd’hui", "Today"),
                        !self.session_week && self.session_day.is_none(),
                        Msg::Session(None)
                    ),
                    period(
                        self.l("7 derniers jours", "Last 7 days"),
                        self.session_week,
                        Msg::SessionWeek
                    )
                ]
                .spacing(6)
            ]
            .spacing(8),
        )
    }
    fn curve(&self, a: &Account) -> El<'static> {
        let samples = progress::series(a, self.days);
        let mut line = column![row![
            h(self.l("Évolution des PL", "LP history"), 18),
            horizontal_space(),
            label(self.tr(&rank(a)), 13, BLUE, true)
        ]
        .align_y(Center)]
        .spacing(9);
        if samples.len() > 1 {
            let start = samples[0];
            let end = samples[samples.len() - 1];
            let lowest = samples.iter().map(|p| p.1 - start.1).min().unwrap_or(0);
            let peak = samples.iter().map(|p| p.1 - start.1).max().unwrap_or(0);
            line = line.push(label(
                format!(
                    "{}    {lowest:+}   /   {peak:+} {}",
                    self.l("Min. et max. depuis le départ", "Min and max from start"),
                    self.l("PL", "LP")
                ),
                12,
                SOFT,
                false,
            ));
            let date = |t| {
                DateTime::<Utc>::from_timestamp(t, 0)
                    .map(|d| d.with_timezone(&Local).format("%d/%m %H:%M").to_string())
                    .unwrap_or_default()
            };
            line = line
                .push(
                    iced::widget::image(chart(&samples))
                        .width(Fill)
                        .height(121)
                        .content_fit(iced::ContentFit::Fill),
                )
                .push(
                    row![
                        sub(date(start.0)),
                        horizontal_space(),
                        label(
                            format!("{:+} {}", end.1 - start.1, self.l("PL", "LP")),
                            14,
                            if end.1 >= start.1 { MINT } else { ROSE },
                            true
                        ),
                        horizontal_space(),
                        sub(date(end.0))
                    ]
                    .align_y(Center),
                );
        } else {
            line=line.push(container(sub(self.l("Il faut deux relevés de rang dans la période. Synchronisez ce profil après les parties classées.","Two ranked readings in the period are needed. Sync this profile after ranked games."))).height(165).align_y(Center));
        }
        tile(line)
    }
    fn run_label(&self, a: &Account) -> String {
        let (won, count) = progress::streak(a);
        if count == 0 {
            return "—".into();
        }
        format!(
            "{} {}",
            count,
            if won {
                self.l("V", "W")
            } else {
                self.l("D", "L")
            }
        )
    }
    pub(super) fn dashboard(&self) -> El<'static> {
        let mut period = row![h(self.l("Progression", "Progress"), 28), horizontal_space()]
            .align_y(Center)
            .spacing(6);
        for n in [7, 30, 90] {
            period = period.push(action(
                format!("{n} {}", self.l("jours", "days")),
                Msg::Period(n),
                if self.days == n { 5 } else { 0 },
            ));
        }
        let mut page = column![period].spacing(14);
        let all = &self.data.accounts;
        let Some(a) = self.account(&self.focus_profile).or_else(|| all.first()) else {
            return page
                .push(sub(self.l(
                    "Ajoutez un compte pour suivre votre progression.",
                    "Add an account to track progress.",
                )))
                .push(action(
                    self.l("Ajouter un compte", "Add account"),
                    Msg::New,
                    1,
                ))
                .into();
        };
        let profiles = all
            .iter()
            .map(|x| {
                Choice(
                    x.id.clone(),
                    if self.data.streamer {
                        self.profile_id(x)
                    } else {
                        format!("{}   ·   {}#{}", self.profile_name(x), x.name, x.tag)
                    },
                )
            })
            .collect();
        let mut goals = vec![Choice(
            String::new(),
            self.l("Choisir un objectif", "Set a goal").into(),
        )];
        for rank in stats::DIVISIONS {
            goals.push(Choice(rank.to_string(), self.tr(rank)))
        }
        let id = a.id.clone();
        let goal_label = if progress::achieved(a) {
            self.l("OBJECTIF ATTEINT", "GOAL REACHED")
        } else {
            self.l("OBJECTIF SOLO/DUO", "SOLO/DUO GOAL")
        };
        page = page.push(
            row![
                column![
                    label(self.l("COMPTE SUIVI", "TRACKED ACCOUNT"), 11, BLUE, true),
                    picker(profiles, &a.id, |c| Msg::Profile(c.0))
                ]
                .spacing(6)
                .width(FillPortion(3)),
                column![
                    label(goal_label, 11, GOLD, true),
                    picker(goals, &a.progress.goal, move |c| Msg::Goal(id.clone(), c.0))
                ]
                .spacing(6)
                .width(FillPortion(2))
            ]
            .spacing(14),
        );
        let filter = stats::Filter {
            days: self.days as u32,
            ..Default::default()
        };
        let mut hours_all = 0;
        let mut total = 0;
        let mut games = 0;
        for x in all {
            let t = x.record.stats("", &filter);
            hours_all += t.seconds;
            games += t.games;
            total += x.record.stats("", &Default::default()).seconds;
        }
        let (up, down) = progress::changes(a, self.days);
        let unit = self.l("PL", "LP");
        let delta = if progress::series(a, self.days).len() < 2 {
            "—".to_string()
        } else {
            format!("+{up}   /   −{down}")
        };
        page = page.push(
            row![
                metric(
                    self.l("GAINS ET PERTES", "GAINS AND LOSSES"),
                    delta,
                    format!("{unit}   ·   {}", self.profile_name(a)),
                    MINT,
                    SEA
                ),
                metric(
                    self.l("SÉRIE ACTUELLE", "CURRENT STREAK"),
                    self.run_label(a),
                    self.l("Dernières parties", "Latest games").into(),
                    GOLD,
                    0x42321D
                ),
                metric(
                    self.l("TEMPS DE JEU TOTAL", "TOTAL PLAY TIME"),
                    hours(total),
                    format!(
                        "{}  ·  {games} {}",
                        hours(hours_all),
                        self.l("parties sur la période", "games in range")
                    ),
                    BLUE,
                    0x193454
                )
            ]
            .spacing(12),
        );
        page = page.push(
            row![
                container(self.curve(a)).width(FillPortion(3)),
                container(self.activity()).width(FillPortion(2))
            ]
            .spacing(12),
        );
        page = page.push(self.session_panel());
        page=page.push(sub(self.l("Les PL sont mesurés entre synchronisations. Le temps de jeu cumule les parties connues de tous les comptes.","LP changes are measured between syncs. Play time sums recorded games across all profiles.")));
        page = page.push(h(self.l("Comparer les comptes", "Compare accounts"), 20));
        let cols = |fields: [String; 5], head: bool, selected: bool| {
            let mut r = row![].spacing(8).align_y(Center);
            for (i, value) in fields.into_iter().enumerate() {
                r = r.push(
                    container(label(
                        value,
                        if head { 11 } else { 14 },
                        if head {
                            SOFT
                        } else if i == 2 {
                            MINT
                        } else {
                            HI
                        },
                        !head,
                    ))
                    .width(FillPortion([5, 4, 3, 3, 3][i])),
                );
            }
            container(r).width(Fill).padding([9, 13]).style(move |_| {
                surface(
                    if selected {
                        SEA
                    } else if head {
                        BASE
                    } else {
                        PANEL
                    },
                    if selected { MINT } else { BORDER },
                    9.,
                )
            })
        };
        page = page.push(cols(
            [
                self.l("COMPTE", "ACCOUNT").into(),
                self.l("RANG", "RANK").into(),
                format!("+ / − {unit}"),
                self.l("VICTOIRES", "WIN RATE").into(),
                self.l("DURÉE", "TIME").into(),
            ],
            true,
            false,
        ));
        for x in stats::leaderboard(all) {
            let t = x.record.stats("", &filter);
            let (up, down) = progress::changes(x, self.days);
            let delta = if progress::series(x, self.days).len() < 2 {
                "—".into()
            } else {
                format!("+{up} / −{down}")
            };
            let row = cols(
                [
                    self.profile_name(x),
                    self.tr(&x.rank),
                    delta,
                    stats::rate(t.wins, t.games, self.data.english),
                    hours(t.seconds),
                ],
                false,
                a.id == x.id,
            );
            page = page.push(
                button(row)
                    .width(Fill)
                    .padding(0)
                    .style(button::text)
                    .on_press(Msg::Profile(x.id.clone())),
            );
        }
        page.into()
    }
}
