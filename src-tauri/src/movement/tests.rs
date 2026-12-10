use super::*;
use crate::domain::{Calibration, WEAPONS};

#[test]
fn activa_todas_las_versiones_con_perfil_base() {
    let settings = Settings::default();
    for weapon in WEAPONS.iter() {
        for item in &weapon.variants {
            let base = Profile::base(&item.id, &settings);
            let plan = for_activation(&base, &settings).unwrap();
            assert!(plan.initial);
            let continuous = plan.continuous.unwrap();
            assert_eq!(
                (continuous.dy_hundredths, continuous.interval_ms),
                (item.initial_counts * 100, 10)
            );
            assert!(plan.steps.is_empty());
            assert!(base.calibration.is_none());
        }
    }
}

#[test]
fn activacion_vertical_conserva_solo_los_tramos_hacia_abajo() {
    let settings = Settings::default();
    let mut profile = Profile::base("kl-545:1", &settings);
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[8.0, -20.0], [-9.0, 12.0], [0.0, -10.0]],
    });
    profile.calibrated_with = Some(settings.clone());
    let plan = for_activation(&profile, &settings).unwrap();
    assert!(!plan.initial);
    assert!(plan.steps.iter().all(|step| step.dx == 0 && step.dy >= 0));
    assert_eq!(plan.steps.iter().map(|step| step.dy).sum::<i32>(), 30);
    assert!(compile(&profile, &settings)
        .unwrap()
        .iter()
        .any(|step| step.dx != 0));
}

#[test]
fn usa_el_ajuste_inicial_si_la_muestra_es_solo_horizontal() {
    let settings = Settings::default();
    let mut profile = Profile::base("kl-545:1", &settings);
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[5.0, 0.0]],
    });
    profile.calibrated_with = Some(settings.clone());
    let plan = for_activation(&profile, &settings).unwrap();
    assert!(plan.initial);
    assert_eq!(plan.continuous.unwrap().dy_hundredths, 200);
}

#[test]
fn conserva_la_calibracion_guardada_y_usa_ajuste_si_cambia_el_mouse() {
    let mut settings = Settings::default();
    let mut profile = Profile::base("kl-545:1", &settings);
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[0.0, -29.0]],
    });
    profile.calibrated_with = Some(settings.clone());
    let measured = for_activation(&profile, &settings).unwrap();
    assert!(!measured.initial);
    assert_eq!(measured.steps.iter().map(|step| step.dy).sum::<i32>(), 29);
    settings.dpi = 1600;
    assert!(for_activation(&profile, &settings).unwrap().initial);
    assert!(profile.calibration.is_some());
}

#[test]
fn el_ajuste_constante_no_crea_datos_de_retroceso() {
    let settings = Settings::default();
    let mut profile = Profile::base("pdw90:1", &settings);
    profile.continuous = false;
    profile.initial_counts = 3;
    let plan = for_activation(&profile, &settings).unwrap();
    assert!(variant(&profile.variant).unwrap().pattern.is_none());
    assert!(plan.steps.iter().all(|step| step.dx == 0));
    assert_eq!(plan.steps.iter().map(|step| step.dy).sum::<i32>(), 3 * 49);
}

#[test]
fn lee_perfiles_anteriores_y_rechaza_activacion_de_intensidad_cero() {
    let profile: Profile = serde_json::from_str(
        r#"{
        "name":"Perfil base", "variant":"kl-545:1", "intensity":0,
        "intervalMs":10, "calibration":null, "calibratedWith":null
    }"#,
    )
    .unwrap();
    assert_eq!(profile.initial_counts, 1);
    assert!(for_activation(&profile, &Settings::default()).is_err());
}

#[test]
fn un_perfil_anterior_personalizado_conserva_su_patron() {
    let settings = Settings::default();
    for (id, before, after) in [("kl-545:2", 20, 164), ("cb45:3", 22, 175)] {
        let mut profile = Profile::base(id, &settings);
        profile.continuous = false;
        profile.initial_counts = 8;
        let current = for_activation(&profile, &settings).unwrap();
        assert_eq!(current.steps.iter().map(|step| step.dy).sum::<i32>(), after);
        profile.initial_counts = 1;
        let previous = for_activation(&profile, &settings).unwrap();
        assert_eq!(
            previous.steps.iter().map(|step| step.dy).sum::<i32>(),
            before
        );
        assert_eq!(
            current.steps.last().unwrap().ms,
            previous.steps.last().unwrap().ms
        );
    }
}

#[test]
fn el_movimiento_continuo_respeta_fuerza_e_intervalo_del_usuario() {
    let mut profile = Profile::base("kl-545:2", &Settings::default());
    profile.initial_counts = 50;
    profile.interval_ms = 17;
    profile.intensity = 150;
    let plan = for_activation(&profile, &Settings::default()).unwrap();
    let continuous = plan.continuous.unwrap();
    assert_eq!(
        (continuous.dy_hundredths, continuous.interval_ms),
        (7500, 17)
    );
}
