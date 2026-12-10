use crate::domain::{variant, Outcome, Profile, Settings};

#[derive(Clone, Copy)]
pub struct Step {
    pub ms: u32,
    pub dx: i32,
    pub dy: i32,
}

pub fn compile(profile: &Profile, settings: &Settings) -> Outcome<Vec<Step>> {
    profile.check()?;
    let calibration = profile
        .calibration
        .as_ref()
        .ok_or("Guardá una calibración para usar este perfil.")?;
    if !profile
        .calibrated_with
        .as_ref()
        .is_some_and(|saved| saved.same_device(settings))
    {
        return Err(
            "Los ajustes del mouse cambiaron. Revisá y volvé a guardar la calibración.".into(),
        );
    }
    let item = variant(&profile.variant)?;
    let deltas = calibration.deltas(item)?;
    let strength = f64::from(profile.intensity) / 100.0;
    let mut target = [0.0, 0.0];
    let mut rounded = [0_i32, 0_i32];
    let mut time = 0;
    let interval = u32::from(profile.interval_ms);
    let mut steps = Vec::new();
    for (i, delta) in deltas.iter().enumerate() {
        let start = time;
        let end = ((i + 1) as f64 * item.shot_ms).round() as u32;
        let adjustment = [-delta[0] * strength, -delta[1] * strength];
        while time < end {
            time = (time + interval).min(end);
            let fraction = f64::from(time - start) / f64::from(end - start);
            let next = [
                (target[0] + adjustment[0] * fraction).round() as i32,
                (target[1] + adjustment[1] * fraction).round() as i32,
            ];
            let dx = next[0] - rounded[0];
            let dy = next[1] - rounded[1];
            if dx.abs() > 127 || dy.abs() > 127 {
                return Err("Un movimiento supera 127 cuentas por eje. Reducí el intervalo, la intensidad o la escala.".into());
            }
            steps.push(Step { ms: time, dx, dy });
            rounded = next;
        }
        target[0] += adjustment[0];
        target[1] += adjustment[1];
    }
    Ok(steps)
}
