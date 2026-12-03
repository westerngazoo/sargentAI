//! SPEC-0069 §2.10, R-0069 OQ-2 — the brand colours the figure is drawn in:
//! a copy of `rotorf-sico/brand/palette.toml` at commit `1f195e3`, the
//! `monito-*` and `toy-*` tokens fbf's 3D toy uses. The rest of the tokens
//! join in 69-f1; a drift test in rotorf-sico will keep the copy honest
//! (SPEC-0069 §6, the rotorf-sico item).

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
