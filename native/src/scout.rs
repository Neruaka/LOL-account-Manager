//! Interpret only the roster published by League's Spectator endpoint.
use crate::model::{Live, LivePlayer, LiveTeam, Match};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Game {
    game_id: Option<u64>,
    game_queue_config_id: Option<i32>,
    game_mode: Option<String>,
    participants: Vec<Participant>,
}

pub fn public_name(name: &str) -> bool {
    let Some((name, tag)) = name.trim().rsplit_once('#') else {
        return false;
    };
    !name.trim().is_empty() && !tag.trim().is_empty() && !name.contains('#')
}

#[derive(Clone, Debug, Default)]
pub struct Standing {
    pub rank: String,
    pub solo: Option<(u32, u32)>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Participant {
    team_id: Option<i32>,
    #[serde(
        alias = "subteamId",
        alias = "playerSubteamId",
        alias = "playerSubTeamId"
    )]
    sub_team_id: Option<i32>,
    puuid: Option<String>,
    riot_id: Option<String>,
    champion_id: Option<i32>,
    bot: Option<bool>,
    spell1_id: Option<i32>,
    spell2_id: Option<i32>,
}

fn spell(id: i32) -> Option<String> {
    Some(
        match id {
            1 => "Cleanse",
            3 => "Exhaust",
            4 => "Flash",
            6 => "Ghost",
            7 => "Heal",
            11 => "Smite",
            12 => "Teleport",
            14 => "Ignite",
            21 => "Barrier",
            32 => "Mark",
            _ => return None,
        }
        .into(),
    )
}

impl Game {
    pub fn is_tft(&self) -> bool {
        let mode = self
            .game_mode
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_uppercase();
        mode.contains("TFT")
            || mode.contains("TEAMFIGHT")
            || matches!(self.game_queue_config_id, Some(1090..=1199 | 1210))
    }

    pub fn summary(
        &self,
        puuid: &str,
        champions: &HashMap<i32, String>,
        rank: impl Fn(&str) -> Standing,
    ) -> Result<Live, String> {
        let is_me = |p: &Participant| !puuid.is_empty() && p.puuid.as_deref() == Some(puuid);
        let me = self
            .participants
            .iter()
            .find(|p| is_me(p))
            .ok_or("Riot did not identify this player in the live game.")?;
        let mode = self.game_mode.as_deref().unwrap_or_default().trim();
        let queue = match self.game_queue_config_id {
            Some(id) => {
                let name = crate::riot::queue(id);
                if !mode.is_empty() && (name.starts_with("Queue ") || id == 0) {
                    format!("{mode} · {id}")
                } else {
                    name
                }
            }
            None if !mode.is_empty() => mode.to_string(),
            _ => "League of Legends".into(),
        };
        let champion = |id: Option<i32>| match id {
            Some(id) if id > 0 => champions
                .get(&id)
                .cloned()
                .unwrap_or_else(|| format!("Champion {id}")),
            _ => "—".into(),
        };
        let use_subteams = self
            .participants
            .iter()
            .any(|p| p.sub_team_id.is_some_and(|id| id > 0));
        let group = |p: &Participant| {
            if use_subteams {
                p.sub_team_id
            } else {
                p.team_id
            }
            .filter(|id| *id > 0)
        };
        let mut teams: Vec<LiveTeam> = Vec::new();
        for p in &self.participants {
            let id = group(p);
            let idx = teams.iter().position(|t| t.id == id).unwrap_or_else(|| {
                teams.push(LiveTeam {
                    id,
                    players: vec![],
                });
                teams.len() - 1
            });
            let bot = p.bot.unwrap_or(false);
            let visible = p
                .riot_id
                .as_deref()
                .map(str::trim)
                .filter(|s| public_name(s));
            let name = if bot {
                "Bot"
            } else {
                visible.unwrap_or("Hidden player")
            };
            let public_puuid = if !bot && visible.is_some() {
                p.puuid.as_ref().filter(|v| !v.trim().is_empty()).cloned()
            } else {
                None
            };
            let standing = public_puuid
                .as_deref()
                .map(&rank)
                .unwrap_or_else(|| Standing {
                    rank: if !bot && visible.is_some() {
                        "Unknown"
                    } else {
                        "—"
                    }
                    .into(),
                    solo: None,
                });
            teams[idx].players.push(LivePlayer {
                public_puuid,
                solo: standing.solo,
                recent: None,
                is_me: is_me(p),
                bot,
                name: name.into(),
                rank: standing.rank,
                champion: champion(p.champion_id),
                spells: [p.spell1_id, p.spell2_id]
                    .into_iter()
                    .flatten()
                    .filter_map(spell)
                    .collect(),
            });
        }
        teams.sort_by_key(|t| (t.id != group(me), t.id.is_none(), t.id));
        Ok(Live {
            game_id: self.game_id,
            champion: champion(me.champion_id),
            queue,
            teams,
        })
    }
}

// This preview is generated entirely in memory and never enters the vault.
pub fn demo(mode: usize) -> Live {
    let (queue, groups, count) = match mode {
        1 => ("ARAM", 2, 5),
        2 => ("Arena", 8, 2),
        3 => ("Swarm", 1, 4),
        _ => ("Ranked Solo/Duo", 2, 5),
    };
    let champions = [
        "Evelynn", "Gwen", "Ahri", "Jinx", "Rakan", "Vi", "Gnar", "Syndra", "Ashe", "Nami", "Kayn",
        "Zed", "Varus", "Lulu", "Jax", "Diana",
    ];
    let names = [
        "Lune Bleue",
        "Horizon",
        "Pixel",
        "Flèche",
        "Cobalt",
        "River Fox",
        "Echo",
        "Orion",
        "Nova",
        "Rose",
        "Tempête",
        "Aube",
        "Saphir",
        "Lys",
        "Lame",
        "Neige",
    ];
    let ranks = [
        "Diamond II",
        "Emerald IV",
        "Platinum I",
        "Gold II",
        "Unranked",
    ];
    let teams = (0..groups)
        .map(|g| LiveTeam {
            id: Some((g + 1) as i32),
            players: (0..count)
                .map(|i| {
                    let k = g * count + i;
                    LivePlayer {
                        public_puuid: None,
                        solo: (k != 8 && k % 5 != 4)
                            .then_some((35 + k as u32 * 3, 29 + k as u32 * 4)),
                        recent: (k != 8).then(|| {
                            (0..3)
                                .map(|j| Match {
                                    champion: champions[(k + j * 3) % champions.len()].into(),
                                    win: (k + j) % 3 != 0,
                                    queue: if j == 1 { "ARAM" } else { "Ranked Solo/Duo" }.into(),
                                    kills: ((k + j) % 9 + 4) as i32,
                                    deaths: ((k + 2 * j) % 5 + 2) as i32,
                                    assists: ((k + 3 * j) % 8 + 4) as i32,
                                    ..Default::default()
                                })
                                .collect()
                        }),
                        is_me: k == 0,
                        bot: false,
                        champion: champions[k].into(),
                        name: if k == 8 {
                            "Hidden player".into()
                        } else {
                            format!("{}#EUW", names[k])
                        },
                        rank: if k == 8 { "—" } else { ranks[k % 5] }.into(),
                        spells: match mode {
                            0 => vec![
                                "Flash".into(),
                                ["Smite", "Teleport", "Ignite", "Heal", "Exhaust"][i].into(),
                            ],
                            1 => vec!["Flash".into(), "Mark".into()],
                            _ => vec![],
                        },
                    }
                })
                .collect(),
        })
        .collect();
    Live {
        game_id: None,
        queue: queue.into(),
        teams,
        champion: champions[0].into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn no_cap_and_no_guessed_arena_pairs() {
        let mut game = Game {
            game_queue_config_id: Some(1700),
            ..Default::default()
        };
        for i in 0..16 {
            game.participants.push(Participant {
                puuid: Some(i.to_string()),
                team_id: Some(100),
                sub_team_id: Some(1 + i / 2),
                ..Default::default()
            });
        }
        let summary = |g: &Game| {
            g.summary("13", &HashMap::new(), |_| panic!("hidden rank"))
                .unwrap()
        };
        let live = summary(&game);
        assert_eq!(live.teams.len(), 8);
        assert_eq!(live.teams[0].id, Some(7));
        assert_eq!(live.teams[0].players.len(), 2);
        for p in &mut game.participants {
            p.sub_team_id = None;
        }
        assert_eq!(summary(&game).teams[0].players.len(), 16);
    }
    #[test]
    fn unknown_modes_bots_and_missing_teams() {
        let g: Game = serde_json::from_value(
            json!({"gameMode":"FUTURE","gameQueueConfigId":9999,"participants":[
                {"puuid":"me","championId":11,"spell1Id":4,"spell2Id":11},
                {"bot":true,"riotId":"Test#bot","puuid":"b"},
                {"puuid":"hidden","riotId":"  "}
            ]}),
        )
        .unwrap();
        let r = g
            .summary("me", &HashMap::new(), |_| panic!("anonymous rank"))
            .unwrap();
        assert_eq!(r.queue, "FUTURE · 9999");
        assert_eq!(r.teams[0].id, None);
        assert!(r.teams[0].players[1].bot);
        assert_eq!(r.teams[0].players[0].spells, ["Flash", "Smite"]);
    }
    #[test]
    fn demo_is_complete_without_any_lookup_identifiers() {
        let g = demo(0);
        let players: Vec<_> = g.teams.iter().flat_map(|t| t.players.iter()).collect();
        assert_eq!(players.len(), 10);
        assert!(players.iter().all(|p| p.public_puuid.is_none()));
        assert_eq!(players[0].recent.as_ref().unwrap().len(), 3);
        assert_eq!(players[8].name, "Hidden player");
        assert!(players[8].solo.is_none() && players[8].recent.is_none());
        assert!(players[4].solo.is_none());
    }

    #[test]
    fn exclude_tft_only() {
        for id in [1090, 1100, 1111, 1130, 1150, 1160, 1210] {
            assert!(Game {
                game_queue_config_id: Some(id),
                ..Default::default()
            }
            .is_tft());
        }
        for id in [0, 420, 450, 700, 900, 1200, 1300, 1700, 1810, 2400, 9999] {
            assert!(!Game {
                game_queue_config_id: Some(id),
                ..Default::default()
            }
            .is_tft());
        }
        assert!(Game {
            game_mode: Some("TFT_DOUBLE_UP".into()),
            ..Default::default()
        }
        .is_tft());
    }
}
