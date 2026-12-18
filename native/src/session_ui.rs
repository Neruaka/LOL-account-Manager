use super::*;
use crate::progress;
use chrono::{DateTime, Duration, Local};
use iced::widget::column;

fn duration(seconds: u64) -> String {
    match seconds {
        0 => "—".into(),
        1..3600 => format!("{}:{:02}", seconds / 60, seconds % 60),
        _ => format!("{} h {:02}", seconds / 3600, seconds % 3600 / 60),
    }
}

impl Desk {
    pub(super) fn session_panel(&self) -> El<'static> {
        let end = self
            .session_day
            .unwrap_or_else(|| Local::now().date_naive());
        let start = if self.session_week {
            end - Duration::days(6)
        } else {
            end
        };
        let period = if self.session_week {
            format!("{} – {}", start.format("%d/%m"), end.format("%d/%m/%Y"))
        } else {
            end.format("%d/%m/%Y").to_string()
        };
        let (mut seconds, mut wins, mut undated) = (0, 0, 0);
        let mut games = Vec::new();
        let mut summaries = column![].spacing(8);
        for a in &self.data.accounts {
            let report = progress::session(a, start, end);
            undated += report.undated;
            if report.games.is_empty() && report.delta.is_none() {
                continue;
            }
            seconds += report.seconds;
            wins += report.wins;
            let streak = match report.streak {
                Some((win, n)) => format!(
                    "{n} {}",
                    if win {
                        self.l("V", "W")
                    } else {
                        self.l("D", "L")
                    }
                ),
                None => "—".into(),
            };
            let net = report
                .delta
                .map(|v| format!("{v:+}"))
                .unwrap_or_else(|| "—".into());
            summaries = summaries.push(
                row![
                    container(h(self.profile_name(a), 15)).width(Fill),
                    label(
                        format!("{}  ·  {streak}", self.l("Série", "Streak")),
                        14,
                        GOLD,
                        true
                    ),
                    container(label(
                        format!("{}  {net}", self.l("PL nets", "Net LP")),
                        14,
                        BLUE,
                        true
                    ))
                    .width(124),
                ]
                .align_y(Center)
                .spacing(22),
            );
            games.extend(report.games.into_iter().map(|g| (a, g)));
        }
        games.sort_by_key(|(_, g)| std::cmp::Reverse(g.ended));
        let count = games.len();
        let mut body = column![
            row![
                h(self.l("Bilan de session", "Session report"), 19),
                horizontal_space(),
                label(period, 15, MINT, true)
            ]
            .align_y(Center),
            sub(format!(
                "{count} {}   ·   {wins} {}   ·   {} {}   ·   {}  {}",
                self.l("parties", "games"),
                self.l("V", "W"),
                count - wins,
                self.l("D", "L"),
                self.l("Temps connu", "Known time"),
                duration(seconds)
            )),
        ]
        .spacing(12);
        if undated > 0 {
            body = body.push(label(
                format!(
                    "{}  ·  {undated}",
                    self.l(
                        "Résultats sans date exclus (tout l’historique)",
                        "Undated results excluded (all history)"
                    )
                ),
                13,
                GOLD,
                false,
            ));
        }
        body = body.push(summaries).push(sub(self.l(
            "PL nets entre relevés comparables de la période. Un tiret indique une donnée manquante.",
            "Net LP between comparable readings in this period. A dash means data is missing."
        )));
        if count == 0 {
            body = body.push(sub(self.l(
                "Aucune partie enregistrée sur cette période.",
                "No games recorded in this period.",
            )));
        }
        for (a, g) in games.into_iter().take(self.session_limit) {
            let time = DateTime::from_timestamp(g.ended, 0)
                .unwrap()
                .with_timezone(&Local);
            let tint = if g.win { MINT } else { ROSE };
            let line = row![
                label(time.format("%d/%m  %H:%M").to_string(), 13, SOFT, false),
                container(h(self.profile_name(a), 14)).width(Fill),
                container(column![
                    label(g.champion.clone(), 14, tint, true),
                    label(self.tr(&g.queue), 12, SOFT, false)
                ])
                .width(Fill),
                label(
                    format!("{}/{}/{}", g.kills, g.deaths, g.assists),
                    14,
                    HI,
                    true
                ),
                label(duration(g.seconds), 13, SOFT, false),
                label(
                    if g.win {
                        self.l("Victoire", "Win")
                    } else {
                        self.l("Défaite", "Loss")
                    },
                    14,
                    tint,
                    true
                ),
            ]
            .spacing(14)
            .align_y(Center);
            body = body.push(
                container(line)
                    .padding(10)
                    .style(|_| surface(TOP, BORDER, 7.)),
            );
        }
        if count > self.session_limit {
            body = body.push(action(
                self.l("Afficher plus", "Show more"),
                Msg::MoreSession,
                0,
            ));
        }
        tile(body)
    }
}
