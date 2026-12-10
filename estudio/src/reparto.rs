//! SPEC-0069 §2.11 — the layout of `fbf/docs/estudio/README.md` in canvas px
//! (1 pt = 2.769 px), and the canvas's image units. The reel draws on
//! 1080 × 1920 px, the app on 1080 × 2215 px, in one coordinate system: the
//! app's extra height lies below the reel's canvas (S-OQ-6).

use motoreel::Pt2;

use crate::estado::Modo;

/// The reel's canvas, px; also the frame `px` and `VISTA` measure from.
pub const LIENZO: (f64, f64) = (1080.0, 1920.0);
/// The app's canvas, px: as wide as the reel's, taller by its app-only band
/// (S-OQ-6, owner, 2026-12-04).
pub const LIENZO_APP: (f64, f64) = (1080.0, 2215.0);

/// The canvas `modo` draws on.
#[must_use]
pub fn lienzo(modo: Modo) -> (f64, f64) {
    match modo {
        Modo::App => LIENZO_APP,
        Modo::Reel => LIENZO,
    }
}
/// The scene's and the sinks' view window, image units (1080/600 × 1920/600).
pub const VISTA: (f64, f64) = (1.8, 3.2);
/// Px per image unit.
pub const ESCALA: f64 = 600.0;
/// The figure's region, px: x.
pub const FIGURA_X: (f64, f64) = (92.0, 988.0);
/// The figure's region, px: y (down), the whole scene band (69-f3).
pub const FIGURA_Y: (f64, f64) = (250.0, 960.0);

/// `p` (image units, centred, y up) in canvas px (y down).
#[must_use]
pub fn px(p: Pt2) -> (f64, f64) {
    (p.x * ESCALA + LIENZO.0 / 2.0, LIENZO.1 / 2.0 - p.y * ESCALA)
}

/// Canvas px `(x, y)` in image units: the inverse of [`px`].
pub(crate) fn unidades(x: f64, y: f64) -> Pt2 {
    Pt2 {
        x: (x - LIENZO.0 / 2.0) / ESCALA,
        y: (LIENZO.1 / 2.0 - y) / ESCALA,
    }
}

/// Px per phone point (the README: 1 pt = 2.769 px).
pub const PX_POR_PT: f64 = 2.769;
/// The phone's status bar, pt: the README's positions count from its top.
pub const BARRA_ESTADO_PT: f64 = 44.0;

/// A vertical position of the README's table, pt, in canvas px:
/// `(pt − 44) · 2.769`.
#[must_use]
pub fn y_px(pt: f64) -> f64 {
    (pt - BARRA_ESTADO_PT) * PX_POR_PT
}

/// A size, pt, in canvas px.
#[must_use]
pub fn tam_px(pt: f64) -> f64 {
    pt * PX_POR_PT
}

/// Text that is read, pt (at least).
pub const LECTURA_PT: f64 = 16.0;
/// Labels, pt (at least).
pub const ETIQUETA_PT: f64 = 14.5;
/// The board's header, mono, pt (a label).
pub const TABLERO_PT: f64 = 15.2;
/// A button's side, pt.
pub const BOTON_PT: f64 = 44.0;

/// A horizontal band of the layout, pt from the top of the phone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Franja {
    /// Its top, pt.
    pub desde_pt: f64,
    /// Its bottom, pt.
    pub hasta_pt: f64,
}

/// The app bar.
pub const BARRA: Franja = Franja {
    desde_pt: 44.0,
    hasta_pt: 131.0,
};
/// The scene: the figure and its platform.
pub const ESCENA: Franja = Franja {
    desde_pt: 134.0,
    hasta_pt: 392.0,
};
/// The help pill, in the app bar under its title, off the figure (69-f3).
pub const PASTILLA: Franja = Franja {
    desde_pt: 96.0,
    hasta_pt: 126.0,
};
/// The layer control.
pub const CAPAS: Franja = Franja {
    desde_pt: 392.0,
    hasta_pt: 436.0,
};
/// The board's header line, pt.
pub const ENCABEZADO_PT: f64 = 444.0;
/// The hip's row.
pub const FILA_CADERA: Franja = Franja {
    desde_pt: 466.0,
    hasta_pt: 504.0,
};
/// The knee's row.
pub const FILA_RODILLA: Franja = Franja {
    desde_pt: 510.0,
    hasta_pt: 548.0,
};
/// The scale and the provenance line.
pub const ESCALA_Y_PROCEDENCIA: Franja = Franja {
    desde_pt: 554.0,
    hasta_pt: 569.0,
};
/// App only: play, work, power and the muscle's sheet.
pub const SOLO_APP: Franja = Franja {
    desde_pt: 600.0,
    hasta_pt: 810.0,
};
/// App only: the compact line of the uncoloured moments, in `SOLO_APP`
/// under the work card (§2.7, §2.11a; owner, 2026-12-04 and 2026-12-05: it
/// does not fit above 1460 px).
pub const SIN_COLOR: Franja = Franja {
    desde_pt: 722.0,
    hasta_pt: 738.0,
};
/// From this canvas height down nothing of the app is drawn: the reel's
/// subtitle and caption.
pub const LIMITE_REEL_PX: f64 = 1460.0;
