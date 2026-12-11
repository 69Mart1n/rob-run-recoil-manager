use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub type Outcome<T> = Result<T, String>;
pub type Point = [f64; 2];
pub const INITIAL_COUNTS: u16 = 2;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Weapon {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub category: String,
    pub image: String,
    pub source: String,
    pub variants: Vec<Variant>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub id: String,
    pub mark: u8,
    pub rpm: u16,
    pub magazine: usize,
    pub shot_ms: f64,
    pub accuracy: Option<Accuracy>,
    pub pattern: Option<Vec<Point>>,
    pub initial_counts: Option<u16>,
    pub automatic: bool,
    pub availability: Availability,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    ListedLive,
    Unconfirmed,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Accuracy {
    pub first_cm: f64,
    pub max_cm: f64,
}

pub static WEAPONS: LazyLock<Vec<Weapon>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/catalog.json"))
        .expect("El catálogo incluido debe tener un formato válido")
});

pub fn variant(id: &str) -> Outcome<&'static Variant> {
    WEAPONS
        .iter()
        .flat_map(|weapon| &weapon.variants)
        .find(|item| item.id == id)
        .ok_or_else(|| "La versión de arma no figura en el catálogo.".into())
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub mouse: String,
    pub dpi: u16,
    pub polling_hz: u16,
    pub sensitivity: f64,
    pub ads: f64,
    pub interval_ms: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mouse: "Logitech G403 HERO".into(),
            dpi: 800,
            polling_hz: 1000,
            sensitivity: 0.29,
            ads: 0.29,
            interval_ms: 10,
        }
    }
}

impl Settings {
    pub fn check(&self) -> Outcome<()> {
        if self.mouse.trim().is_empty()
            || self.mouse.chars().count() > 80
            || self.mouse.chars().any(char::is_control)
            || !(1..=50_000).contains(&self.dpi)
            || !(1..=8_000).contains(&self.polling_hz)
            || !(0.001..=100.0).contains(&self.sensitivity)
            || !(0.001..=100.0).contains(&self.ads)
        {
            return Err("Revisá el modelo, los DPI, la frecuencia y las sensibilidades.".into());
        }
        check_interval(self.interval_ms)
    }

    pub fn same_device(&self, other: &Self) -> bool {
        self.mouse == other.mouse
            && self.dpi == other.dpi
            && self.polling_hz == other.polling_hz
            && self.sensitivity == other.sensitivity
            && self.ads == other.ads
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Calibration {
    Scaled { x: f64, y: f64 },
    Manual { deltas: Vec<Point> },
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub variant: String,
    pub intensity: u16,
    pub interval_ms: u16,
    #[serde(default = "legacy_initial_counts")]
    pub initial_counts: Option<u16>,
    #[serde(default)]
    pub continuous: bool,
    pub calibration: Option<Calibration>,
    pub calibrated_with: Option<Settings>,
}

impl Profile {
    pub fn base(variant_id: &str, settings: &Settings) -> Self {
        Self {
            id: 0,
            name: "Perfil base".into(),
            variant: variant_id.into(),
            intensity: 100,
            interval_ms: settings.interval_ms,
            initial_counts: variant(variant_id)
                .ok()
                .and_then(|item| item.initial_counts),
            continuous: true,
            calibration: None,
            calibrated_with: None,
        }
    }

    pub fn check(&self) -> Outcome<()> {
        let item = variant(&self.variant)?;
        if self.name.trim().is_empty()
            || self.name.chars().count() > 80
            || self.name.chars().any(char::is_control)
        {
            return Err("Ingresá un nombre de 1 a 80 caracteres.".into());
        }
        if self.intensity > 200 {
            return Err("La intensidad debe estar entre 0 y 200 %.".into());
        }
        let max_counts = if self.continuous { 50 } else { 32 };
        if self
            .initial_counts
            .is_some_and(|counts| !(1..=max_counts).contains(&counts))
        {
            return Err(format!(
                "El movimiento inicial debe estar entre 1 y {max_counts} cuentas."
            ));
        }
        check_interval(self.interval_ms)?;
        match (&self.calibration, &self.calibrated_with) {
            (None, None) => Ok(()),
            (Some(calibration), Some(settings)) => {
                settings.check()?;
                let points = calibration.deltas(item)?;
                if points.is_empty()
                    || points.len() >= item.magazine
                    || points
                        .iter()
                        .flatten()
                        .any(|v| !(-10_000.0..=10_000.0).contains(v))
                {
                    return Err(format!(
                        "Usá entre 1 y {} movimientos válidos por muestra.",
                        item.magazine - 1
                    ));
                }
                Ok(())
            }
            _ => Err(
                "La calibración debe incluir los ajustes del dispositivo con que se midió.".into(),
            ),
        }
    }
}

fn legacy_initial_counts() -> Option<u16> {
    Some(1)
}

impl Calibration {
    pub fn deltas(&self, item: &Variant) -> Outcome<Vec<Point>> {
        match self {
            Self::Scaled { x, y } => {
                if !(-100.0..=100.0).contains(x)
                    || !(-100.0..=100.0).contains(y)
                    || (*x == 0.0 && *y == 0.0)
                {
                    return Err(
                        "Los factores deben estar entre −100 y 100, con al menos un eje activo."
                            .into(),
                    );
                }
                let pattern = item
                    .pattern
                    .as_ref()
                    .ok_or("Esta versión requiere una medición manual.")?;
                Ok(pattern.iter().map(|[dx, dy]| [dx * x, dy * y]).collect())
            }
            Self::Manual { deltas } => Ok(deltas.clone()),
        }
    }
}

fn check_interval(interval: u16) -> Outcome<()> {
    if !(1..=250).contains(&interval) {
        return Err("El intervalo debe estar entre 1 y 250 ms.".into());
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transfer {
    pub version: u8,
    pub profile: Profile,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_cubre_todas_las_versiones() {
        assert_eq!(WEAPONS.len(), 17);
        let mut ids = std::collections::HashSet::new();
        let mut unconfirmed = 0;
        for weapon in WEAPONS.iter() {
            assert!(!weapon.variants.is_empty());
            for item in &weapon.variants {
                assert!((1..=3).contains(&item.mark));
                assert_eq!(item.id, format!("{}:{}", weapon.id, item.mark));
                assert!(ids.insert(&item.id));
                assert!(item.rpm > 0 && item.shot_ms > 0.0);
                assert!(item
                    .initial_counts
                    .is_none_or(|counts| (1..=50).contains(&counts)));
                unconfirmed += usize::from(item.availability == Availability::Unconfirmed);
                if let Some(pattern) = &item.pattern {
                    assert_eq!(pattern.len(), item.magazine - 1);
                    assert!(pattern.iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        assert_eq!(ids.len(), 46);
        assert_eq!(unconfirmed, 4);
    }
}
