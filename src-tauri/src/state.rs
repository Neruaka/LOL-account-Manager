use crate::db;
use crate::error::AppResult;
use crate::riot::RiotClient;
use crate::types::LiveSnapshotDto;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub db_path: PathBuf,
    pub riot_client: RiotClient,
    pub live_snapshot: Arc<RwLock<LiveSnapshotDto>>,
}

impl AppState {
    pub fn new(db_path: PathBuf) -> Self {
        Self {
            db_path,
            riot_client: RiotClient::new(),
            live_snapshot: Arc::new(RwLock::new(LiveSnapshotDto {
                updated_at: db::now_iso(),
                accounts_in_game: Vec::new(),
            })),
        }
    }

    pub fn connection(&self) -> AppResult<rusqlite::Connection> {
        db::open(&self.db_path)
    }

    pub async fn in_game_ids(&self) -> HashSet<String> {
        let snapshot = self.live_snapshot.read().await;
        snapshot
            .accounts_in_game
            .iter()
            .map(|account| account.account_id.clone())
            .collect()
    }
}
