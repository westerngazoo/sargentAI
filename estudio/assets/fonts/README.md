# The Estudio's fonts (SPEC-0069 §2.10, 69-f1)

Embedded in the crate (`include_bytes!`), drawn as glyph outlines by `letras.rs`.
Each is SIL Open Font License 1.1; its licence text ships beside it and with the app.

| File | Family | From | Licence |
|---|---|---|---|
| `Saira-400.ttf` | Saira, Regular | rotorf-sico `brand/fonts/` (palette.toml `[fonts] body`) | `Saira-OFL.txt` (google/fonts `ofl/saira/OFL.txt`) |
| `SairaCondensed-800.ttf` | Saira Condensed, ExtraBold | rotorf-sico `brand/fonts/` (`display`) | `SairaCondensed-OFL.txt` (google/fonts `ofl/sairacondensed/OFL.txt`) |
| `JetBrainsMono-500.ttf` | JetBrains Mono, Medium | rotorf-sico `brand/fonts/` (`mono`) | `JetBrainsMono-OFL.txt` (JetBrains/JetBrainsMono `OFL.txt`) |

SHA-256 of the fonts as copied (2026-12-03):

```
933a6bcc6b58e4d9840f37216ab10fd6cb13e61e4db88fa88680b5e0158cd815  Saira-400.ttf
c2b8fafec1327b210c62f7b0b5c6dd7b8d204f7ff5ed2cbc342706606cbda02e  SairaCondensed-800.ttf
3386a05f6ece969e4537de6be894170d20558e82f7d56c8c5d332972ef172160  JetBrainsMono-500.ttf
```

The web preview serves copies of Saira 400 and Saira Condensed 800, with their licences, from
`estudio/web/vista-previa/fuentes/` (its served root cannot reach this folder; 69-p2).
`estudio/web/tests/pagina.rs` keeps them byte-identical to these: change both together.
