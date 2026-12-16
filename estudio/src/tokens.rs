//! SPEC-0069 §2.10, R-0069 OQ-2 — the brand colours the figure is drawn in:
//! a copy of `rotorf-sico/brand/palette.toml` at commit `1f195e3`, the
//! `monito-*` and `toy-*` tokens fbf's 3D toy uses. The rest of the tokens
//! are `TODOS`, every solid token of its `[tokens]` table (69-f1); a drift
//! test in rotorf-sico will keep the copy honest (SPEC-0069 §6, the
//! rotorf-sico item).

use motoreel::Rgb;

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

/// The blue toy's skin: shadow, base, lit.
pub(crate) const PIEL: [Rgb; 3] = [rgb(18, 110, 168), rgb(38, 190, 230), rgb(160, 240, 255)];
/// The shorts.
pub(crate) const SHORT: [Rgb; 3] = [rgb(16, 24, 64), rgb(30, 46, 110), rgb(70, 90, 170)];
/// The shoes.
pub(crate) const TENIS: [Rgb; 3] = [rgb(170, 178, 205), rgb(246, 248, 255), rgb(255, 255, 255)];
/// The ink outline (`monito-tinta`).
pub(crate) const TINTA: Rgb = rgb(10, 12, 30);
/// Bone in the x-ray: `monito-azul-luz`, `monito-hielo`, `monito-blanco`.
pub(crate) const HUESO_RAYOS: [Rgb; 3] =
    [rgb(160, 240, 255), rgb(222, 246, 255), rgb(246, 248, 255)];
/// The muscle at rest (`monito-musculo-*`).
pub(crate) const MUSCULO: [Rgb; 3] = [rgb(130, 44, 52), rgb(196, 84, 86), rgb(236, 140, 132)];
/// The muscle's shadow (`monito-musculo-sombra`).
pub(crate) const SOMBRA: Rgb = rgb(130, 44, 52);
/// What a lit group goes toward: `toy-naranja-2`, `monito-naranja`, `monito-calido`.
pub(crate) const CARGA: [Rgb; 3] = [rgb(214, 88, 10), rgb(255, 138, 31), rgb(255, 207, 138)];
/// The landmarks' bone with the muscles on: `monito-manga`, `monito-tenis-sombra`,
/// `monito-manga-luz` (fbf borrows them for this role).
pub(crate) const HUESO: [Rgb; 3] = [rgb(120, 128, 150), rgb(170, 178, 205), rgb(205, 212, 228)];
/// The sleeve's cool grey the groups without data go toward: `monito-manga`,
/// `monito-manga`, `monito-manga-luz` (fbf's `humano_capas::carne`).
pub(crate) const MANGA: [Rgb; 3] = [rgb(120, 128, 150), rgb(120, 128, 150), rgb(205, 212, 228)];
/// The bar: `monito-manga`, `steel-dim`, `monito-manga-luz` (fbf's steel).
pub(crate) const ACERO: [Rgb; 3] = [rgb(120, 128, 150), rgb(168, 171, 179), rgb(205, 212, 228)];
/// The x-ray's glass tint (`monito-azul-sombra`).
pub(crate) const VIDRIO: Rgb = rgb(18, 110, 168);
/// The board's text, a meter's uncoloured fill and its marker (`bone`, the
/// mockup's `--hueso`).
pub(crate) const HUESO_TEXTO: Rgb = rgb(244, 242, 236);
/// The board's secondary text: labels, legend, the pill, the uncoloured
/// moments (`monito-gris`).
pub(crate) const GRIS: Rgb = rgb(170, 180, 215);
/// «fuera de escala» (`monito-naranja`).
pub(crate) const AVISO: Rgb = rgb(255, 138, 31);
/// Borders: the pill's, the work card's (`monito-dial-apagado`).
pub(crate) const DIAL: Rgb = rgb(37, 44, 79);
/// The pill's background (`monito-marino`).
pub(crate) const MARINO: Rgb = rgb(16, 22, 51);
/// The x-ray sweep's line (`monito-cian`).
pub(crate) const CIAN: Rgb = rgb(34, 211, 238);
/// The sweep line's core (`monito-blanco`).
pub(crate) const BLANCO: Rgb = rgb(246, 248, 255);
/// A meter's track (`ash-dim`).
pub(crate) const VIA: Rgb = rgb(74, 75, 81);

/// `a` carried `k` ∈ [0, 1] of the way toward `b`, channel by channel,
/// rounded: what a flat `b` at opacity `k` over `a` shows. The scale's
/// middle steps and the card's handle are such mixes, not palette tokens.
pub(crate) fn mezcla(a: Rgb, b: Rgb, k: f64) -> Rgb {
    // Each channel lies between two `u8`s, so the rounded mix fits one.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let canal = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * k).round() as u8;
    Rgb {
        r: canal(a.r, b.r),
        g: canal(a.g, b.g),
        b: canal(a.b, b.b),
    }
}

/// Every solid token of `palette.toml`'s `[tokens]` table, by name (its rgba
/// ones, `line`, `line-soft`, `red-dim`, `gold-dim`, are not copied: R-0069
/// OQ-2, only solid tokens).
pub const TODOS: &[(&str, Rgb)] = &[
    ("background", rgb(10, 10, 11)),
    ("ink-2", rgb(14, 14, 17)),
    ("panel", rgb(20, 20, 23)),
    ("steel", rgb(206, 209, 217)),
    ("steel-dim", rgb(168, 171, 179)),
    ("white", rgb(236, 238, 242)),
    ("bone", rgb(244, 242, 236)),
    ("ash", rgb(116, 117, 125)),
    ("ash-dim", rgb(74, 75, 81)),
    ("red", rgb(224, 50, 42)),
    ("red-hot", rgb(255, 74, 64)),
    ("gold", rgb(233, 178, 63)),
    ("toy-noche", rgb(14, 22, 44)),
    ("toy-luz", rgb(255, 196, 108)),
    ("toy-piso", rgb(70, 50, 78)),
    ("toy-raya", rgb(120, 96, 128)),
    ("toy-naranja", rgb(255, 122, 26)),
    ("toy-naranja-2", rgb(214, 88, 10)),
    ("toy-llanta", rgb(34, 30, 44)),
    ("toy-amarillo", rgb(255, 210, 63)),
    ("toy-azul", rgb(47, 128, 255)),
    ("toy-azul-2", rgb(28, 88, 196)),
    ("toy-cian", rgb(63, 224, 255)),
    ("toy-rayos", rgb(14, 36, 58)),
    ("toy-verde", rgb(61, 220, 132)),
    ("toy-rojo", rgb(255, 59, 59)),
    ("monito-marino", rgb(16, 22, 51)),
    ("monito-marino-oscuro", rgb(7, 10, 26)),
    ("monito-tinta", rgb(10, 12, 30)),
    ("monito-dial-apagado", rgb(37, 44, 79)),
    ("monito-blanco", rgb(246, 248, 255)),
    ("monito-hielo", rgb(222, 246, 255)),
    ("monito-cian", rgb(34, 211, 238)),
    ("monito-naranja", rgb(255, 138, 31)),
    ("monito-calido", rgb(255, 207, 138)),
    ("monito-gris", rgb(170, 180, 215)),
    ("monito-azul", rgb(38, 190, 230)),
    ("monito-azul-luz", rgb(160, 240, 255)),
    ("monito-azul-sombra", rgb(18, 110, 168)),
    ("monito-rosa", rgb(232, 69, 155)),
    ("monito-rosa-luz", rgb(255, 160, 212)),
    ("monito-rosa-sombra", rgb(150, 30, 98)),
    ("monito-short", rgb(30, 46, 110)),
    ("monito-short-luz", rgb(70, 90, 170)),
    ("monito-short-sombra", rgb(16, 24, 64)),
    ("monito-tenis-luz", rgb(255, 255, 255)),
    ("monito-tenis-sombra", rgb(170, 178, 205)),
    ("monito-rubor", rgb(255, 120, 150)),
    ("monito-disco-25", rgb(226, 42, 42)),
    ("monito-disco-25-luz", rgb(255, 104, 96)),
    ("monito-disco-25-sombra", rgb(150, 20, 28)),
    ("monito-disco-15", rgb(250, 196, 30)),
    ("monito-disco-15-luz", rgb(255, 232, 120)),
    ("monito-disco-15-sombra", rgb(186, 132, 10)),
    ("monito-disco-15-limon", rgb(252, 206, 20)),
    ("monito-disco-15-limon-luz", rgb(255, 236, 120)),
    ("monito-disco-10", rgb(40, 168, 84)),
    ("monito-disco-10-luz", rgb(120, 222, 150)),
    ("monito-disco-10-sombra", rgb(18, 104, 50)),
    ("monito-manga", rgb(120, 128, 150)),
    ("monito-manga-luz", rgb(205, 212, 228)),
    ("monito-madera", rgb(222, 158, 88)),
    ("monito-madera-luz", rgb(240, 184, 116)),
    ("monito-madera-veta", rgb(166, 102, 47)),
    ("monito-madera-frente", rgb(122, 70, 32)),
    ("monito-hule", rgb(42, 47, 69)),
    ("monito-hule-frente", rgb(28, 31, 48)),
    ("monito-musculo", rgb(196, 84, 86)),
    ("monito-musculo-luz", rgb(236, 140, 132)),
    ("monito-musculo-sombra", rgb(130, 44, 52)),
];

#[cfg(test)]
mod tests {
    // Tests fail by panicking.
    #![allow(clippy::panic)]

    use super::*;

    /// The token `nombre` in [`TODOS`].
    fn token(nombre: &str) -> Rgb {
        TODOS
            .iter()
            .find(|(n, _)| *n == nombre)
            .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
    }

    fn rampa(nombres: [&str; 3]) -> [Rgb; 3] {
        nombres.map(token)
    }

    /// The figure's and the board's colours are the palette's tokens they name, so the drift
    /// test on `TODOS` covers them too.
    #[test]
    fn the_figure_s_colours_are_the_tokens_they_name() {
        assert_eq!(
            PIEL,
            rampa(["monito-azul-sombra", "monito-azul", "monito-azul-luz"])
        );
        assert_eq!(
            SHORT,
            rampa(["monito-short-sombra", "monito-short", "monito-short-luz"])
        );
        assert_eq!(
            TENIS,
            rampa(["monito-tenis-sombra", "monito-blanco", "monito-tenis-luz"])
        );
        assert_eq!(TINTA, token("monito-tinta"));
        assert_eq!(
            HUESO_RAYOS,
            rampa(["monito-azul-luz", "monito-hielo", "monito-blanco"])
        );
        assert_eq!(
            MUSCULO,
            rampa([
                "monito-musculo-sombra",
                "monito-musculo",
                "monito-musculo-luz"
            ])
        );
        assert_eq!(SOMBRA, token("monito-musculo-sombra"));
        assert_eq!(
            CARGA,
            rampa(["toy-naranja-2", "monito-naranja", "monito-calido"])
        );
        assert_eq!(
            HUESO,
            rampa(["monito-manga", "monito-tenis-sombra", "monito-manga-luz"])
        );
        assert_eq!(
            MANGA,
            rampa(["monito-manga", "monito-manga", "monito-manga-luz"])
        );
        assert_eq!(
            ACERO,
            rampa(["monito-manga", "steel-dim", "monito-manga-luz"])
        );
        assert_eq!(VIDRIO, token("monito-azul-sombra"));
        assert_eq!(HUESO_TEXTO, token("bone"));
        assert_eq!(GRIS, token("monito-gris"));
        assert_eq!(AVISO, token("monito-naranja"));
        assert_eq!(DIAL, token("monito-dial-apagado"));
        assert_eq!(MARINO, token("monito-marino"));
        assert_eq!(VIA, token("ash-dim"));
    }
}
