use crate::domain::{Outcome, Profile, Settings, Transfer, INITIAL_COUNTS, WEAPONS};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

pub struct Database(Mutex<Connection>);

#[derive(Serialize)]
pub struct Snapshot {
    pub settings: Settings,
    pub profiles: Vec<Profile>,
}

impl Database {
    pub fn open(path: &Path) -> Outcome<Self> {
        Self::with_connection(Connection::open(path).map_err(db_error)?)
    }

    fn with_connection(mut connection: Connection) -> Outcome<Self> {
        connection
            .busy_timeout(Duration::from_secs(3))
            .map_err(db_error)?;
        let tx = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let version: i64 = tx
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(db_error)?;
        if !(0..=6).contains(&version) {
            return Err("La base local corresponde a otra versión de la aplicación.".into());
        }
        if version == 0 {
            tx.execute_batch(
                "CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), data TEXT NOT NULL);
                 CREATE TABLE profiles (id INTEGER PRIMARY KEY AUTOINCREMENT, data TEXT NOT NULL);",
            )
            .map_err(db_error)?;
            let settings = Settings::default();
            tx.execute("INSERT INTO settings VALUES (1, ?1)", [encode(&settings)?])
                .map_err(db_error)?;
        }
        if version < 6 {
            let settings = settings_from(&tx)?;
            for weapon in WEAPONS.iter().filter(|weapon| {
                version == 0
                    || (version < 2 && weapon.id == "cb45")
                    || (version < 5 && matches!(weapon.id.as_str(), "jp-7" | "mc-10"))
                    || matches!(
                        weapon.id.as_str(),
                        "lm-249"
                            | "drm-14"
                            | "tag-12k"
                            | "ordr-12"
                            | "harris-500"
                            | "dp-9"
                            | "lbr-44"
                            | "vulture-50"
                    )
            }) {
                for item in &weapon.variants {
                    let profile = Profile::base(&item.id, &settings);
                    tx.execute(
                        "INSERT INTO profiles(data) VALUES (?1)",
                        [encode(&profile)?],
                    )
                    .map_err(db_error)?;
                }
            }
        }
        if (1..4).contains(&version) {
            tx.execute(
                "UPDATE profiles SET data = json_set(data, '$.initialCounts', ?1, '$.continuous', json('true'))
                 WHERE json_extract(data, '$.name') = 'Perfil base'
                   AND json_extract(data, '$.intensity') = 100
                   AND COALESCE(json_extract(data, '$.initialCounts'), 1) IN (1, 8)
                   AND COALESCE(json_extract(data, '$.continuous'), 0) = 0
                   AND json_extract(data, '$.calibration') IS NULL",
                [INITIAL_COUNTS],
            )
            .map_err(db_error)?;
        }
        if (1..5).contains(&version) {
            let mut update = tx
                .prepare(
                    "UPDATE profiles SET data = json_set(data, '$.initialCounts', ?1)
                     WHERE json_extract(data, '$.variant') = ?2
                       AND json_extract(data, '$.name') = 'Perfil base'
                       AND json_extract(data, '$.intensity') = 100
                       AND json_extract(data, '$.intervalMs') = 10
                       AND json_extract(data, '$.initialCounts') = 2
                       AND json_extract(data, '$.continuous') = 1
                       AND json_extract(data, '$.calibration') IS NULL",
                )
                .map_err(db_error)?;
            for (item, counts) in WEAPONS
                .iter()
                .flat_map(|weapon| &weapon.variants)
                .filter_map(|item| {
                    item.initial_counts
                        .filter(|&counts| counts != INITIAL_COUNTS)
                        .map(|counts| (item, counts))
                })
            {
                update.execute(params![counts, item.id]).map_err(db_error)?;
            }
        }
        if version < 6 {
            tx.pragma_update(None, "user_version", 6)
                .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)?;
        Ok(Self(Mutex::new(connection)))
    }

    fn connection(&self) -> Outcome<MutexGuard<'_, Connection>> {
        self.0
            .lock()
            .map_err(|_| "La base local quedó ocupada. Reiniciá la aplicación.".into())
    }

    pub fn snapshot(&self) -> Outcome<Snapshot> {
        let conn = self.connection()?;
        let settings = settings_from(&conn)?;
        let mut stmt = conn
            .prepare("SELECT id, data FROM profiles ORDER BY id")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db_error)?;
        let mut profiles = Vec::new();
        for row in rows {
            let (id, data) = row.map_err(db_error)?;
            let mut profile: Profile = decode(&data)?;
            profile.id = id;
            profiles.push(profile);
        }
        Ok(Snapshot { settings, profiles })
    }

    pub fn settings(&self) -> Outcome<Settings> {
        settings_from(&*self.connection()?)
    }

    pub fn save_settings(&self, mut settings: Settings) -> Outcome<Settings> {
        settings.mouse = settings.mouse.trim().to_owned();
        settings.check()?;
        self.connection()?
            .execute(
                "UPDATE settings SET data = ?1 WHERE id = 1",
                [encode(&settings)?],
            )
            .map_err(db_error)?;
        Ok(settings)
    }

    pub fn save(&self, mut profile: Profile) -> Outcome<Profile> {
        profile.name = profile.name.trim().to_owned();
        profile.check()?;
        let conn = self.connection()?;
        let data = encode(&profile)?;
        if profile.id == 0 {
            conn.execute("INSERT INTO profiles(data) VALUES (?1)", [data])
                .map_err(db_error)?;
            profile.id = conn.last_insert_rowid();
        } else if conn
            .execute(
                "UPDATE profiles SET data = ?1 WHERE id = ?2",
                params![data, profile.id],
            )
            .map_err(db_error)?
            == 0
        {
            return Err("El perfil ya no está disponible.".into());
        }
        Ok(profile)
    }

    pub fn delete(&self, id: i64) -> Outcome<()> {
        let affected = self
            .connection()?
            .execute("DELETE FROM profiles WHERE id = ?1", [id])
            .map_err(db_error)?;
        if affected == 0 {
            return Err("El perfil ya no está disponible.".into());
        }
        Ok(())
    }

    pub fn import(&self, mut transfer: Transfer) -> Outcome<Profile> {
        if transfer.version != 1 {
            return Err("La versión del archivo de perfil no es compatible.".into());
        }
        transfer.profile.id = 0;
        self.save(transfer.profile)
    }
}

fn settings_from(conn: &Connection) -> Outcome<Settings> {
    let data: String = conn
        .query_row("SELECT data FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .map_err(db_error)?;
    decode(&data)
}

fn encode(value: &impl Serialize) -> Outcome<String> {
    serde_json::to_string(value).map_err(|err| format!("No se pudieron preparar los datos. {err}"))
}

fn decode<T: serde::de::DeserializeOwned>(data: &str) -> Outcome<T> {
    serde_json::from_str(data)
        .map_err(|err| format!("No se pudieron leer los datos de la base. {err}"))
}

fn db_error(err: rusqlite::Error) -> String {
    format!("Error de SQLite. {err}")
}

#[cfg(test)]
mod tests;
