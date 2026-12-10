use super::*;

const GAME: Focus = Focus::Game(123);
const STEPS: [Step; 2] = [
    Step {
        ms: 10,
        dx: -1,
        dy: 3,
    },
    Step {
        ms: 20,
        dx: 0,
        dy: 3,
    },
];

fn sample(left: bool, caps: bool, focus: Focus) -> Sample {
    Sample { left, caps, focus }
}

#[test]
fn activa_con_un_clic_y_detiene_al_soltar() {
    let mut run = Session::new(sample(true, false, Focus::Manager));
    assert_eq!(run.phase(), Phase::Active);
    assert!(run.tick(sample(true, false, GAME), 100, &STEPS).is_none());
    run.tick(sample(false, false, GAME), 110, &STEPS);
    run.tick(sample(true, false, GAME), 120, &STEPS);
    assert_eq!(
        run.tick(sample(true, false, GAME), 130, &STEPS),
        Some(Motion {
            window: 123,
            dx: -1,
            dy: 3
        })
    );
    assert!(run.tick(sample(false, false, GAME), 140, &STEPS).is_none());
}

#[test]
fn bloq_mayus_alterna_por_pulsacion_y_requiere_un_clic_nuevo() {
    let mut run = Session::new(sample(false, false, Focus::Manager));
    run.tick(sample(true, false, GAME), 0, &STEPS);
    assert!(run.tick(sample(true, true, GAME), 10, &STEPS).is_none());
    assert_eq!(run.phase(), Phase::Paused);
    run.tick(sample(true, true, GAME), 15, &STEPS);
    assert_eq!(run.phase(), Phase::Paused);
    run.tick(sample(true, false, GAME), 20, &STEPS);
    run.tick(sample(true, true, GAME), 30, &STEPS);
    assert_eq!(run.phase(), Phase::Active);
    assert!(run.tick(sample(true, false, GAME), 60, &STEPS).is_none());
    run.tick(sample(false, false, GAME), 70, &STEPS);
    run.tick(sample(true, false, GAME), 80, &STEPS);
    assert!(run.tick(sample(true, false, GAME), 90, &STEPS).is_some());
}

#[test]
fn limita_el_envio_a_una_ventana_y_una_secuencia_por_clic() {
    let mut run = Session::new(sample(false, false, Focus::Other));
    run.tick(sample(false, true, Focus::Other), 1, &STEPS);
    assert_eq!(run.phase(), Phase::Active);
    run.tick(sample(true, false, GAME), 10, &STEPS);
    assert!(run
        .tick(sample(true, false, Focus::Game(456)), 20, &STEPS)
        .is_none());
    assert!(run.tick(sample(true, false, GAME), 40, &STEPS).is_none());
    run.tick(sample(false, false, GAME), 50, &STEPS);
    run.tick(sample(true, false, GAME), 60, &STEPS);
    assert!(run.tick(sample(true, false, GAME), 70, &STEPS).is_some());
    assert!(run.tick(sample(true, false, GAME), 80, &STEPS).is_some());
    assert!(run.tick(sample(true, false, GAME), 500, &STEPS).is_none());
}

#[test]
fn comprueba_el_nombre_del_ejecutable_del_juego() {
    let title: Vec<_> = r"C:\Juegos\ROB RUN\ROB RUN.exe".encode_utf16().collect();
    let manager: Vec<_> = r"C:\Juegos\ROB RUN\rob-run-recoil-manager.exe"
        .encode_utf16()
        .collect();
    let browser: Vec<_> = r"C:\Program Files\Browser\browser.exe"
        .encode_utf16()
        .collect();
    assert!(windows_input::is_game_path(&title));
    assert!(!windows_input::is_game_path(&manager));
    assert!(!windows_input::is_game_path(&browser));
}

#[test]
fn la_ventana_del_manager_alterna_una_vez_por_evento() {
    let mut run = Session::new(sample(false, false, Focus::Manager));
    run.toggle();
    run.tick(sample(false, true, Focus::Manager), 3, &STEPS);
    assert_eq!(run.phase(), Phase::Paused);
    run.tick(sample(false, false, Focus::Manager), 8, &STEPS);
    run.toggle();
    assert_eq!(run.phase(), Phase::Active);
}
