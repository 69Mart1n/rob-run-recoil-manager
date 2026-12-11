use super::*;

#[test]
fn mantiene_dos_cuentas_cada_diez_ms_mientras_duran_los_dos_clics() {
    let released = buttons(false, false, false, GAME);
    let held = buttons(true, true, false, GAME);
    let mut run = Session::new(
        released,
        Some(Continuous {
            interval_ms: 10,
            dy_hundredths: 200,
        }),
    );
    let mut total = 0;
    for ms in 0..5000 {
        let motion = run.tick(held, ms, &[]);
        assert_eq!(motion.is_some(), ms % 10 == 0);
        total += motion.map_or(0, |motion| motion.dy);
    }
    assert_eq!(total, 1000);
    assert!(run
        .tick(buttons(true, false, false, GAME), 5000, &[])
        .is_none());
    assert_eq!(run.tick(held, 5001, &[]).unwrap().dy, 2);
    assert!(run.tick(held, 5002, &[]).is_none());
    assert_eq!(run.tick(held, 5062, &[]).unwrap().dy, 2);
    assert!(run.tick(held, 5063, &[]).is_none());
    assert!(run
        .tick(buttons(true, true, false, Focus::Other), 5071, &[])
        .is_none());
    assert!(run.tick(held, 5100, &[]).is_none());
    assert!(run.tick(released, 5110, &[]).is_none());
    assert_eq!(run.tick(held, 5111, &[]).unwrap().dy, 2);
}

#[test]
fn distribuye_el_ajuste_fraccional_sin_perder_cuentas_por_redondeo() {
    let mut run = Session::new(
        buttons(false, false, false, GAME),
        Some(Continuous {
            interval_ms: 10,
            dy_hundredths: 330,
        }),
    );
    let held = buttons(true, true, false, GAME);
    let motion: Vec<_> = (0..100)
        .filter_map(|ms| run.tick(held, ms, &[]).map(|step| step.dy))
        .collect();
    assert_eq!(motion.len(), 10);
    assert!(motion.iter().all(|dy| (3..=4).contains(dy)));
    assert_eq!(motion.iter().sum::<i32>(), 33);
}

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

fn sample(left: bool, scroll_lock: bool, focus: Focus) -> Sample {
    buttons(left, true, scroll_lock, focus)
}

fn buttons(left: bool, right: bool, scroll_lock: bool, focus: Focus) -> Sample {
    Sample {
        left,
        right,
        scroll_lock,
        focus,
    }
}

#[test]
fn inicia_con_ambos_clics_y_detiene_al_soltar_el_izquierdo() {
    let mut run = Session::new(sample(true, false, Focus::Manager), None);
    assert_eq!(run.phase(), Phase::Active);
    assert!(run.tick(sample(true, false, GAME), 100, &STEPS).is_none());
    run.tick(sample(false, false, GAME), 110, &STEPS);
    run.tick(sample(true, false, GAME), 120, &STEPS);
    assert_eq!(
        run.tick(sample(true, false, GAME), 130, &STEPS),
        Some(Motion { window: 123, dy: 3 })
    );
    assert!(run.tick(sample(false, false, GAME), 140, &STEPS).is_none());
}

#[test]
fn pulsar_un_solo_boton_no_mueve_y_soltar_el_derecho_cancela() {
    let mut run = Session::new(buttons(false, false, false, GAME), None);
    assert!(run
        .tick(buttons(true, false, false, GAME), 10, &STEPS)
        .is_none());
    assert!(run
        .tick(buttons(true, false, false, GAME), 40, &STEPS)
        .is_none());
    assert!(run
        .tick(buttons(true, true, false, GAME), 50, &STEPS)
        .is_none());
    assert_eq!(
        run.tick(buttons(true, true, false, GAME), 60, &STEPS),
        Some(Motion { window: 123, dy: 3 })
    );
    assert!(run
        .tick(buttons(true, false, false, GAME), 70, &STEPS)
        .is_none());
    assert!(run
        .tick(buttons(false, true, false, GAME), 80, &STEPS)
        .is_none());
    assert!(run
        .tick(buttons(false, true, false, GAME), 100, &STEPS)
        .is_none());
    assert!(run
        .tick(buttons(true, true, false, GAME), 110, &STEPS)
        .is_none());
    assert_eq!(
        run.tick(buttons(true, true, false, GAME), 120, &STEPS),
        Some(Motion { window: 123, dy: 3 })
    );
}

#[test]
fn descarta_los_pasos_laterales_y_hacia_arriba() {
    let steps = [
        Step {
            ms: 10,
            dx: 5,
            dy: 0,
        },
        Step {
            ms: 20,
            dx: 0,
            dy: -3,
        },
        Step {
            ms: 30,
            dx: -7,
            dy: 3,
        },
    ];
    let mut run = Session::new(buttons(false, false, false, GAME), None);
    run.tick(buttons(true, true, false, GAME), 0, &steps);
    assert!(run
        .tick(buttons(true, true, false, GAME), 10, &steps)
        .is_none());
    assert!(run
        .tick(buttons(true, true, false, GAME), 20, &steps)
        .is_none());
    assert_eq!(
        run.tick(buttons(true, true, false, GAME), 30, &steps),
        Some(Motion { window: 123, dy: 3 })
    );
}

#[test]
fn bloq_despl_alterna_por_pulsacion_y_requiere_un_clic_nuevo() {
    let mut run = Session::new(sample(false, false, Focus::Manager), None);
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
    let mut run = Session::new(sample(false, false, Focus::Other), None);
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
fn la_ventana_del_manager_alterna_una_vez_al_presionar_bloq_despl() {
    let mut run = Session::new(sample(false, false, Focus::Manager), None);
    run.tick(sample(false, true, Focus::Manager), 3, &STEPS);
    assert_eq!(run.phase(), Phase::Paused);
    run.tick(sample(false, true, Focus::Manager), 5, &STEPS);
    assert_eq!(run.phase(), Phase::Paused);
    run.tick(sample(false, false, Focus::Manager), 8, &STEPS);
    run.tick(sample(false, true, Focus::Manager), 10, &STEPS);
    assert_eq!(run.phase(), Phase::Active);
}
