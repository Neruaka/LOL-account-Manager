//! Observed Solo/Duo ladder changes between successful syncs.
use crate::{model::Account, stats::DIVISIONS};
use chrono::{DateTime, Datelike, Utc};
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
    let games = a.record.timeline();
    let mut it = games.iter().rev().filter(|g| g.ended > 0);
    if let Some(last) = it.next() {
        (last.win, 1 + it.take_while(|g| g.win == last.win).count())
    } else {
        (false, 0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
