//! SPEC-0069 §2.8 — the largest load the Estudio offers, per exercise. The
//! library accepts up to 1000 kg; the screen offers less, so the colour scale
//! (69-e) keeps its steps apart (S-OQ-4).

/// The largest load the screen offers for `ejercicio`, kg; `None` for an
/// exercise the Estudio does not draw yet.
#[must_use]
pub fn carga_maxima(ejercicio: &str) -> Option<f64> {
    match ejercicio {
        "back_squat" => Some(200.0),
        _ => None,
    }
}
