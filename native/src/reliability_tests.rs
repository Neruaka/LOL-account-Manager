//! Exercise the real queue, UI messages and vault without starting Riot workers.
use super::{
    create_desk, keys::Purpose, model::Match, riot, sync::Status, Account, Data, Desk, Msg, Page,
    ResultMsg, Store,
};
use std::{
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};

const ID: &str = "canary-profile";

#[test]
fn saving_streamer_preferences_does_not_apply_hidden_drafts() {
    let mut d = fixture();
    d.go(Page::Settings);
    d.prefs.poll = "60".into();
    d.prefs.timeout = "20".into();
    d.prefs.key.clear();
    d.prefs.path = "canary-unsaved".into();
    let _ = d.update(Msg::Streamer(true));
    let _ = d.update(Msg::SaveSettings);
    let saved = d.store.load().unwrap();
    assert!(saved.streamer);
    assert_eq!(saved.poll_seconds, 60);
    assert_eq!(saved.api_key, "canary-key");
    assert_eq!(
        saved.client_path,
        r"C:\canary-folder\RiotClientServices.exe"
    );
}

#[test]
fn streamer_toggle_clears_inputs_and_keeps_real_identity_in_vault_only() {
    let mut d = fixture();
    let legacy: Data = serde_json::from_str("{}").unwrap();
    assert!(!legacy.streamer);
    d.search = "canary-name".into();
    d.picker_query = "canary-label".into();
    d.champion_query = "canary-tag".into();
    d.reveal = true;
    d.notify("canary-name synced.", false);
    let _ = d.update(Msg::Streamer(true));
    assert!(d.data.streamer && !d.reveal && d.notice.is_none());
    assert!(d.search.is_empty() && d.picker_query.is_empty() && d.champion_query.is_empty());
    let saved = d.store.load().unwrap();
    assert!(saved.streamer);
    assert_eq!(saved.accounts[0].name, "canary-name");
    assert_eq!(saved.accounts[0].password, "canary-password");
    for (english, alias) in [(false, "Compte 01"), (true, "Account 01")] {
        d.data.english = english;
        let a = d.account(ID).unwrap();
        assert_eq!(d.profile_name(a), alias);
        for text in [
            d.profile_id(a),
            d.notice_text("canary-name synced.", false),
            d.notice_text("canary-name login", false),
            d.notice_text("canary-folder", true),
        ] {
            assert!(!text.contains("canary"));
        }
    }
    let _ = d.update(Msg::ShowPassword(true));
    assert!(!d.reveal);
    let _ = d.update(Msg::Streamer(false));
    assert_eq!(d.profile_name(d.account(ID).unwrap()), "canary-label");
    assert!(!d.store.load().unwrap().streamer);
}

#[test]
fn switching_session_range_resets_pagination_and_calendar_date() {
    let mut d = fixture();
    let day = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let _ = d.update(Msg::Session(Some(day)));
    assert_eq!(d.session_day, Some(day));
    let _ = d.update(Msg::MoreSession);
    assert_eq!(d.session_limit, 24);
    let _ = d.update(Msg::SessionWeek);
    assert!(d.session_week && d.session_day.is_none());
    assert_eq!(d.session_limit, 12);
    let _ = d.update(Msg::Session(None));
    assert!(!d.session_week && d.session_day.is_none());
}

fn fixture() -> Desk {
    let data = Data {
        accounts: vec![Account {
            id: ID.into(),
            name: "canary-name".into(),
            tag: "canary-tag".into(),
            label: "canary-label".into(),
            region: "EUW1".into(),
            puuid: "canary-puuid".into(),
            username: "canary-login".into(),
            password: "canary-password".into(),
            last_sync: "2026-03-10T12:00:00Z".into(),
            matches: vec![Match {
                id: "EUW1_94003721".into(),
                ..Default::default()
            }],
            ..Default::default()
        }],
        api_key: "canary-key".into(),
        client_path: r"C:\canary-folder\RiotClientServices.exe".into(),
        ..Default::default()
    };
    let store = Store::open(Path::new(":memory:")).unwrap();
    store.save(&data).unwrap();
    create_desk(store, Default::default(), data, mpsc::channel().1)
}

fn reply(d: &mut Desk, generation: u64, result: Result<Account, &str>) {
    d.tx.send(ResultMsg::Synced(
        generation,
        ID.into(),
        result.map(Box::new).map_err(String::from),
    ))
    .unwrap();
    d.next_poll = Instant::now() + Duration::from_secs(3600);
    d.validating = true;
    let _ = d.tick();
    d.validating = false;
}

fn replace_key(d: &mut Desk, result: Result<(), String>) {
    let ticket = d.keys.begin(Purpose::Replace);
    d.finish_key(
        ticket,
        Purpose::Replace,
        "canary-replacement".into(),
        result,
    );
}

#[test]
fn replaced_key_ignores_late_success_and_denial_without_losing_retry() {
    for denied in [false, true] {
        let mut d = fixture();
        let generation = d.keys.generation;
        d.enqueue_sync(ID.into());
        let mut old = d.next_sync().unwrap();
        old.lp = 76;
        replace_key(&mut d, Ok(()));
        reply(
            &mut d,
            generation,
            if denied { Err(riot::DENIED) } else { Ok(old) },
        );
        assert!(!d.key_denied);
        assert_eq!(d.data.accounts[0].lp, 0);
        assert_eq!(d.sync_status(ID), Status::Queued);
        assert_eq!(d.pending_sync.len(), 1);
        assert_eq!(d.next_sync().unwrap().id, ID);
    }
}

#[test]
fn formatting_tag_does_not_cancel_an_active_job() {
    let mut d = fixture();
    d.enqueue_sync(ID.into());
    d.next_sync().unwrap();
    let _ = d.update(Msg::Details(ID.into()));
    let _ = d.update(Msg::Edit);
    d.draft.tag.insert(0, '#');
    let _ = d.update(Msg::Save);
    assert_eq!(d.sync_status(ID), Status::Running);
}
#[test]
fn region_change_discards_old_sync_even_when_the_local_id_survives() {
    for failure in [None, Some("timeout"), Some(riot::DENIED)] {
        let mut d = fixture();
        let generation = d.keys.generation;
        d.enqueue_sync(ID.into());
        let old = d.next_sync().unwrap();
        let _ = d.update(Msg::Details(ID.into()));
        let _ = d.update(Msg::Edit);
        d.draft.region = "NA1".into();
        let _ = d.update(Msg::Save);
        reply(&mut d, generation, failure.map_or(Ok(old), Err));
        assert_eq!(d.data.accounts[0].region, "NA1");
        assert!(d.data.accounts[0].matches.is_empty());
        assert!(!d.key_denied);
        assert_eq!(d.sync_status(ID), Status::Idle);
        let _ = d.update(Msg::RetryFailed);
        assert!(d.pending_sync.is_empty());
    }
}

#[test]
fn removed_profile_cannot_be_revived_by_late_results_or_retry() {
    let mut d = fixture();
    let generation = d.keys.generation;
    d.enqueue_sync(ID.into());
    d.next_sync().unwrap();
    let _ = d.update(Msg::Details(ID.into()));
    let _ = d.update(Msg::Navigate(Page::Delete));
    let _ = d.update(Msg::ConfirmDelete);
    reply(&mut d, generation, Err(riot::DENIED));
    let _ = d.update(Msg::RetryFailed);
    assert!(d.store.load().unwrap().accounts.is_empty());
    assert!(!d.key_denied);
    assert!(d.pending_sync.is_empty() && d.syncing.is_empty() && d.resume_sync.is_empty());
}

#[test]
fn denied_older_page_resumes_once_before_the_requested_refresh() {
    let mut d = fixture();
    let generation = d.keys.generation;
    d.enqueue_older(ID.into());
    d.next_sync().unwrap();
    d.enqueue_sync(ID.into());
    reply(&mut d, generation, Err(riot::DENIED));
    replace_key(&mut d, Err(riot::DENIED.into()));
    assert!(d.key_denied);
    assert_eq!(d.store.load().unwrap().api_key, "canary-key");
    assert!(d.next_sync().is_none());
    replace_key(&mut d, Ok(()));
    assert_eq!(d.pending_sync.len(), 1);
    let mut page = d.next_sync().unwrap();
    assert!(d.older.contains(ID));
    page.lp = 84;
    page.matches.clear();
    let generation = d.keys.generation;
    reply(&mut d, generation, Ok(page));
    assert_eq!(d.data.accounts[0].lp, 0);
    assert_eq!(d.data.accounts[0].matches.len(), 1);
    assert!(!d.older.contains(ID));
    assert_eq!(d.pending_sync.len(), 1);
    let refresh = d.next_sync().unwrap();
    reply(&mut d, generation, Ok(refresh));
    assert_eq!(d.sync_status(ID), Status::Success);
    assert!(d.pending_sync.is_empty() && d.resume_sync.is_empty());
}

#[test]
fn stale_vault_revision_prevents_false_sync_success() {
    // Two independent connections to one isolated SQLite database.
    let uri = format!("file:{}?mode=memory&cache=shared", uuid::Uuid::new_v4());
    let mut d = fixture();
    d.store = Store::open(Path::new(&uri)).unwrap();
    d.store.save(&d.data).unwrap();
    let generation = d.keys.generation;
    d.enqueue_sync(ID.into());
    let mut result = d.next_sync().unwrap();
    result.lp = 73;
    let other = Store::open(Path::new(&uri)).unwrap();
    let mut edited = other.load().unwrap();
    edited.accounts[0].lp = 14;
    other.save(&edited).unwrap();
    reply(&mut d, generation, Ok(result));
    assert_eq!(d.sync_status(ID), Status::Failed);
    assert_eq!(d.data.accounts[0].lp, 0);
    assert_eq!(other.load().unwrap().accounts[0].lp, 14);
}

#[test]
fn diagnostic_never_echoes_profile_fields_or_raw_errors() {
    let mut d = fixture();
    d.prefs.key = "canary-candidate".into();
    d.search = "canary-search".into();
    d.live.insert(ID.into(), Err("canary-scout".into()));
    let generation = d.keys.generation;
    d.enqueue_sync(ID.into());
    d.next_sync().unwrap();
    reply(&mut d, generation, Err("canary-network"));
    assert_eq!(d.sync_status(ID), Status::Failed);
    for english in [false, true] {
        d.data.english = english;
        let report = d.diagnostic().to_lowercase();
        assert!(report.contains(env!("CARGO_PKG_VERSION")));
        assert!(!report.contains("canary"));
        assert!(!report.contains("94003721"));
    }
}
