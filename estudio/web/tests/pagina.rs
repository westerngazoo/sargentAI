//! SPEC-0069 §2.13a, slice 69-p2 — the preview page carries its own fonts.
//!
//! SPEC-0069's decision row of 2026-12-09 (owner): «The preview's fonts are
//! bundled, with their licence, and Google Fonts is not requested». The page
//! dresses its panel in the brand's roles (rotorf-sico `palette.toml
//! [fonts]`) with the faces the crate already embeds (owner, 2026-12-10).
//!
//! - The page asks nothing of another origin: no absolute or
//!   protocol-relative URL in the page or its scripts.
//! - Every family a rule draws with has an `@font-face` at the weight the
//!   rule draws it, so the browser never substitutes nor fakes a bold.
//! - Each face is a file in `fuentes/`, byte-identical to the crate's copy in
//!   `estudio/assets/fonts/` (one source; the page's served root cannot
//!   reach `assets/`). `fuentes/` holds nothing else but their licences.
//! - Each face's SIL OFL 1.1 text lies beside it, identical to the crate's,
//!   and the page links it.
//! - The panel keeps its 260 px.
//!
//! The checker reads the page's one `<style>`: its rules and `@media`
//! blocks, no inline style, no `@supports`, and a rule's weight as set on it
//! (400 when unset), not as inherited. The page uses nothing else; the
//! browser check of the slice is the final word on what loads.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const PAGINA: &str = include_str!("../vista-previa/index.html");

/// Families the browser resolves itself; they name no file.
const GENERICAS: [&str; 6] = [
    "serif",
    "sans-serif",
    "monospace",
    "system-ui",
    "inherit",
    "initial",
];

// -------------------------------------------------------------- the CSS --

/// One CSS rule: its selector and its `property: value` declarations.
#[derive(Debug)]
struct Regla {
    selector: String,
    declaraciones: Vec<(String, String)>,
}

impl Regla {
    fn valor(&self, propiedad: &str) -> Option<&str> {
        self.declaraciones
            .iter()
            .find(|(p, _)| p == propiedad)
            .map(|(_, v)| v.as_str())
    }
}

/// An `@font-face`: its family, weight and `src` file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Cara {
    familia: String,
    peso: u16,
    archivo: String,
}

/// The page's one `<style>` block.
fn estilo(html: &str) -> &str {
    let a = html.find("<style>").expect("the page has a <style>") + "<style>".len();
    let b = html.find("</style>").expect("the <style> closes");
    &html[a..b]
}

/// `css` without its `/* … */` comments.
fn sin_comentarios(css: &str) -> String {
    let mut out = String::new();
    let mut resto = css;
    while let Some(a) = resto.find("/*") {
        out.push_str(&resto[..a]);
        let b = resto[a..].find("*/").expect("a comment closes");
        resto = &resto[a + b + 2..];
    }
    out.push_str(resto);
    out
}

/// The rules of `css`, those inside an `@media` block included.
fn reglas(css: &str) -> Vec<Regla> {
    let css = sin_comentarios(css);
    let mut out = Vec::new();
    let mut resto = css.as_str();
    while let Some(a) = resto.find('{') {
        let selector = resto[..a].trim().to_owned();
        let mut hondo = 0;
        let mut fin = None;
        for (i, c) in resto[a..].char_indices() {
            match c {
                '{' => hondo += 1,
                '}' => {
                    hondo -= 1;
                    if hondo == 0 {
                        fin = Some(a + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let fin = fin.expect("the braces balance");
        let cuerpo = &resto[a + 1..fin];
        if selector.starts_with("@media") {
            out.extend(reglas(cuerpo));
        } else {
            let declaraciones = cuerpo
                .split(';')
                .filter_map(|d| d.split_once(':'))
                .map(|(p, v)| (p.trim().to_lowercase(), v.trim().to_owned()))
                .collect();
            out.push(Regla {
                selector,
                declaraciones,
            });
        }
        resto = &resto[fin + 1..];
    }
    out
}

/// `"Saira Condensed"` → `Saira Condensed`.
fn sin_comillas(s: &str) -> &str {
    s.trim().trim_matches(|c| c == '"' || c == '\'')
}

/// The first family of a `font-family` value, unless it is generic.
fn primera_familia(valor: &str) -> Option<&str> {
    let f = sin_comillas(valor.split(',').next()?);
    (!GENERICAS.contains(&f.to_lowercase().as_str())).then_some(f)
}

/// A `font-weight` value as a number.
fn peso(valor: &str) -> u16 {
    match valor.trim() {
        "normal" => 400,
        "bold" => 700,
        n => n.parse().expect("a numeric weight"),
    }
}

/// The `@font-face` rules of `css`.
fn caras(css: &str) -> Vec<Cara> {
    reglas(css)
        .iter()
        .filter(|r| r.selector == "@font-face")
        .map(|r| {
            let src = r.valor("src").expect("a face has a src");
            let a = src.find("url(").expect("a face's src is a url()") + "url(".len();
            let b = src[a..].find(')').expect("the url() closes");
            Cara {
                familia: sin_comillas(r.valor("font-family").expect("a face names its family"))
                    .to_owned(),
                peso: peso(r.valor("font-weight").unwrap_or("400")),
                archivo: sin_comillas(&src[a..a + b]).to_owned(),
            }
        })
        .collect()
}

/// Every rule that draws with a family or weight it has no face for:
/// a weight set without its family, or a family whose face at the weight the
/// rule draws (400 when unset) is not declared.
fn sin_cara(css: &str) -> Vec<String> {
    let caras = caras(css);
    reglas(css)
        .iter()
        .filter(|r| r.selector != "@font-face")
        .filter_map(|r| {
            if r.valor("font").is_some_and(|v| v != "inherit") {
                return Some(format!(
                    "{}: the `font` shorthand hides its family and weight",
                    r.selector
                ));
            }
            let familia = r.valor("font-family").and_then(primera_familia);
            let peso_fijado = r.valor("font-weight").map(peso);
            match (familia, peso_fijado) {
                (None, None) => None,
                (None, Some(p)) => Some(format!("{}: weight {p} without its family", r.selector)),
                (Some(f), p) => {
                    let p = p.unwrap_or(400);
                    (!caras.iter().any(|c| c.familia == f && c.peso == p))
                        .then(|| format!("{}: no face for {f} {p}", r.selector))
                }
            }
        })
        .collect()
}

/// Every reference in `texto` to another origin: an absolute URL or a
/// protocol-relative one (`"//`, `'//`, `` `// ``, `(//`, `=//`).
fn otros_origenes(texto: &str) -> Vec<String> {
    let mut out = Vec::new();
    for linea in texto.lines() {
        let absoluta = linea.contains("://");
        let relativa = ["\"//", "'//", "`//", "(//", "=//"]
            .iter()
            .any(|p| linea.contains(p));
        if absoluta || relativa {
            out.push(linea.trim().to_owned());
        }
    }
    out
}

// -------------------------------------------------------------- the files --

fn vista_previa() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vista-previa")
}

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/fonts")
}

/// The page's scripts, `pkg/` aside (built, not committed): each
/// top-level `.js` file of the page, by name.
fn guiones() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = fs::read_dir(vista_previa())
        .expect("vista-previa/ exists")
        .map(|e| e.expect("a readable entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "js"))
        .map(|p| {
            let nombre = p
                .file_name()
                .expect("a file")
                .to_string_lossy()
                .into_owned();
            let texto = fs::read_to_string(&p).expect("a UTF-8 script");
            (nombre, texto)
        })
        .collect();
    out.sort();
    out
}

fn leer(ruta: &Path) -> Vec<u8> {
    fs::read(ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()))
}

/// `fuentes/Saira-400.ttf` → `Saira-OFL.txt`: the licence beside a face,
/// named as in `estudio/assets/fonts/`.
fn licencia_de(archivo: &str) -> String {
    let nombre = archivo.trim_start_matches("fuentes/");
    let familia = nombre
        .split('-')
        .next()
        .expect("a face file is Family-weight.ttf");
    format!("{familia}-OFL.txt")
}

// ------------------------------------------------------- the page itself --

#[test]
fn the_page_and_its_scripts_ask_nothing_of_another_origin() {
    let guiones = guiones();
    let nombres: Vec<&str> = guiones.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(nombres, ["estudio.js", "primlist.js"]);
    assert_eq!(otros_origenes(PAGINA), Vec::<String>::new(), "index.html");
    for (archivo, texto) in &guiones {
        assert_eq!(otros_origenes(texto), Vec::<String>::new(), "{archivo}");
    }
}

#[test]
fn every_family_drawn_has_its_face_at_the_weight_drawn() {
    assert_eq!(sin_cara(estilo(PAGINA)), Vec::<String>::new());
}

#[test]
fn the_panel_is_dressed_in_the_brand_s_roles() {
    let reglas = reglas(estilo(PAGINA));
    let regla = |s: &str| {
        reglas
            .iter()
            .find(|r| r.selector == s)
            .unwrap_or_else(|| panic!("a rule for {s}"))
    };
    // palette.toml [fonts]: body = Saira 400, display = Saira Condensed 800.
    let body = regla("body");
    assert_eq!(
        body.valor("font-family").and_then(primera_familia),
        Some("Saira")
    );
    let h1 = regla("h1");
    assert_eq!(
        h1.valor("font-family").and_then(primera_familia),
        Some("Saira Condensed")
    );
    assert_eq!(h1.valor("font-weight").map(peso), Some(800));
    assert_eq!(regla("aside").valor("width"), Some("260px"));
}

#[test]
fn the_faces_are_the_crate_s_own_files() {
    let caras = caras(estilo(PAGINA));
    let familias: BTreeSet<_> = caras.iter().map(|c| (c.familia.as_str(), c.peso)).collect();
    assert_eq!(
        familias,
        BTreeSet::from([("Saira", 400), ("Saira Condensed", 800)])
    );
    for c in &caras {
        let nombre = c
            .archivo
            .strip_prefix("fuentes/")
            .unwrap_or_else(|| panic!("{} lies in fuentes/", c.archivo));
        assert_eq!(
            leer(&vista_previa().join(&c.archivo)),
            leer(&assets().join(nombre)),
            "{} is byte-identical to the crate's",
            c.archivo
        );
    }
}

#[test]
fn each_face_has_its_licence_beside_it_and_linked() {
    for c in caras(estilo(PAGINA)) {
        let ofl = licencia_de(&c.archivo);
        assert_eq!(
            leer(&vista_previa().join("fuentes").join(&ofl)),
            leer(&assets().join(&ofl)),
            "{ofl} is the crate's"
        );
        assert!(
            PAGINA.contains(&format!("href=\"fuentes/{ofl}\"")),
            "the page links {ofl}"
        );
    }
}

#[test]
fn fuentes_holds_the_faces_and_their_licences_only() {
    let caras = caras(estilo(PAGINA));
    let esperados: BTreeSet<String> = caras
        .iter()
        .flat_map(|c| {
            [
                c.archivo.trim_start_matches("fuentes/").to_owned(),
                licencia_de(&c.archivo),
            ]
        })
        .collect();
    let hay: BTreeSet<String> = fs::read_dir(vista_previa().join("fuentes"))
        .expect("fuentes/ exists")
        .map(|e| {
            e.expect("a readable entry")
                .file_name()
                .into_string()
                .expect("a UTF-8 name")
        })
        // A dotfile (Finder's `.DS_Store`) is git-ignored: never committed,
        // never published.
        .filter(|n| !n.starts_with('.'))
        .collect();
    assert_eq!(hay, esperados);
}

// ------------------------------------------- the checks refuse, on samples --

#[test]
fn another_origin_is_refused_however_it_is_written() {
    let malas = [
        r#"<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Saira+Condensed:wght@500;600&display=swap">"#,
        r#"<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>"#,
        r#"@font-face { font-family: "Saira"; src: url(//fonts.gstatic.com/s/saira.woff2); }"#,
        r#"@import url("http://example.com/x.css");"#,
        "import x from 'https://cdn.example.com/x.js';",
        "const f = fetch('//example.com/datos.json');",
        "const g = fetch(`//example.com/${n}.json`);",
        "<img src=//example.com/x.png>",
    ];
    for m in malas {
        assert_eq!(otros_origenes(m).len(), 1, "{m}");
    }
    let buenas = [
        "import init, { Estudio } from './pkg/estudio_web.js';",
        r#"@font-face { font-family: "Saira"; src: url("fuentes/Saira-400.ttf"); }"#,
        "// One fetch, shared by every request.",
        r#"<a href="fuentes/Saira-OFL.txt">"#,
    ];
    for b in buenas {
        assert_eq!(otros_origenes(b), Vec::<String>::new(), "{b}");
    }
}

#[test]
fn a_family_or_weight_without_its_face_is_refused() {
    let cara = r#"@font-face { font-family: "Saira"; font-weight: 400; src: url("fuentes/Saira-400.ttf"); }"#;
    let casos = [
        // A family with no face at all.
        (r#"body { font-family: "Saira Condensed", sans-serif; }"#, 1),
        // A face, but not at the weight drawn: the browser would fake it.
        (r#"h1 { font-family: "Saira"; font-weight: 600; }"#, 1),
        // A weight with no family: whose face is meant cannot be told.
        ("h1 { font-weight: 800; }", 1),
        // The shorthand names a family and weight the checker cannot see.
        (r#"h2 { font: 700 20px "Arial"; }"#, 1),
        // Fine: the face, at 400 when no weight is set; a generic family.
        (
            r#"body { font-family: "Saira", system-ui, sans-serif; }"#,
            0,
        ),
        ("button { font: inherit; font-family: inherit; }", 0),
        // Inside @media too.
        (
            r#"@media (max-width: 640px) { p { font-family: "Arial"; } }"#,
            1,
        ),
    ];
    for (regla, fallas) in casos {
        let css = format!("{cara}\n{regla}");
        assert_eq!(
            sin_cara(&css).len(),
            fallas,
            "{regla}: {:?}",
            sin_cara(&css)
        );
    }
}
