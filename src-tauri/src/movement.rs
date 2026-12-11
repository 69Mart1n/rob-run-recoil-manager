use crate::domain::{variant, Availability, Outcome, Point, Profile, Settings, Variant};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
pub struct Step {
    pub ms: u32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Continuous {
    pub interval_ms: u16,
    pub dy_hundredths: u16,
}

#[derive(Serialize)]
pub struct ActivationPlan {
    pub steps: Vec<Step>,
    pub continuous: Option<Continuous>,
    pub initial: bool,
}

pub fn for_activation(profile: &Profile, settings: &Settings) -> Outcome<ActivationPlan> {
    profile.check()?;
    let item = variant(&profile.variant)?;
    if !item.automatic {
        return Err("El control continuo está disponible para armas automáticas.".into());
    }
    let calibration = profile
        .calibration
        .as_ref()
        .filter(|_| matches_settings(profile, settings));
    if let Some(calibration) = calibration {
        let vertical: Vec<Point> = calibration
            .deltas(item)?
            .into_iter()
            .map(|[_, y]| [0.0, y.min(0.0)])
            .collect();
        let steps = compile_deltas(profile, item, &vertical)?;
        if steps.iter().any(|step| step.dy > 0) {
            return Ok(ActivationPlan {
                steps,
                continuous: None,
                initial: false,
            });
        }
    }
    let initial_counts = profile.initial_counts.ok_or(
        if item.availability == Availability::Unconfirmed {
            "Disponibilidad sin confirmar. El perfil necesita un ajuste manual o una calibración."
        } else {
            "Perfil pendiente. Ingresá un movimiento vertical inicial o guardá una calibración."
        },
    )?;
    if profile.continuous {
        let dy_hundredths = initial_counts * profile.intensity;
        if dy_hundredths > 0 {
            return Ok(ActivationPlan {
                steps: Vec::new(),
                continuous: Some(Continuous {
                    dy_hundredths,
                    interval_ms: profile.interval_ms,
                }),
                initial: true,
            });
        }
        return Err(
            "El perfil no genera movimiento. Subí la intensidad o el movimiento inicial.".into(),
        );
    }
    let deltas = initial_deltas(item, f64::from(initial_counts));
    let steps = compile_deltas(profile, item, &deltas)?;
    if !steps.iter().any(|step| step.dy > 0) {
        return Err(
            "El perfil no genera movimiento. Subí la intensidad o el movimiento inicial.".into(),
        );
    }
    Ok(ActivationPlan {
        steps,
        continuous: None,
        initial: true,
    })
}

fn initial_deltas(item: &Variant, amount: f64) -> Vec<Point> {
    if let Some(pattern) = &item.pattern {
        let peak = pattern
            .iter()
            .map(|[_, y]| (-y).max(0.0))
            .fold(0.0, f64::max);
        if peak > 0.0 {
            let scale = amount / peak;
            return pattern
                .iter()
                .map(|[_, y]| [0.0, y.min(0.0) * scale])
                .collect();
        }
    }
    // El ajuste manual es un movimiento vertical elegido, sin datos de retroceso.
    vec![[0.0, -amount]; item.magazine - 1]
}

fn matches_settings(profile: &Profile, settings: &Settings) -> bool {
    profile
        .calibrated_with
        .as_ref()
        .is_some_and(|saved| saved.same_device(settings))
}

pub fn compile(profile: &Profile, settings: &Settings) -> Outcome<Vec<Step>> {
    profile.check()?;
    let item = variant(&profile.variant)?;
    if !item.automatic {
        return Err(
            "La exportación de compensación está disponible para armas automáticas.".into(),
        );
    }
    let calibration = profile
        .calibration
        .as_ref()
        .ok_or("Guardá una calibración para usar este perfil.")?;
    if !matches_settings(profile, settings) {
        return Err(
            "Los ajustes del mouse cambiaron. Revisá y volvé a guardar la calibración.".into(),
        );
    }
    let deltas = calibration.deltas(item)?;
    compile_deltas(profile, item, &deltas)
}

fn compile_deltas(profile: &Profile, item: &Variant, deltas: &[Point]) -> Outcome<Vec<Step>> {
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

#[cfg(test)]
mod tests;
