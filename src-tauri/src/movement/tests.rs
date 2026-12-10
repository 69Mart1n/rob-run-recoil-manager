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
            assert!(plan.steps.iter().any(|step| step.dy > 0));
            assert!(plan
                .steps
                .iter()
                .all(|step| step.dx == 0 && (0..=1).contains(&step.dy)));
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
    assert!(plan.steps.iter().any(|step| step.dy > 0));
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
