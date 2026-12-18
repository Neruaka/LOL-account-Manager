//! Local play sessions and observed Solo/Duo ladder changes between successful syncs.
use crate::{
    model::Account,
    stats::{Game, DIVISIONS},
};
use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub goal: String,
    pub points: Vec<(i64, Option<i32>)>,
}

fn index(rank: &str) -> Option<usize> {
    DIVISIONS.iter().position(|d| {
        rank.eq_ignore_ascii_case(d)
            || (!d.contains(' ')
                && rank
                    .strip_suffix(" I")
                    .is_some_and(|s| s.eq_ignore_ascii_case(d)))
    })
}
pub fn sample(a: &mut Account) {
    let Ok(t) = DateTime::parse_from_rfc3339(&a.last_sync) else {
        return;
    };
    let now = t.timestamp();
    let value = index(&a.rank).map(|pos| pos.min(28) as i32 * 100 + a.lp.clamp(0, 10000));
    let p = &mut a.progress.points;
    if p.last().is_some_and(|(prev, _)| *prev > now) {
        return;
    }
    if p.last().is_some_and(|(prev, _)| *prev == now) {
        p.pop();
    }
    // Keep repeated readings for a baseline, but coalesce unchanged readings within one day.
    if p.len() >= 2
        && p[p.len() - 2].1 == value
        && p.last()
            .is_some_and(|(t, v)| *v == value && *t / 86400 == now / 86400)
    {
        p.pop();
    }
    p.push((now, value));
    p.retain(|(t, _)| *t >= now - 366 * 86400);
}
fn same_year(a: i64, b: i64) -> bool {
    DateTime::from_timestamp(a, 0).map(|x| x.year())
        == DateTime::from_timestamp(b, 0).map(|x| x.year())
}
pub fn last_delta(a: &Account) -> Option<i32> {
    let p = &a.progress.points;
    let last = p.last()?;
    let prev = p.iter().rev().nth(1)?;
    if !same_year(prev.0, last.0) {
        return None;
    }
    Some(last.1? - prev.1?)
}
pub fn series(a: &Account, days: i64) -> Vec<(i64, i32)> {
    let now = Utc::now().timestamp();
    let mut out: Vec<_> = a
        .progress
        .points
        .iter()
        .rev()
        .take_while(|(t, v)| v.is_some() && same_year(*t, now) && *t >= now - days * 86400)
        .filter_map(|(t, v)| Some((*t, (*v)?)))
        .collect();
    out.reverse();
    out
}
pub fn changes(a: &Account, days: i64) -> (i32, i32) {
    series(a, days).windows(2).fold((0, 0), |(up, down), w| {
        let diff = w[1].1 - w[0].1;
        (up + diff.max(0), down + (-diff).max(0))
    })
}
pub fn achieved(a: &Account) -> bool {
    index(&a.rank)
        .zip(index(&a.progress.goal))
        .is_some_and(|(x, y)| x >= y)
}
pub fn streak(a: &Account) -> (bool, usize) {
    current_streak(
        a.record
            .timeline()
            .into_iter()
            .rev()
            .filter(|g| g.ended > 0),
    )
    .unwrap_or((false, 0))
}

fn current_streak<'a>(mut latest_first: impl Iterator<Item = &'a Game>) -> Option<(bool, usize)> {
    let win = latest_first.next()?.win;
    Some((win, 1 + latest_first.take_while(|g| g.win == win).count()))
}

pub struct Session<'a> {
    pub games: Vec<&'a Game>,
    pub undated: usize,
    pub seconds: u64,
    pub wins: usize,
    pub streak: Option<(bool, usize)>,
    pub delta: Option<i32>,
}

fn local_day(timestamp: i64) -> Option<NaiveDate> {
    if timestamp <= 0 {
        return None;
    }
    Some(
        DateTime::from_timestamp(timestamp, 0)?
            .with_timezone(&Local)
            .date_naive(),
    )
}

fn period_delta(a: &Account, start: NaiveDate, end: NaiveDate) -> Option<i32> {
    let mut readings = a
        .progress
        .points
        .iter()
        .copied()
        .filter(|(t, _)| local_day(*t).is_some_and(|day| (start..=end).contains(&day)));
    let (mut previous, first) = readings.next()?;
    let mut last = None;
    for (t, value) in readings {
        if t <= previous || !same_year(previous, t) {
            return None;
        }
        // An unranked reading breaks comparability even if the player ranks again.
        last = Some(value?);
        previous = t;
    }
    last?.checked_sub(first?)
}

/// The record is already keyed by match ID. Legacy flags without a game cannot
/// be assigned to a date, so they contribute only to the undated count.
pub fn session(a: &Account, start: NaiveDate, end: NaiveDate) -> Session<'_> {
    let mut games = a.record.timeline();
    let mut undated = a.record.totals().1.saturating_sub(games.len());
    games.retain(|g| match local_day(g.ended) {
        Some(day) => (start..=end).contains(&day),
        None => {
            undated += 1;
            false
        }
    });
    games.reverse();
    Session {
        undated,
        seconds: games.iter().map(|g| g.seconds).sum(),
        wins: games.iter().filter(|g| g.win).count(),
        streak: current_streak(games.iter().copied()),
        delta: period_delta(a, start, end),
        games,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Match;

    fn at(day: NaiveDate, hour: u32, minute: u32) -> DateTime<Local> {
        day.and_hms_opt(hour, minute, 0)
            .unwrap()
            .and_local_timezone(Local)
            .single()
            .unwrap()
    }

    #[test]
    fn local_session_deduplicates_and_counts_undated_results_separately() {
        let mut a = Account {
            record: serde_json::from_str(r#"{"results":{"legacy":true}}"#).unwrap(),
            ..Default::default()
        };
        let start = NaiveDate::from_ymd_opt(2026, 2, 10).unwrap();
        let end = start + chrono::Days::new(6);
        for (id, ended, win) in [
            ("previous", at(start.pred_opt().unwrap(), 23, 59), true),
            ("first", at(start, 0, 0), false),
            ("next", at(end.succ_opt().unwrap(), 0, 0), true),
            ("last", at(end, 23, 59), true),
            ("middle", at(start, 10, 0), true),
        ] {
            let game = Match {
                id: id.into(),
                ended: ended.to_utc().to_rfc3339(),
                win,
                seconds: 900,
                ..Default::default()
            };
            a.record.capture(&[game.clone(), game]);
        }
        a.record.capture(&[Match {
            id: "unknown".into(),
            win: true,
            seconds: 1200,
            ..Default::default()
        }]);
        let week = session(&a, start, end);
        assert_eq!(week.undated, 2);
        assert_eq!((week.games.len(), week.wins, week.seconds), (3, 2, 2700));
        assert_eq!(week.games[0].ended, at(end, 23, 59).timestamp());
        assert_eq!(week.streak, Some((true, 2)));
        assert_eq!(session(&a, end, end).streak, Some((true, 1)));
        let empty = session(&a, start.succ_opt().unwrap(), end.pred_opt().unwrap());
        assert_eq!(
            (empty.games.len(), empty.undated, empty.streak),
            (0, 2, None)
        );
    }

    #[test]
    fn session_net_uses_only_comparable_readings_inside_the_period() {
        let mut a = Account::default();
        let start = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let end = start + chrono::Days::new(2);
        let new_year = start + chrono::Days::new(6);
        a.progress.points = vec![
            (at(start.pred_opt().unwrap(), 12, 0).timestamp(), None),
            (at(start, 12, 0).timestamp(), Some(510)),
            (at(start, 13, 0).timestamp(), Some(530)),
            (at(end, 12, 0).timestamp(), Some(503)),
            (at(new_year, 12, 0).timestamp(), Some(525)),
        ];
        assert_eq!(session(&a, start, end).delta, Some(-7));
        assert_eq!(session(&a, end, end).delta, None);
        assert_eq!(session(&a, start, new_year).delta, None);
        a.progress.points[2].1 = None;
        assert_eq!(session(&a, start, end).delta, None);
    }
    #[test]
    fn lp_samples_deduplicate_and_respect_promotions() {
        let mut a = Account::default();
        for (i, (rank, lp)) in [("Gold I", 89), ("Platinum IV", 16), ("Platinum IV", 6)]
            .into_iter()
            .enumerate()
        {
            a.rank = rank.into();
            a.lp = lp;
            a.last_sync = format!("2026-03-1{i}T12:00:00Z");
            sample(&mut a);
            sample(&mut a);
            assert_eq!(a.progress.points.len(), i + 1);
            if i == 1 {
                assert_eq!(last_delta(&a), Some(27))
            }
        }
        assert_eq!(last_delta(&a), Some(-10));
        a.progress.goal = "Gold I".into();
        assert!(achieved(&a));
        a.rank = "Unranked".into();
        a.last_sync = "2026-03-13T12:00:00Z".into();
        sample(&mut a);
        assert!(last_delta(&a).is_none() && !achieved(&a));
    }
    #[test]
    fn apex_shares_lp_and_year_breaks_series() {
        let mut a = Account::default();
        for (t, r, n) in [
            ("2026-12-30", "Master", 503),
            ("2026-12-31", "Grandmaster", 510),
            ("2027-01-03", "Diamond II", 3),
        ] {
            a.last_sync = format!("{t}T15:00:00Z");
            a.rank = r.into();
            a.lp = n;
            sample(&mut a);
            if n == 510 {
                assert_eq!(last_delta(&a), Some(7))
            }
        }
        assert_eq!(last_delta(&a), None);
    }
}
