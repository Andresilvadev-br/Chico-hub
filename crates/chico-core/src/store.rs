//! Persistência local em SQLite.
use crate::battery::Sample;
use crate::profile::{GLOBAL, Profile};
use crate::settings::Settings;
use crate::{Result, now_ms};
use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::path::Path;

pub struct Store {
    db: Mutex<Connection>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS battery(device TEXT NOT NULL, at INTEGER NOT NULL, percent INTEGER NOT NULL, charging INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS battery_idx ON battery(device, at);
CREATE TABLE IF NOT EXISTS profiles(id TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS history(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, kind TEXT NOT NULL, subject TEXT NOT NULL, value TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS history_idx ON history(kind, at);
CREATE TABLE IF NOT EXISTS devices(id TEXT PRIMARY KEY, value TEXT NOT NULL);
";

/// Linhas de histórico guardadas por tipo.
const HISTORY_KEEP: i64 = 500;

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let db = match Self::prepare(path) {
            Ok(db) => db,
            Err(e) => {
                // Banco corrompido: preserva o arquivo para análise e recomeça, em vez de não abrir o app.
                log::error!("banco de dados inválido, recriando: {e}");
                let _ = std::fs::rename(path, path.with_extension(format!("corrompido-{}", now_ms())));
                Self::prepare(path)?
            }
        };
        Ok(Store { db: Mutex::new(db) })
    }

    pub fn memory() -> Store {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(SCHEMA).unwrap();
        Store { db: Mutex::new(db) }
    }

    fn prepare(path: &Path) -> Result<Connection> {
        let db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(3))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.execute_batch(SCHEMA)?;
        db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0)).and_then(|s| {
            if s == "ok" { Ok(()) } else { Err(rusqlite::Error::InvalidQuery) }
        })?;
        Ok(db)
    }

    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let s: Option<String> =
            self.db.lock().query_row("SELECT value FROM kv WHERE key=?1", [key], |r| r.get(0)).optional().ok()?;
        serde_json::from_str(&s?).ok()
    }
    pub fn set<T: Serialize>(&self, key: &str, v: &T) -> Result<()> {
        let s = serde_json::to_string(v)?;
        self.db.lock().execute(
            "INSERT INTO kv VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, s],
        )?;
        Ok(())
    }
    pub fn remove(&self, key: &str) -> Result<()> {
        self.db.lock().execute("DELETE FROM kv WHERE key=?1", [key])?;
        Ok(())
    }

    pub fn settings(&self) -> Settings {
        self.get::<Settings>("settings").unwrap_or_default().sanitized()
    }

    // Bateria ---------------------------------------------------------------------------------

    /// Grava quando algo mudou ou a cada 10 minutos, para o histórico não crescer sem informação.
    pub fn add_battery(&self, device: &str, s: Sample) -> Result<bool> {
        let db = self.db.lock();
        let last: Option<(i64, u8, bool)> = db
            .query_row(
                "SELECT at,percent,charging FROM battery WHERE device=?1 ORDER BY at DESC LIMIT 1",
                [device],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((at, p, c)) = last
            && p == s.percent
            && c == s.charging
            && s.at - at < 600_000
        {
            return Ok(false);
        }
        db.execute("INSERT INTO battery VALUES(?1,?2,?3,?4)", params![device, s.at, s.percent, s.charging])?;
        Ok(true)
    }
    pub fn battery(&self, device: &str, since: i64) -> Result<Vec<Sample>> {
        let db = self.db.lock();
        let mut q =
            db.prepare_cached("SELECT at,percent,charging FROM battery WHERE device=?1 AND at>=?2 ORDER BY at")?;
        let r = q.query_map(params![device, since], |r| {
            Ok(Sample { at: r.get(0)?, percent: r.get(1)?, charging: r.get(2)? })
        })?;
        Ok(r.collect::<rusqlite::Result<_>>()?)
    }
    pub fn battery_devices(&self) -> Result<Vec<String>> {
        let db = self.db.lock();
        let mut q = db.prepare("SELECT DISTINCT device FROM battery")?;
        Ok(q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }
    pub fn prune(&self, battery_days: u16) -> Result<()> {
        let cut = now_ms() - battery_days as i64 * 86_400_000;
        let db = self.db.lock();
        db.execute("DELETE FROM battery WHERE at<?1", [cut])?;
        db.execute(
            "DELETE FROM history WHERE id IN (SELECT id FROM (SELECT id, ROW_NUMBER() OVER (PARTITION BY kind ORDER BY at DESC) n FROM history) WHERE n>?1)",
            [HISTORY_KEEP],
        )?;
        Ok(())
    }

    // Perfis ----------------------------------------------------------------------------------

    pub fn profiles(&self) -> Result<Vec<Profile>> {
        let db = self.db.lock();
        let mut q = db.prepare("SELECT value FROM profiles")?;
        let rows = q.query_map([], |r| r.get::<_, String>(0))?;
        let mut v: Vec<Profile> = rows.filter_map(|r| serde_json::from_str(&r.ok()?).ok()).collect();
        if !v.iter().any(|p| p.id == GLOBAL) {
            v.push(Profile { id: GLOBAL.into(), name: "Global".into(), enabled: true, ..Default::default() });
        }
        v.sort_by(|a, b| (a.id != GLOBAL, -a.priority, a.name.to_lowercase()).cmp(&(b.id != GLOBAL, -b.priority, b.name.to_lowercase())));
        Ok(v)
    }
    pub fn save_profile(&self, p: &Profile) -> Result<()> {
        let s = serde_json::to_string(p)?;
        self.db.lock().execute(
            "INSERT INTO profiles VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
            params![p.id, s],
        )?;
        Ok(())
    }
    pub fn delete_profile(&self, id: &str) -> Result<()> {
        self.db.lock().execute("DELETE FROM profiles WHERE id=?1", [id])?;
        Ok(())
    }

    // Histórico -------------------------------------------------------------------------------

    pub fn log(&self, kind: &str, subject: &str, v: Value) -> Result<()> {
        self.db.lock().execute(
            "INSERT INTO history(at,kind,subject,value) VALUES(?1,?2,?3,?4)",
            params![now_ms(), kind, subject, v.to_string()],
        )?;
        Ok(())
    }
    pub fn history(&self, kind: &str, subject: Option<&str>, limit: u32) -> Result<Vec<Value>> {
        let db = self.db.lock();
        let mut q = db.prepare_cached(
            "SELECT id,at,subject,value FROM history WHERE kind=?1 AND (?2 IS NULL OR subject=?2) ORDER BY id DESC LIMIT ?3",
        )?;
        let r = q.query_map(params![kind, subject, limit], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?, "at": r.get::<_, i64>(1)?, "subject": r.get::<_, String>(2)?,
                "value": serde_json::from_str::<Value>(&r.get::<_, String>(3)?).unwrap_or(Value::Null),
            }))
        })?;
        Ok(r.collect::<rusqlite::Result<_>>()?)
    }

    // Dados do usuário por dispositivo ------------------------------------------------------------

    pub fn device_data(&self, id: &str) -> Value {
        self.db
            .lock()
            .query_row("SELECT value FROM devices WHERE id=?1", [id], |r| r.get::<_, String>(0))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| json!({}))
    }
    pub fn patch_device(&self, id: &str, patch: Value) -> Result<Value> {
        let mut v = self.device_data(id);
        if let (Some(o), Value::Object(p)) = (v.as_object_mut(), patch) {
            for (k, x) in p {
                if x.is_null() {
                    o.remove(&k);
                } else {
                    o.insert(k, x);
                }
            }
        }
        self.db.lock().execute(
            "INSERT INTO devices VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
            params![id, v.to_string()],
        )?;
        Ok(v)
    }

    // Backup ----------------------------------------------------------------------------------

    pub fn export(&self) -> Result<Value> {
        let mut out = json!({"format": "chico-hub-backup", "version": 1, "created": now_ms()});
        let db = self.db.lock();
        for t in ["kv", "profiles", "devices"] {
            let key = if t == "kv" { "key" } else { "id" };
            let mut q = db.prepare(&format!("SELECT {key},value FROM {t}"))?;
            let mut m = serde_json::Map::new();
            for r in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                let (k, v) = r?;
                // Estado de sessão e transferências pertencem a esta máquina, não ao backup.
                if !k.starts_with("session.") {
                    m.insert(k, serde_json::from_str(&v)?);
                }
            }
            out[t] = Value::Object(m);
        }
        Ok(out)
    }
    pub fn import(&self, v: &Value) -> Result<()> {
        if v["format"] != "chico-hub-backup" || v["version"] != 1 {
            return Err(crate::Error::invalid(crate::tr("este arquivo não é um backup do CHICO HUB")));
        }
        for p in v["profiles"].as_object().into_iter().flatten() {
            serde_json::from_value::<Profile>(p.1.clone())?;
        }
        if !v["kv"]["settings"].is_null() {
            serde_json::from_value::<Settings>(v["kv"]["settings"].clone())?;
        }
        let mut db = self.db.lock();
        let tx = db.transaction()?;
        for t in ["kv", "profiles", "devices"] {
            for (k, x) in v[t].as_object().into_iter().flatten() {
                if k.starts_with("session.") {
                    continue;
                }
                tx.execute(&format!("INSERT OR REPLACE INTO {t} VALUES(?1,?2)"), params![k, x.to_string()])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("chico.db");
        {
            let s = Store::open(&f).unwrap();
            let mut st = s.settings();
            st.accent = "#ff0000".into();
            s.set("settings", &st).unwrap();
            s.save_profile(&Profile { id: "v".into(), name: "Valorant".into(), enabled: true, ..Default::default() }).unwrap();
        }
        let s = Store::open(&f).unwrap();
        assert_eq!(s.settings().accent, "#ff0000");
        assert_eq!(s.profiles().unwrap().iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["global", "v"]);
    }

    #[test]
    fn survives_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("chico.db");
        std::fs::write(&f, vec![7u8; 9000]).unwrap();
        let s = Store::open(&f).unwrap();
        s.set("a", &1).unwrap();
        assert_eq!(s.get::<i32>("a"), Some(1));
        assert!(std::fs::read_dir(dir.path()).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains("corrompido")));
    }

    #[test]
    fn battery_history_skips_repeats() {
        let s = Store::memory();
        let r = |at, percent| Sample { at, percent, charging: false };
        assert!(s.add_battery("d", r(0, 80)).unwrap());
        assert!(!s.add_battery("d", r(1000, 80)).unwrap());
        assert!(s.add_battery("d", r(2000, 79)).unwrap());
        assert!(s.add_battery("d", r(700_000, 79)).unwrap());
        assert_eq!(s.battery("d", 0).unwrap().len(), 3);
    }

    #[test]
    fn backup_round_trip_rejects_foreign_files() {
        let a = Store::memory();
        a.patch_device("x", json!({"nickname": "Meu mouse"})).unwrap();
        a.set("session.active", &1).unwrap();
        let dump = a.export().unwrap();
        assert!(dump["kv"].get("session.active").is_none());
        let b = Store::memory();
        b.import(&dump).unwrap();
        assert_eq!(b.device_data("x")["nickname"], "Meu mouse");
        assert!(b.import(&json!({"format": "outro"})).is_err());
    }
}
