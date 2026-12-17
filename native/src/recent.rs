//! An explicit request belongs to exactly one currently visible participant.
use crate::{
    model::{Live, LivePlayer, Match},
    riot, Desk, ResultMsg,
};
pub struct Reply {
    epoch: u64,
    profile: String,
    game: Option<u64>,
    puuid: String,
    result: Result<Vec<Match>, String>,
}
fn target<'a>(g: &'a Live, name: &str) -> Option<&'a LivePlayer> {
    let mut found = g
        .teams
        .iter()
        .flat_map(|t| &t.players)
        .filter(|p| p.name == name && !p.bot && p.public_puuid.is_some());
    let p = found.next()?;
    found.next().is_none().then_some(p)
}
impl Desk {
    pub fn fetch_recent(&mut self, profile: String, name: String) {
        if self.recent_loading.is_some() || self.key_denied || self.data.api_key.is_empty() {
            return;
        }
        let Some(Ok(Some(g))) = self.live.get(&profile) else {
            return;
        };
        let Some(player) = target(g, &name).cloned() else {
            return;
        };
        let Some(puuid) = player.public_puuid.clone() else {
            return;
        };
        let Some(region) = self.account(&profile).map(|a| a.region.clone()) else {
            return;
        };
        let game = g.game_id;
        let epoch = self.epoch;
        let key = self.data.api_key.clone();
        let tx = self.tx.clone();
        self.recent_loading = Some((profile.clone(), name));
        std::thread::spawn(move || {
            let result = riot::recent(&key, &region, &player);
            let _ = tx.send(ResultMsg::History(Reply {
                epoch,
                profile,
                game,
                puuid,
                result,
            }));
        });
    }
    pub fn finish_recent(&mut self, r: Reply) {
        if r.epoch != self.epoch {
            return;
        }
        self.recent_loading = None;
        let Some(Ok(Some(g))) = self.live.get_mut(&r.profile) else {
            return;
        };
        if r.game != g.game_id {
            return;
        }
        let Some(player) = g
            .teams
            .iter_mut()
            .flat_map(|t| &mut t.players)
            .find(|p| !p.bot && p.public_puuid.as_ref() == Some(&r.puuid))
        else {
            return;
        };
        match r.result {
            Ok(matches) => player.recent = Some(matches),
            Err(e) if e == riot::DENIED => self.deny_key(),
            Err(e) => self.notify(e, true),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguous_targets_are_rejected() {
        let mut game = crate::scout::demo(0);
        let mut p = LivePlayer {
            name: "Sample#EUW".into(),
            public_puuid: Some("id".into()),
            ..Default::default()
        };
        game.teams[0].players.push(p.clone());
        assert!(target(&game, "Sample#EUW").is_some());
        p.public_puuid = Some("other".into());
        game.teams[0].players.push(p);
        assert!(target(&game, "Sample#EUW").is_none());
    }
}
