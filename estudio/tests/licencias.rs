//! SPEC-0069 §2.10, slice 69-f1 — the embedded fonts' licences ship with the
//! app: `letras::LICENCIAS` holds, for each of the three families drawn,
//! its SIL Open Font License 1.1 text as copied from upstream into
//! `estudio/assets/fonts/` (its README). Read through the API: the app
//! carries the text, not a path to it.

// Tests fail by panicking.
#![allow(clippy::panic)]

use estudio::letras::LICENCIAS;

/// Each family, its copyright line, and its licence as shipped (compiled in
/// here too, so the API's copy is checked against the asset, not the disk).
const ESPERADAS: [(&str, &str, &str); 3] = [
    (
        "Saira",
        "Copyright 2020 The Saira Project Authors (https://github.com/Omnibus-Type/Saira)",
        include_str!("../assets/fonts/Saira-OFL.txt"),
    ),
    (
        "Saira Condensed",
        "Copyright 2016 The Saira Project Authors (omnibus.type@gmail.com), with reserved font name \"Saira\".",
        include_str!("../assets/fonts/SairaCondensed-OFL.txt"),
    ),
    (
        "JetBrains Mono",
        "Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)",
        include_str!("../assets/fonts/JetBrainsMono-OFL.txt"),
    ),
];

/// The licence `familia` ships with, or a failure naming it.
fn licencia(familia: &str) -> &'static str {
    LICENCIAS
        .iter()
        .find(|(f, _)| *f == familia)
        .map_or_else(|| panic!("no licence for «{familia}»"), |(_, t)| *t)
}

#[test]
fn there_is_one_licence_per_embedded_family() {
    let mut familias: Vec<&str> = LICENCIAS.iter().map(|(f, _)| *f).collect();
    familias.sort_unstable();
    assert_eq!(familias, ["JetBrains Mono", "Saira", "Saira Condensed"]);
}

#[test]
fn each_licence_is_the_sil_open_font_license_1_1() {
    for (familia, texto) in LICENCIAS {
        assert!(
            texto.contains("SIL OPEN FONT LICENSE Version 1.1"),
            "{familia}"
        );
        assert!(
            texto.contains("PERMISSION & CONDITIONS"),
            "{familia}: whole"
        );
        assert!(texto.contains("DISCLAIMER"), "{familia}: whole");
    }
}

#[test]
fn each_licence_carries_its_family_s_copyright() {
    for (familia, copyright, _) in ESPERADAS {
        let texto = licencia(familia);
        assert!(
            texto.lines().any(|l| l == copyright),
            "{familia}: «{copyright}»"
        );
    }
}

#[test]
fn each_licence_is_the_text_shipped_beside_its_font() {
    for (familia, _, asset) in ESPERADAS {
        assert_eq!(licencia(familia), asset, "{familia}");
    }
}

#[test]
fn no_family_carries_another_s_licence() {
    // Saira and Saira Condensed differ in their copyright line only.
    assert_ne!(licencia("Saira"), licencia("Saira Condensed"));
    assert_ne!(licencia("Saira"), licencia("JetBrains Mono"));
}
