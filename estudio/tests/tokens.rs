//! SPEC-0069 §2.10, R-0069 OQ-2, slice 69-f1 — `tokens::TODOS`: every brand
//! token the crate copies, by its `rotorf-sico/brand/palette.toml` name.
//! Only solid tokens (R-0069 AC21): `Rgb` carries no alpha, so the palette's
//! rgba tokens are not copied. The drift test against the palette itself is
//! rotorf-sico's (SPEC-0069 §6); this one checks the copy as it stands.

// Tests fail by panicking.
#![allow(clippy::panic)]

use std::collections::HashSet;

use estudio::tokens::TODOS;
use motoreel::Rgb;

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

/// The solid tokens of `brand/palette.toml`'s `[tokens]` table at
/// rotorf-sico `1f195e3` (unchanged at `7f946c4`), name and value.
const PALETA: [(&str, Rgb); 70] = [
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

/// The palette's rgba tokens: `[r, g, b, alpha]`, which `Rgb` cannot hold.
const RGBA: [&str; 4] = ["line", "line-soft", "red-dim", "gold-dim"];

/// The tokens the figure is drawn in (69-d, 69-e).
const FIGURA: [&str; 20] = [
    "monito-azul",
    "monito-azul-luz",
    "monito-azul-sombra",
    "monito-short",
    "monito-short-luz",
    "monito-short-sombra",
    "monito-blanco",
    "monito-tenis-luz",
    "monito-tenis-sombra",
    "monito-tinta",
    "monito-hielo",
    "monito-musculo",
    "monito-musculo-luz",
    "monito-musculo-sombra",
    "monito-naranja",
    "monito-calido",
    "monito-manga",
    "monito-manga-luz",
    "toy-naranja-2",
    "steel-dim",
];

/// The tokens the board, card and sheet's text is set in (69-f2).
const TEXTO: [&str; 8] = [
    "monito-blanco",
    "monito-gris",
    "monito-naranja",
    "monito-marino",
    "monito-cian",
    "toy-amarillo",
    "toy-verde",
    "toy-rojo",
];

/// `nombre`'s value in the copy, or a failure naming it.
fn valor(nombre: &str) -> Rgb {
    TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is not copied"), |(_, c)| *c)
}

#[test]
fn every_token_is_a_solid_palette_token_with_its_value() {
    assert_eq!(
        TODOS.len(),
        PALETA.len(),
        "every solid token of the palette, no fewer"
    );
    for (nombre, color) in TODOS {
        let Some((_, esperado)) = PALETA.iter().find(|(n, _)| n == nombre) else {
            panic!("«{nombre}» is not a solid token of palette.toml");
        };
        assert_eq!(color, esperado, "{nombre}");
    }
}

#[test]
fn no_rgba_token_is_copied() {
    for nombre in RGBA {
        assert!(
            TODOS.iter().all(|(n, _)| *n != nombre),
            "«{nombre}» has an alpha"
        );
    }
}

#[test]
fn no_token_name_repeats() {
    let mut vistos = HashSet::new();
    for (nombre, _) in TODOS {
        assert!(vistos.insert(nombre), "«{nombre}» twice");
    }
}

#[test]
fn the_figure_s_tokens_are_all_there() {
    for nombre in FIGURA {
        valor(nombre);
    }
}

#[test]
fn the_text_s_tokens_are_all_there() {
    for nombre in TEXTO {
        valor(nombre);
    }
}

#[test]
fn a_handful_have_the_palette_s_values() {
    assert_eq!(valor("monito-blanco"), rgb(246, 248, 255));
    assert_eq!(valor("monito-marino"), rgb(16, 22, 51));
    assert_eq!(valor("monito-gris"), rgb(170, 180, 215));
    assert_eq!(valor("monito-tinta"), rgb(10, 12, 30));
    assert_eq!(valor("toy-rojo"), rgb(255, 59, 59));
}
