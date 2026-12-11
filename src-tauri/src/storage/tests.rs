use super::*;
use crate::domain::Calibration;

#[test]
fn conserva_cambios_al_reabrir_y_no_repone_borrados() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "robrun-test-{}-{nonce}.sqlite3",
        std::process::id()
    ));
    let db = Database::open(&path).unwrap();
    let mut initial = db.snapshot().unwrap();
    assert_eq!(initial.profiles.len(), 46);
    assert_eq!(initial.settings.dpi, 800);
    let mut profile = initial.profiles.remove(0);
    let deleted_id = profile.id;
    db.delete(profile.id).unwrap();
    profile.id = 0;
    profile.name = "Mi calibración".into();
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[0.0, -15.0]],
    });
    profile.calibrated_with = Some(initial.settings.clone());
    let saved = db.save(profile).unwrap();
    drop(db);
    let reopened = Database::open(&path).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.profiles.len(), 46);
    assert!(snapshot.profiles.contains(&saved));
    assert!(snapshot.profiles.iter().all(|item| item.id != deleted_id));
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn importar_es_aditivo_y_respeta_version_y_calibracion() {
    let db = Database::with_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut profile = Profile::base("rc-5-56:3", &Settings::default());
    profile.id = 1;
    let imported = db
        .import(Transfer {
            version: 1,
            profile: profile.clone(),
        })
        .unwrap();
    assert_ne!(profile.id, imported.id);
    assert_eq!(profile.variant, imported.variant);
    profile.variant = "inexistente:3".into();
    assert!(db
        .import(Transfer {
            version: 1,
            profile: profile.clone()
        })
        .is_err());
    assert!(db
        .import(Transfer {
            version: 2,
            profile
        })
        .is_err());
    assert_eq!(db.snapshot().unwrap().profiles.len(), 47);
}

#[test]
fn agrega_cb45_a_una_base_anterior_sin_recrear_borrados() {
    let db = Database::with_connection(Connection::open_in_memory().unwrap()).unwrap();
    let connection = db.0.into_inner().unwrap();
    connection
        .execute(
            "DELETE FROM profiles WHERE json_extract(data, '$.variant') LIKE 'cb45:%'
               OR json_extract(data, '$.variant') LIKE 'jp-7:%'
               OR json_extract(data, '$.variant') LIKE 'mc-10:%'
               OR json_type(data, '$.initialCounts') = 'null' OR id = 1",
            [],
        )
        .unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    let migrated = Database::with_connection(connection)
        .unwrap()
        .snapshot()
        .unwrap();
    assert_eq!(migrated.profiles.len(), 45);
    assert_eq!(
        migrated
            .profiles
            .iter()
            .filter(|p| p.variant.starts_with("cb45:"))
            .count(),
        3
    );
    assert!(migrated.profiles.iter().all(|p| p.id != 1));
}

#[test]
fn migra_los_perfiles_base_anteriores_al_movimiento_continuo() {
    let db = Database::with_connection(Connection::open_in_memory().unwrap()).unwrap();
    let connection = db.0.into_inner().unwrap();
    connection
        .execute_batch(
            "UPDATE profiles SET data = json_remove(data, '$.initialCounts') WHERE id = 1;
             UPDATE profiles SET data = json_set(data, '$.initialCounts', 8) WHERE id = 2;
             UPDATE profiles SET data = json_set(data, '$.initialCounts', 3) WHERE id = 3;
             UPDATE profiles SET data = json_set(data, '$.initialCounts', 1, '$.name', 'Personal') WHERE id = 4;
             UPDATE profiles SET data = json_set(data, '$.initialCounts', 1, '$.intensity', 50) WHERE id = 5;
             UPDATE profiles SET data = json_set(data, '$.initialCounts', 1, '$.calibration',
                 json('{\"kind\":\"manual\",\"deltas\":[[0,-12]]}'),
                 '$.calibratedWith', json((SELECT data FROM settings WHERE id = 1))) WHERE id = 6;
             DELETE FROM profiles WHERE id = 7
                 OR json_extract(data, '$.variant') LIKE 'jp-7:%'
                 OR json_extract(data, '$.variant') LIKE 'mc-10:%'
                 OR json_type(data, '$.initialCounts') = 'null';
             UPDATE profiles SET data = json_remove(data, '$.continuous') WHERE id <= 6;",
        )
        .unwrap();
    connection.pragma_update(None, "user_version", 3).unwrap();

    let db = Database::with_connection(connection).unwrap();
    let snapshot = db.snapshot().unwrap();
    assert_eq!(snapshot.profiles.len(), 45);
    assert_eq!(
        snapshot.profiles[..6]
            .iter()
            .map(|p| p.initial_counts)
            .collect::<Vec<_>>(),
        vec![Some(2), Some(2), Some(3), Some(1), Some(1), Some(1)]
    );
    assert!(snapshot.profiles[0].continuous && snapshot.profiles[1].continuous);
    assert!(snapshot.profiles[2..6]
        .iter()
        .all(|profile| !profile.continuous));
    assert!(snapshot.profiles[5].calibration.is_some());
    assert!(snapshot.profiles.iter().all(|p| p.id != 7));

    let mut profile = snapshot.profiles[0].clone();
    profile.initial_counts = Some(1);
    db.save(profile).unwrap();
    let reopened = Database::with_connection(db.0.into_inner().unwrap()).unwrap();
    assert_eq!(
        reopened.snapshot().unwrap().profiles[0].initial_counts,
        Some(1)
    );
}

#[test]
fn actualiza_el_base_de_los_subfusiles_y_conserva_sus_ajustes_propios() {
    let db = Database::with_connection(Connection::open_in_memory().unwrap()).unwrap();
    let connection = db.0.into_inner().unwrap();
    connection
        .execute_batch(
            "DELETE FROM profiles WHERE json_extract(data, '$.variant') LIKE 'jp-7:%'
            OR json_extract(data, '$.variant') LIKE 'mc-10:%'
            OR json_type(data, '$.initialCounts') = 'null';
         UPDATE profiles SET data = json_set(data, '$.initialCounts', 2)
            WHERE json_extract(data, '$.variant') LIKE 'cb45:%';
         UPDATE profiles SET data = json_set(data, '$.intervalMs', 15)
            WHERE json_extract(data, '$.variant') = 'cb45:2';
         UPDATE profiles SET data = json_set(data, '$.intensity', 140)
            WHERE json_extract(data, '$.variant') = 'cb45:3';",
        )
        .unwrap();
    connection.pragma_update(None, "user_version", 4).unwrap();

    let db = Database::with_connection(connection).unwrap();
    let profiles = db.snapshot().unwrap().profiles;
    assert_eq!(profiles.len(), 46);
    let ump: Vec<_> = profiles
        .iter()
        .filter(|p| p.variant.starts_with("cb45:"))
        .collect();
    assert_eq!(
        ump.iter().map(|p| p.initial_counts).collect::<Vec<_>>(),
        vec![Some(3), Some(2), Some(2)]
    );
    assert_eq!(ump[1].interval_ms, 15);
    assert_eq!(ump[2].intensity, 140);
    let new_profile = profiles.iter().find(|p| p.variant == "jp-7:1").unwrap();
    db.delete(new_profile.id).unwrap();
    let reopened = Database::with_connection(db.0.into_inner().unwrap()).unwrap();
    assert!(reopened
        .snapshot()
        .unwrap()
        .profiles
        .iter()
        .all(|p| p.variant != "jp-7:1"));
}

#[test]
fn incorpora_19_variantes_sin_cambiar_perfiles_guardados_y_conserva_nulos() {
    let db = Database::with_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut saved = db
        .snapshot()
        .unwrap()
        .profiles
        .into_iter()
        .find(|p| p.variant == "cb45:3")
        .unwrap();
    saved.initial_counts = Some(7);
    saved.intensity = 130;
    db.save(saved.clone()).unwrap();
    let connection = db.0.into_inner().unwrap();
    connection
        .execute(
            "DELETE FROM profiles WHERE json_type(data, '$.initialCounts') = 'null'",
            [],
        )
        .unwrap();
    connection.pragma_update(None, "user_version", 5).unwrap();
    let db = Database::with_connection(connection).unwrap();
    let snapshot = db.snapshot().unwrap();
    assert_eq!(snapshot.profiles.len(), 46);
    assert_eq!(
        snapshot
            .profiles
            .iter()
            .filter(|p| p.initial_counts.is_none())
            .count(),
        19
    );
    assert!(snapshot.profiles.contains(&saved));
    let pending = snapshot
        .profiles
        .iter()
        .find(|p| p.variant == "lm-249:2")
        .unwrap();
    let json = serde_json::to_string(&Transfer {
        version: 1,
        profile: pending.clone(),
    })
    .unwrap();
    assert!(json.contains("\"initialCounts\":null"));
    let imported = db.import(serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(imported.initial_counts, None);
}
