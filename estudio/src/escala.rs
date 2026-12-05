//! SPEC-0069 §2.8 — one fixed scale per exercise, N·m, and the five flat
//! colour steps a moment takes on it (R-0069 AC16). The scale test
//! (`tests/escala.rs`) fixes each number; a person writes it (S-OQ-4).

/// The colour steps, from `monito-musculo` to `monito-naranja`.
pub const PASOS: u8 = 5;

/// The exercise's fixed scale, N·m: the least multiple of 50 at least the
/// largest moment of the bodies the Estudio draws at the screen's largest
/// load (§2.8); `None` for an exercise the Estudio does not draw yet.
#[must_use]
pub fn escala(ejercicio: &str) -> Option<f64> {
    match ejercicio {
        "back_squat" => Some(850.0),
        _ => None,
    }
}

/// Step `paso`'s place between the first step and the top one, `0..=1`:
/// how far a lit group (and its bar's swatch) goes from its muscle colour
/// toward its load colour.
#[must_use]
pub fn fraccion(paso: u8) -> f64 {
    f64::from(paso.min(PASOS - 1)) / f64::from(PASOS - 1)
}

/// A moment's place on a scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nivel {
    /// The step, `0..PASOS`.
    pub paso: u8,
    /// Above the scale: the top step, the real number shown, the bar marked
    /// «fuera de escala».
    pub fuera_de_escala: bool,
}

/// Where `momento` (N·m, either sign) falls on `escala`: the step
/// `⌊|m| / escala · PASOS⌋`, at most the top one.
///
/// Precondition: `momento` finite (served JSON has no NaN) and `escala`
/// finite and positive (the constants of [`escala`]); otherwise the step is
/// meaningless.
#[must_use]
pub fn nivel(momento: f64, escala: f64) -> Nivel {
    let fraccion = momento.abs() / escala;
    let tope = PASOS - 1;
    let paso = (fraccion * f64::from(PASOS)).floor().min(f64::from(tope));
    Nivel {
        // `paso` is a whole number in [0, 4] (or NaN, which casts to 0).
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        paso: paso as u8,
        fuera_de_escala: fraccion > 1.0,
    }
}
