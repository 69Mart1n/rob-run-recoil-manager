use super::*;
use crate::domain::{Calibration, Profile, Settings};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[test]
fn bloquea_exportacion_sin_calibracion() {
    let profile = Profile::base("kl-545:1", &Settings::default());
    assert!(generate(&profile, &Settings::default(), &Options::default()).is_err());
}

#[test]
fn valida_sintaxis_lua_54() {
    assert!(validate("local x <const> = 3").is_ok());
    assert!(validate("function OnEvent(").is_err());
}

#[test]
fn los_eventos_requieren_activacion_y_clic_fisico() {
    let settings = Settings::default();
    let mut profile = Profile::base("pdw90:1", &settings);
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[2.5, -7.5], [-3.5, -7.5]],
    });
    profile.calibrated_with = Some(settings.clone());
    let options = Options {
        trigger: Trigger::Mouse4,
        require_ads: false,
    };
    let program = generate(&profile, &settings, &options).unwrap();
    let lua = mlua::Lua::new();
    let pressed = Rc::new(Cell::new(true));
    let now = Rc::new(Cell::new(0));
    let moves = Rc::new(RefCell::new(Vec::new()));
    let global = lua.globals();
    for name in ["EnablePrimaryMouseButtonEvents", "OutputLogMessage"] {
        global
            .set(
                name,
                lua.create_function(|_, _: mlua::Value| Ok(())).unwrap(),
            )
            .unwrap();
    }
    let held = pressed.clone();
    global
        .set(
            "IsMouseButtonPressed",
            lua.create_function(move |_, _: i32| Ok(held.get()))
                .unwrap(),
        )
        .unwrap();
    let clock = now.clone();
    global
        .set(
            "GetRunningTime",
            lua.create_function(move |_, ()| Ok(clock.get())).unwrap(),
        )
        .unwrap();
    let clock = now.clone();
    global
        .set(
            "Sleep",
            lua.create_function(move |_, delay: i32| {
                clock.set(clock.get() + delay);
                Ok(())
            })
            .unwrap(),
        )
        .unwrap();
    let recorded = moves.clone();
    global
        .set(
            "MoveMouseRelative",
            lua.create_function(move |_, delta: (i32, i32)| {
                recorded.borrow_mut().push(delta);
                Ok(())
            })
            .unwrap(),
        )
        .unwrap();
    lua.load(program).exec().unwrap();
    let event: mlua::Function = global.get("OnEvent").unwrap();
    event.call::<()>(("PROFILE_ACTIVATED", 0)).unwrap();
    event.call::<()>(("MOUSE_BUTTON_PRESSED", 1)).unwrap();
    assert!(moves.borrow().is_empty());
    event.call::<()>(("MOUSE_BUTTON_PRESSED", 4)).unwrap();
    event.call::<()>(("MOUSE_BUTTON_PRESSED", 1)).unwrap();
    let sum = moves
        .borrow()
        .iter()
        .fold((0, 0), |(x, y), (dx, dy)| (x + dx, y + dy));
    assert_eq!(sum, (1, 15));
    let before = moves.borrow().len();
    pressed.set(false);
    event.call::<()>(("MOUSE_BUTTON_PRESSED", 1)).unwrap();
    assert_eq!(moves.borrow().len(), before);
    pressed.set(true);
    event.call::<()>(("PROFILE_DEACTIVATED", 0)).unwrap();
    event.call::<()>(("MOUSE_BUTTON_PRESSED", 1)).unwrap();
    assert_eq!(moves.borrow().len(), before);
}

#[test]
fn botones_de_bloqueo_y_configuracion_cambiada() {
    let mut settings = Settings::default();
    let mut profile = Profile::base("pdw90:1", &settings);
    profile.calibration = Some(Calibration::Manual {
        deltas: vec![[0.0, -10.0]],
    });
    profile.calibrated_with = Some(settings.clone());
    let options = Options {
        trigger: Trigger::ScrollLock,
        require_ads: false,
    };
    let script = generate(&profile, &settings, &options).unwrap();
    assert!(script.contains("local lock_key = \"scrolllock\""));
    assert!(script.contains("IsKeyLockOn(lock_key)"));
    settings.dpi = 1600;
    assert!(generate(&profile, &settings, &options).is_err());
}
