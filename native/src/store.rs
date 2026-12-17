use crate::model::{Account, Data, Match};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::{cell::Cell, path::Path};
use zeroize::Zeroizing;

pub struct Store {
    db: Connection,
    revision: Cell<i64>,
}

fn storage_error(err: rusqlite::Error) -> String {
    format!("Unable to access the local vault. {err}")
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create vault folder. {e}"))?;
        }
        let db = Connection::open(path).map_err(storage_error)?;
        db.execute_batch(
            "PRAGMA trusted_schema = OFF;
             PRAGMA synchronous = FULL;
             CREATE TABLE IF NOT EXISTS vault (
               id INTEGER PRIMARY KEY CHECK(id = 1),
               version INTEGER NOT NULL,
               revision INTEGER NOT NULL CHECK(revision > 0),
               payload BLOB NOT NULL
             );",
        )
        .map_err(storage_error)?;
        Ok(Self {
            db,
            revision: Cell::new(0),
        })
    }

    pub fn load(&self) -> Result<Data, String> {
        self.revision.set(0);
        let row = self
            .db
            .query_row(
                "SELECT version, revision, payload FROM vault WHERE id = 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, Vec<u8>>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_error)?;
        let Some((version, revision, ciphertext)) = row else {
            return Ok(Data::default());
        };
        if version != 1 {
            return Err("This vault needs another version of LeagueDesk.".into());
        }
        let plaintext = dpapi::transform(&ciphertext, dpapi::Action::Decrypt)?;
        let data = serde_json::from_slice(&plaintext)
            .map_err(|_| "The vault contains an unreadable record. No changes were made.")?;
        self.revision.set(revision);
        Ok(data)
    }

    pub fn save(&self, data: &Data) -> Result<(), String> {
        let encoded =
            Zeroizing::new(serde_json::to_vec(data).map_err(|_| "Could not encode the vault.")?);
        let ciphertext = dpapi::transform(&encoded, dpapi::Action::Encrypt)?;
        drop(encoded);
        let revision = self.revision.get();
        let next = revision
            .checked_add(1)
            .ok_or("Vault revision limit reached.")?;
        let tx = self.db.unchecked_transaction().map_err(storage_error)?;
        // A second launcher window must never silently erase edits from the first one.
        let changed = if revision == 0 {
            tx.execute(
                "INSERT INTO vault VALUES (1, 1, 1, ?1) ON CONFLICT(id) DO NOTHING",
                [ciphertext.as_slice()],
            )
        } else {
            tx.execute(
                "UPDATE vault SET revision = ?1, payload = ?2
                 WHERE id = 1 AND revision = ?3 AND version = 1",
                params![next, ciphertext.as_slice(), revision],
            )
        }
        .map_err(storage_error)?;
        if changed != 1 {
            return Err(
                "The vault changed in another window. Reopen LeagueDesk before editing.".into(),
            );
        }
        tx.commit().map_err(storage_error)?;
        self.revision.set(next);
        Ok(())
    }

    pub fn import_legacy(&self, path: &Path) -> Result<Data, String> {
        let mut source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| "Cannot open the old LoL Account Manager database for reading.")?;
        source
            .execute_batch(
                "PRAGMA trusted_schema = OFF;
             PRAGMA temp_store = MEMORY;
             PRAGMA query_only = ON;",
            )
            .map_err(storage_error)?;
        let tx = source.transaction().map_err(storage_error)?;
        let data = read_legacy(&tx).map_err(|_| {
            "Could not read the LoL Account Manager database. Check its format and try again."
        })?;
        tx.commit().map_err(storage_error)?;
        Ok(data)
    }
}

fn read_legacy(db: &Connection) -> rusqlite::Result<Data> {
    let mut data = db.query_row(
        "SELECT riot_api_key, platform_region, auto_open_companion, live_poll_seconds
         FROM settings WHERE id = 1",
        [],
        |r| {
            Ok(Data {
                api_key: r.get(0)?,
                region: r.get(1)?,
                companion: r.get(2)?,
                poll_seconds: r.get::<_, u64>(3)?.clamp(15, 300),
                ..Data::default()
            })
        },
    )?;
    let mut accounts = db.prepare(
        "SELECT id, coalesce(display_name, ''), riot_game_name, riot_tag_line, platform_region,
                login_username, login_password, coalesce(puuid, ''), is_live_enabled, rank_tier,
                coalesce(rank_division, ''), coalesce(rank_lp, 0), coalesce(last_rank_sync_at, '')
         FROM accounts ORDER BY updated_at DESC, id",
    )?;
    let mut history = db.prepare(
        "SELECT match_id, queue_label, champion_name, win, kills, deaths, assists,
                game_end_at, duration_seconds
         FROM matches WHERE account_id = ?1 ORDER BY game_end_at DESC",
    )?;
    let mut rows = accounts.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let mut rank = row.get::<_, String>(9)?.to_ascii_lowercase();
        if let Some(first) = rank.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        let division: String = row.get(10)?;
        if !division.is_empty() {
            rank.push(' ');
            rank.push_str(&division);
        }
        let matches = history
            .query_map([&id], |r| {
                Ok(Match {
                    id: r.get(0)?,
                    queue: r.get(1)?,
                    champion: r.get(2)?,
                    win: r.get(3)?,
                    kills: r.get(4)?,
                    deaths: r.get(5)?,
                    assists: r.get(6)?,
                    ended: r.get(7)?,
                    seconds: r.get(8)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        data.accounts.push(Account {
            id,
            label: row.get(1)?,
            name: row.get(2)?,
            tag: row.get(3)?,
            region: row.get(4)?,
            username: row.get(5)?,
            password: row.get(6)?,
            puuid: row.get(7)?,
            icon_id: None,
            accent: 0,
            live_enabled: row.get(8)?,
            rank,
            lp: row.get(11)?,
            last_sync: row.get(12)?,
            last_played: String::new(),
            matches,
            record: Default::default(),
            progress: Default::default(),
            favorite: false,
            autofill: false,
            submit_login: false,
        });
    }
    Ok(data)
}

#[cfg(windows)]
mod dpapi {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    };
    use zeroize::{Zeroize, Zeroizing};

    pub enum Action {
        Encrypt,
        Decrypt,
    }

    pub fn transform(bytes: &[u8], action: Action) -> Result<Zeroizing<Vec<u8>>, String> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: bytes
                .len()
                .try_into()
                .map_err(|_| "Vault size limit reached.")?,
            pbData: bytes.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };
        // Both DPAPI calls treat the input buffer as read-only. User scope is the default.
        let ok = unsafe {
            match action {
                Action::Encrypt => CryptProtectData(
                    &input,
                    null(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                ),
                Action::Decrypt => CryptUnprotectData(
                    &input,
                    null_mut(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                ),
            }
        };
        if ok == 0 || output.pbData.is_null() {
            return Err(match action {
                Action::Encrypt => "Windows could not encrypt your changes. Nothing was saved.",
                Action::Decrypt => {
                    "Cannot unlock the vault. Use the original Windows account and device."
                }
            }
            .into());
        }
        // DPAPI owns a LocalAlloc buffer here. Wipe the content before releasing it.
        unsafe {
            let buf = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
            let value = Zeroizing::new(buf.to_vec());
            buf.zeroize();
            LocalFree(output.pbData.cast());
            Ok(value)
        }
    }
}

#[cfg(not(windows))]
mod dpapi {
    pub enum Action {
        Encrypt,
        Decrypt,
    }
    pub fn transform(_: &[u8], _: Action) -> Result<zeroize::Zeroizing<Vec<u8>>, String> {
        Err("LeagueDesk needs Windows to protect your accounts.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    struct TempFile(PathBuf);

    impl TempFile {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("league-{}.sqlite", uuid::Uuid::new_v4())))
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn legacy_import_returns_a_snapshot_without_changing_either_database() {
        let old = TempFile::new();
        Connection::open(&old.0)
            .unwrap()
            .execute_batch(
                "CREATE TABLE settings AS SELECT 1 id, 'key-example' riot_api_key,
                'EUW1' platform_region, 1 auto_open_companion, 90 live_poll_seconds;
             CREATE TABLE accounts AS SELECT 'a' id, NULL display_name, 'Étoile' riot_game_name,
                'star' riot_tag_line, 'NA1' platform_region, 'accountA' login_username,
                'fake-password' login_password, NULL puuid, 1 is_live_enabled,
                'GOLD' rank_tier, 'IV' rank_division, 27 rank_lp, NULL last_rank_sync_at,
                '2025-03-03' updated_at;
             CREATE TABLE matches AS SELECT 'a' account_id, 'NA1_17' match_id,
                'Solo' queue_label, 'Ezreal' champion_name, 1 win, 7 kills, 2 deaths,
                6 assists, '2025-03-01T10:00:00Z' game_end_at, 1500 duration_seconds;
             INSERT INTO matches VALUES ('b', 'NA1_15', 'Solo', 'Braum', 0,
                1, 0, 0, '2025-03-02T00:00:00Z', 600);",
            )
            .unwrap();
        let before = fs::read(&old.0).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let data = store.import_legacy(&old.0).unwrap();
        assert_eq!(data.api_key, "key-example");
        assert_eq!(data.region, "EUW1");
        assert!(data.companion);
        assert_eq!(data.accounts.len(), 1);
        let item = &data.accounts[0];
        assert_eq!(item.name, "Étoile");
        assert!(item.label.is_empty());
        assert_eq!(item.region, "NA1");
        assert_eq!(item.password, "fake-password");
        assert_eq!(item.rank, "Gold IV");
        assert_eq!(item.lp, 27);
        assert_eq!(item.matches.len(), 1);
        assert_eq!(item.matches[0].id, "NA1_17");
        assert!(item.matches[0].win);
        assert_eq!(fs::read(&old.0).unwrap(), before);
        assert!(store.load().unwrap().accounts.is_empty());
    }

    #[test]
    fn absent_legacy_file_is_never_created() {
        let path = TempFile::new();
        let store = Store::open(Path::new(":memory:")).unwrap();
        assert!(store.import_legacy(&path.0).is_err());
        assert!(!path.0.exists());
    }

    #[test]
    #[cfg(windows)]
    fn encrypted_roundtrip_rejects_stale_saves_and_corruption() {
        let path = TempFile::new();
        let data = Data {
            api_key: "test-key-not-for-storage-in-clear".into(),
            accounts: vec![Account {
                password: "example-secret-value".into(),
                ..Account::default()
            }],
            ..Data::default()
        };
        let first = Store::open(&path.0).unwrap();
        first.save(&data).unwrap();
        let disk = fs::read(&path.0).unwrap();
        for secret in [&data.api_key, &data.accounts[0].password] {
            assert!(!disk.windows(secret.len()).any(|p| p == secret.as_bytes()));
        }
        let second = Store::open(&path.0).unwrap();
        let mut current = second.load().unwrap();
        assert_eq!(current.api_key, data.api_key);
        assert_eq!(current.accounts[0].password, data.accounts[0].password);
        current.accounts.clear();
        second.save(&current).unwrap();
        assert!(first.save(&data).is_err());
        assert!(first.load().unwrap().accounts.is_empty());
        second
            .db
            .execute("UPDATE vault SET payload = x'0000'", [])
            .unwrap();
        let third = Store::open(&path.0).unwrap();
        assert!(third.load().is_err());
        assert!(third.save(&data).is_err());
    }
}
