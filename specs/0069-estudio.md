# SPEC-0069 — The Estudio crate: state, drawing, reel and the Flutter host

- **Status:** Accepted (owner, 2026-12-02; revision 3, after two architect rounds)
- **Realizes:** R-0069
- **Author:** Claude, with the owner
- **Created:** 2026-12-02
- **Depends on:** SPEC-0066 (the served range and description; this spec
  adds two fields to the range, §2.12), ADR 0001 (garust), ADR 0003 (drawing
  on the device). Outside: motoreel's `motoreel` and `motoreel-humano`
  (R-0023, contract in motoreel's `docs/human-figure.md`).
- **Module(s):** `estudio/` (a new Rust workspace: `estudio`, later
  `estudio-web`); `backend/crates/core/src/exercise/` and the
  `/exercise-models/:id/range` response (slice 69-a);
  `mobile/lib/features/estudio/` (the Flutter host, slice 69-j).

## 1. Motivation

R-0069 asks for one Rust crate that draws the whole Estudio screen (the
fitted 3D figure, its layers, the board, the cards, the controls) in two
modes, app and reel, with a VS mode, from the numbers the server's library
serves. This spec fixes where the crate lives, what the server must serve
for it, the crate's types, how a served range becomes a fitted, posed,
coloured figure, how a touch becomes an action and a request for data, how a
reel is recorded, and how Flutter hosts it. Slices and their tests are in
§6.

## 2. Design

### 2.1 Where it lives and what it depends on

A new Cargo workspace at the repository root, `estudio/`, beside `backend/`
and `mobile/`, with its own `Cargo.lock` and a copy of the backend's
`rust-toolchain.toml` (S-OQ-1).

- **Why not a member of `backend/`:** the API's Docker build resolves the
  whole workspace, so motoreel would enter every API image build. The
  Estudio never runs on the server (ADR 0003).
- **Dependencies of `estudio`:** `motoreel` (default features off),
  `motoreel-humano`, `garust` at the rev fitAI and motoreel pin (the camera's
  pose is a garust motor, which motoreel does not re-export; 69-d), `ab_glyph` (glyph outlines, §2.10), `serde` +
  `serde_json` (parsing the served range, §2.3), `thiserror`. motoreel and
  motoreel-humano by git rev, which needs motoreel to depend on garust by
  git rev first (R-0069 OQ-4; slice 69-0, in motoreel's repository).
  `ab_glyph` is already in motoreel-typeset's tree; rotorf-sico's `rf-marca`
  uses it the same way (letters as outlines). The rejected alternative,
  motoreel-typeset, only rasterizes, which Flutter cannot repaint.
- **Dev-dependency:** `fitai-core` by path (`../backend/crates/core`), for the
  contract test (§2.3) and the scale test (§2.8). Never a normal dependency:
  the crate computes no physics (R-0069 AC26).
- **rotorf-sico** depends on `estudio` and on `fitai-core` by path, to record
  reels without a server (§2.11).

### 2.2 Modules (one concern per file)

| File | Purpose |
|---|---|
| `respuesta.rs` | `Respuesta`: a served description and range, parsed from the library's JSON. |
| `estado.rs` | `Estado` and its parts: the whole state of R-0069 AC1. |
| `accion.rs` | `Accion`, `Efecto` and `aplicar`: the pure transition (AC2). |
| `tempo.rs` | Playback timing: the rep's duration, the animation windows. |
| `ajuste.rs` | The served figure body to `motoreel-humano`'s `Ajuste` (AC10, AC12). |
| `pose.rs` | A served frame to a `PoseSagital` (AC11). |
| `grupos.rs` | Which muscle group takes which joint's moment, and why the others have none (AC13–AC15). |
| `escala.rs` | The fixed scales and the five colour steps (AC16). |
| `limites.rs` | The largest load the screen allows, per exercise (AC16). |
| `vs.rs` | The VS muscle groups and their exercises (AC24, AC25). |
| `camara.rs` | The orbit camera and the pelvis order (AC8, AC9). |
| `colocacion.rs` | Where the figure goes and how big: its scale fitted to the served body (69-f3). |
| `escena.rs` | One figure's motoreel scene for a state and an instant. |
| `montaje.rs` | The figure's motoreel objects in motoreel-humano's contract order, in the toy's materials (69-f3: shared by `escena` and `colocacion`). |
| `tablero.rs`, `tarjeta.rs`, `controles.rs`, `hoja.rs` | The 2D pieces: board, card, controls, «Cómo se calcula». |
| `letras.rs` | Text as glyph outlines from the embedded fonts. |
| `reparto.rs` | The layout of `fbf/docs/estudio/README.md`, in canvas px (AC21). |
| `cuadro.rs` | `cuadro`: composes a frame (AC3, AC22). |
| `toque.rs` | Hit-testing (AC4): what a tap hits, the figure picked by colour (69-g2a). |
| `tokens.rs` | The copied brand tokens and their origin commit (R-0069 OQ-2). |
| `textos.rs` | Every Spanish string on screen. |
| `guion.rs` | The reel script, `grabar` and `eventos.json` (AC23). |
| `primlist.rs` | The binary frame format Flutter paints (§2.13). |

Pure logic throughout; the only I/O is `guion.rs`'s writer, which takes a
`Write`.

### 2.3 The served range: `Respuesta`

The crate's input besides the state. It mirrors the JSON of
`GET /exercise-models/:id` (`Description`) and
`POST /exercise-models/:id/range` (`ExerciseRange`, SPEC-0066 §2.4, with
§2.12's two fields), and keeps only what the Estudio uses: frames (progress,
named points, moments with joint, resisting group, N·m and uncertainty, and
the frame's assumptions, so none passes unchecked),
`end`, `settings`, `body`, `body_lengths`, `work_j` and `assumptions`.

There is **one constructor**, `Respuesta::de_json(descripcion, rango)`. The
app passes the endpoints' bodies. rotorf-sico calls `fitai-core`'s
`ExerciseModel::describe` and `range` and serializes both with `serde_json`,
the same `Serialize` the API uses, then calls the same constructor. R-0069
AC26's "both constructors give equal values" then holds by construction
(this changes AC26's wording, not its intent: owner's OK pending, §5). The
contract test (69-b) serializes every library entry's description and range
for the standard body and parses them, so a change in the library's JSON that
the Estudio cannot read fails in this repository.

An unknown joint, resisting group, assumption or end reason is a typed
`ErrorRespuesta` naming it, never skipped: a new variant in the library
must be given its text and colour rule here before it is shown.

### 2.4 State, actions and effects

```rust
pub struct Estado {
    pub lugar: Lugar,                  // 69-i: `figuras: Figuras` = Una(Lugar) | Vs { grupo, a, b }
    pub cuerpo: Cuerpo,                // Estandar | Mio
    pub profundidad: f64,              // k ∈ [0, 1] (AC1); the frame index is derived (§2.5)
    pub reproduciendo: Option<f64>,    // the instant playback started
    pub capa: Capa,                    // Piel | Musculo | RayosX
    pub cambio: Option<Cambio>,        // the last layer change: { desde: Capa, en: f64 } (AC7)
    pub azimut: f64,                   // radians, wrapped to [0, 2π)
    pub giro_pendiente: f64,           // turns held while the skin starts to open (AC7)
    pub modo: Modo,                    // App | Reel
    pub tiempo_subida: Option<f64>,    // seconds, measured (R-0069 OQ-7)
    pub tarjeta: Option<motoreel_humano::Grupo>, // the open card's group (69-f2b1; 69-g2's `tocado`)
    pub hoja: bool,                    // «Cómo se calcula» is open (69-f2b2)
    pub tocado: bool,                  // a card has opened once: the pill's second text (69-g2a)
    // 69-h: `aros`, the reel's touch rings, pruned after 0.15 s.
}
pub struct Lugar {
    pub ejercicio: String,
    pub carga_kg: f64,                   // this place's load, within limites.rs
    pub vigente: Option<Arc<Respuesta>>, // the last answer drawn
    pub colocada: Option<Result<Colocacion, ErrorFigura>>, // vigente's place, once (69-f3, §2.10)
    pub pedido: Option<Ficha>,           // the request in flight, if any
    pub fallo: Option<Motivo>,           // the last request's failure, shown as AC12 shows a refusal
}
// Motivo { SinConexion, Campo(String), Ilegible }: the crate's own type, Clone
// and PartialEq, never `ErrorRespuesta` (which holds a serde_json::Error).
```

`aplicar(&Estado, Accion, ahora: f64) -> Result<(Estado, Vec<Efecto>),
ErrorAccion>`. The instant comes in with the action, so the state stays pure
and a reel script replays exactly. Elevation is fixed at 1° (R-0069 OQ-9)
and is not state.

**Effects** are how the crate asks for data without doing I/O. Changing the
body (`Accion::Cuerpo`), the load (`Accion::Carga { lugar, kg }`, within
`limites.rs`) or placing an exercise in VS (`Accion::Poner`) returns the new
state and an `Efecto::PedirRango { lugar, ficha, ejercicio, cuerpo,
carga_kg, cuadros: 61 }`. The `ficha` is a counter the crate increments and
stores in `Lugar::pedido`. The host resolves the effect: the app calls the
endpoints (filling `Cuerpo::Mio` with the profile's measurements),
rotorf-sico calls `fitai-core`. It answers with `Accion::Datos { lugar,
ficha, respuesta }` or `Accion::DatosFallidos { lugar, ficha, motivo }` (no
network, or the server's `400` naming a field).

- An answer whose `ficha` is not the place's `pedido` is stale and is
  dropped, so a slow answer for 120 kg never replaces the one for 140 kg.
- While a request is in flight the place keeps drawing `vigente`, marked
  pending; its numbers are read from that answer's own `settings`, so what
  is shown always matches the answer it came from (AC18).
- A failure clears `pedido`, keeps `vigente`, and shows the reason as AC12
  shows a refused length.

In VS each place has its own load, because two exercises may load
differently (a bar, a sled); the body is shared. Dart holds no Estudio
logic: it only carries effects to the API client and answers back (R-0069
AC27).

In 69-c there is one figure: the actions and effects above carry no
`lugar`, which joins with VS in 69-i (the one ficha counter already serves
both places).

**The card (69-f2b1).** `Accion::Elegir(Option<Grupo>)` opens a group's
card or, with `None`, closes it. The card exists only in `Musculo` and only
in the app: elsewhere `Elegir(Some(_))` changes nothing (a touch on the skin
or in a reel has no card; the reel's compact card is 69-h's), and changing
the layer closes it. 69-g2 only translates a touch (a muscle, a board row,
the legend) into this action. *Owner, 2026-12-16 (Q1 a).*

**The sheet (69-f2b2).** `Accion::Hoja(bool)` opens or closes «Cómo se
calcula». It opens in any layer, in the app only (a reel carries the same
text as its caption instead). One sheet at a time: opening the sheet closes
the card, opening a card closes the sheet. A layer change leaves the sheet
as it is.

**The touch (69-g2a).** `Accion::Tocar { x_px, y_px }` is a tap on the
app's canvas (1080 × 2215 px); the host tells a tap from a drag, which
stays `Girar`. `toque::blanco(&Estado, t, x_px, y_px)` names what the tap
hits, top down, and `aplicar` turns it into the action that thing has:

1. the open sheet: its close button → `Hoja(false)`; anywhere else on it,
   nothing (the sheet takes the tap);
2. the open card: its close button → `Elegir(None)`; anywhere else on it,
   nothing;
3. a served board row → `Elegir(Some(g))`, `g` the group its joint's
   moment colours (§2.7: the hip's row, the glúteo; the knee's, the
   cuádriceps);
4. the scale and provenance line → `Hoja(true)`;
5. a muscle group of the figure → `Elegir(Some(g))`;
6. nothing → `Elegir(None)`.

So a muscle or a row opens a card only in the app's `Musculo` (`Elegir`'s
rule); on `Piel` and `RayosX`, and in a reel, a tap on the figure does
nothing (owner, 2026-12-17). Opening a card sets `tocado`, and the pill
says «el color no es activación» from then on (§2.11a). A tap during a
layer's sweep, or before an answer, hits no figure. While the skin opens
(`Piel` to `Musculo`) the pick passes draw the frame's skin too, so a tap
on the figure lands on the skin and picks no group until it has opened.

**Picking the figure.** motoreel's primitives carry no part ids, and
`motoreel-humano` colours groups only through `Capas::enciende`'s three
slots, so the figure is picked by colour (the colour-ID picking of
off-screen selection buffers): the same scene, camera, placement and
finish as the frame at `t`, drawn with a `Carne` of flat one-tone codes —
an unlit muscle black, the three lit groups red at 1/3, 2/3 and 1 (their
`enciende` levels), the bone and the skin each their own, and the bar left
in its steel (its colour is no code, because green and blue are not zero) —
and
`Fondo::Sombra(0)`. Four passes cover the twelve groups
(`Grupo::TODOS.chunks(3)`). The geometry is the same in every pass, so the
topmost filled path under the tap (nonzero winding, the rule motoreel fills
with) is the same surface in each; its colour in pass *i* says whether it
is one of that pass's groups, and which. A surface black in every pass, or
bone, skin or bar, is no group. Four scene evaluations per tap, none per
frame. *Owner, 2026-12-17 («1 color»).*

`girar` while the skin starts to open accumulates into `giro_pendiente`
(wrapped, so it stays finite), and so does `vista_inicial`'s jump; the drawn
azimuth (`tempo::azimut_en`) applies it once `t` passes that window, and
each `aplicar` folds it into `azimut` once the window has passed, so the
camera holds (AC7).

### 2.5 Frames: only served postures

The figure is always at a served frame. The state holds the depth `k`; the
frame is `round(k · (61 − 1))`, held at the last served frame when fewer
were served (a stopped range) and none when none were (a rejected one); playback steps through the frames over a fixed rep
duration (2.4 s down and up, in `tempo.rs`). There is no interpolation, so
every drawn posture carries its own numbers and none is invented (R-0069
AC18). The host asks for 61 frames.

In VS both ranges are requested with the same frame count and share the
index. A range that stopped part-way (`End::Stopped`) holds its last frame
and its card says why; a rejected one shows the reason in place of a figure.

### 2.6 The fit and the pose

**Lengths come from the server** (§2.12's `body_lengths`), never from a table in
the crate:

| `motoreel-humano` field | From `body_lengths` |
|---|---|
| `Medidas::muslo` | `thigh` |
| `Medidas::espinilla` | `shank` |
| `Medidas::tobillo` | `ankle_height` |
| `TramosBrazo::brazo` | `upper_arm` |
| `TramosBrazo::antebrazo` | `forearm + wrist_to_grip` |
| `Base::alto_hombro` | `ankle_height + shank + thigh + trunk` |
| `Base::hombro_agarre` | `brazo + antebrazo` |
| `Medidas::tronco` | `sqrt(trunk² − dz²)`, `dz` the shoulder's rest offset ahead of the hip at the scale `Base` gives |

The order breaks the cycle: `Base` first (with `trunk`), then `dz` at that
scale, then `tronco`, so the drawn hip-to-shoulder distance is `trunk`
(`human-figure.md` §4: `L = hypot(tronco, dz)`). `PoseSagital` places the
hip, knee and ankle itself, so the floor condition of `Angulos` does not
apply. An `ErrorMedidas` becomes a refusal on screen naming the field
(AC12).

**Pose.** Served points are sagittal `(forward, up)` in metres with y = 0 on
the floor. The crate maps them to motoreel's world (forward → +z, up → +y,
the plane x = 0) with a **horizontal** translation only, the same for every
frame (the squat's x = 0 is the mid-foot). Then `PoseSagital`:

- hip, knee and ankle: the served points;
- trunk angle: from the served hip to the served shoulder;
- head: aligned with the trunk; foot: flat;
- arms (the squat): `Agarre` at the served `bar`; with no bar served (a
  bodyweight squat: the library serves no `bar` point without a load), the
  arms straight forward (`Rectos`). *Accepted by the owner, 2026-12-03.*

**Arm exercises** (the curl, the pushdown) need one working arm at the
served elbow and wrist and the other hanging, and `enciende` must light only
the working side. `Brazos::Agarre` and `Rectos` apply to both arms and
`Sagital::lado()` is `None` (motoreel-humano `sagital.rs`), so this cannot
be drawn today without rig code in this crate. They join in slice 69-k,
after a motoreel requirement for a one-arm sagittal pose with its side
(slice 69-0b; S-OQ-2). Until then the Estudio offers the squat, and the leg
exercises as they enter the library.

AC11's test compares the drawn joints with the translated served points:
hip, knee, ankle and shoulder to 1e-9 m, the grip within 0.02 m; in 69-k,
the elbow and the wrist within 1e-6 m.

**"The ends of R-0067's ranges" (AC11), as tested in 69-d:** the library
accepts lengths of 0.1–1.5 m, mostly outside the figure's 0.5×–2×, so those
literal ends are AC12's typed refusals. AC11 is tested on the standard body,
thigh, shank and trunk each ±20 %, and heights 1.40 m and 2.10 m. *Accepted by the owner, 2026-12-03.*

### 2.7 Colour and the two-joint rule

Each served `JointMoment` has a resisting group, from its sign. `grupos.rs`
maps a resisting group to at most one `motoreel-humano` `Grupo`, and lists
the groups that stay uncoloured with why; the card's text is
`textos::tarjeta`'s (§2.11b). v1's table:

| Served resisting group | Coloured group | Uncoloured, with the card's reason |
|---|---|---|
| `HipExtensors` | `Gluteo` | `Isquiotibiales` (cross the hip and the knee) |
| `KneeExtensors` | `Cuadriceps` | — |
| `PlantarFlexors` | none in v1 (S-OQ-3: the gastrocnemius crosses the knee) | `Pantorrilla` (pending `fisico`, S-OQ-3) |
| `SpinalErectors` | none (no such group in the figure) | — |
| elbow and shoulder groups | none in v1 (S-OQ-3) | `Biceps`, `Triceps`, `Deltoides`, `Dorsal` |
| the others | none | — |

The cuádriceps card omits the rectus femoris line until `fisico` confirms it
against its source (R-0069 AC14, rotorf-sico brief §7). OpenStax 11.6, read
on 2026-12-16 at the owner's request, gives the rectus femoris's origin on
the pelvis (the anterior inferior iliac spine and the acetabulum's margin)
and the quadriceps' shared insertion on the patella, but never says in so
many words that it crosses or flexes the hip: the call is `fisico`'s.

A colour goes by joint, not by the moment's sign (`grupos::capas` keys on
the joint through its extensors; the table above is the cards'): when the opposite group
holds a joint whose extensor is coloured (the knee's flexors at the top of
the squat), that extensor is lit at step 0, not drawn without data: the
joint is computed, and its extensors are asked nothing (owner, 2026-12-03).

Every served moment has a board row with its number, coloured or not. The
level is `|moment| / escala`, quantized to five flat steps from
`monito-musculo` to `monito-naranja`; a moment above the scale takes the top
step, shows its real number, and its bar is marked «fuera de escala»
(AC16). The touched group keeps its colour, gets the 3 px outline, and the
others dim 25 % toward the shadow (AC5), through `Capas::enciende`.

### 2.8 Scales and the screen's load limit

`limites.rs` holds the largest load the Estudio offers per exercise (the
squat: 200 kg; the library itself accepts up to 1000 kg, which would flatten
every colour into the first step). `escala.rs` holds one scale per exercise
and one per VS group, in N·m. The scale test (dev-dependency on
`fitai-core`) computes, for each exercise, the largest `|moment|` over every
frame and joint for the bodies the Estudio draws (AC11's: the standard body,
thigh, shank and trunk ±20 %, heights 1.40 m and 2.10 m, and the
dorsiflexion ±20 %), at the screen's largest load, and asserts the scale is
the least multiple of 50 N·m at least that: the squat's is 850 N·m (owner,
2026-12-03). The library's literal length ends (0.1 m, 1.5 m) are bodies the
figure refuses (AC12) and would flatten the colour; a moment above the scale
takes the top step and says «fuera de escala» (AC16).
So the squat's scale cannot stay at the reels' 500 N·m if the screen offers
200 kg: the test fixes the number, and a person writes it (S-OQ-4).

### 2.9 Provenance and work

- Every number is drawn with «calculado con un modelo de cuerpos rígidos»
  (R-0069 AC17; a short «calculado» on a tight line) or what was measured. The
  «Cómo se calcula» sheet is assembled from the `Respuesta`: one sentence per
  served `Assumption` (an exhaustive `match`, so a new variant does not
  compile without its text), each body length with its source (medido,
  tabla, estándar), the load, «las dos piernas juntas» for the leg joints
  (the library's `segments` are both legs), and the drawing's own caveats
  (2D model, both sides drawn alike, widths not fitted). The same text is
  the reel's caption (`guion.rs` writes it beside `eventos.json`).
- Work is the served `work_j` (§2.12), shown only when present:
  «TRABAJO EN LA SUBIDA · solo la barra · calculado». Power is
  `work_j / tiempo_subida`, a division of a served number by a measured one,
  shown only when a time exists (none in the app in v1, R-0069 OQ-7).

### 2.10 Camera, pelvis order, layers, letters

- The orbit camera is motoreel's `Camera` around the figure's hip, at a
  fixed distance (4.3 m) and 1° of elevation, its focal set by the scale
  `colocacion` fits. The squat's initial azimuth is 125°
  (`reparto.rs`); each exercise added later states its own. `vista_inicial`
  restores it.
- **Placement and scale (69-f3, `colocacion.rs`).** The figure's region is
  `FIGURA_X` × `FIGURA_Y` = 92–988 × 250–960 px: the whole scene band
  (134–392 pt is 249–964 px), since the pill no longer sits in it (§2.11a).
  `colocacion(&Rango) -> Result<Colocacion, ErrorFigura>` gives
  `Colocacion { px_por_m, piso_px }`: the scale at the orbit's centre and the
  floor's height on the canvas. The orbit's centre (the first served hip)
  goes to `(540, piso_px − hip height · px_por_m)`.
  - The scale is the largest at which the body standing upright (ankle at the
    first frame's, legs straight, trunk and head vertical, arms forward) and
    a 2.2 m bar within 0.3 of the leg (`thigh` + `shank`) of its hip's
    vertical fit the region from every
    azimuth, with the lowest point on the region's bottom. Each point of that
    figure (the vertices of its skin's ink hulls, its outermost surface) is
    bounded over the whole orbit by its radius `r` about the vertical through
    the upright hip and its height `h` over that hip: with `D` = 4.3 m and
    `e` = 1°, `A = D − |h| sin e`, `B = r cos e`, its half-width is at most
    `D · r / √(A² − B²)` (the exact maximum over the azimuth for `h ≥ 0`, an
    upper bound below the hip) and its rise and drop at most
    `D · (±h cos e + r sin e) / (A − B)`. `A > B` always: motoreel-humano
    takes lengths within 0.5–2 times its own, so no point is near the orbit's
    4.3 m.
  - It is computed from the served body only (its lengths and its ankle),
    with the bar assumed whether served or not. So it is one scale per body:
    equal for every load, depth and turn, and the figure never breathes.
    `aplicar` computes it once, when it accepts an answer (`Accion::Datos`),
    into `Lugar::colocada` beside `vigente`; every frame reads it (one
    placement costs about 4 ms, a frame 15–30 ms, natively in release).
  - The bounds are about the upright hip's vertical, not the orbit's centre
    (the first served hip): that hip moves with the load, so a place
    measured about it would move too.
  - **The squat's premise:** no served frame rises above the upright body,
    and none reaches farther from the hip's vertical than the bar's end; the
    served bar stays within 0.3 of the leg of the first frame's ankle (a
    near-empty bar reaches farthest, 0.257 of it at every height measured,
    1.40–2.20 m). The tests check
    it on the squat; each exercise added checks it again, as it states its
    `vista_inicial`.
  - The served frames lean a few degrees and their hip sits a few cm in front
    of the ankle, where the upright body stands over it: every point's radius
    gets 0.05 m of room for that.
  - Measured on the squat (0, 100 and 250 kg; every 15°, three depths, every
    layer) it fills the region: a short body to its width (the bar's), a tall
    one to its height, 3–4 px under the top and 10–13 px over the bottom. In
    px per m, 1.55 m is 379 (+26 %), 1.75 m 374 (+25 %), and 1.95 m 334
    (+11 %); the fixed scale was 300.
  - **VS (69-i)** draws two figures, each in its half of the region. They
    must share one scale and one floor: the smaller of their two scales (the
    larger body's), so that equal lengths look equal (owner, 2026-12-10).
    With one body for both (AC24) the two are equal already; the region
    becomes `colocacion`'s parameter then.
- `pelvis_encima` is true when the camera is behind the figure's frontal
  plane (azimuth in (90°, 270°), 0° the front), false otherwise. Tested at
  35° (three-quarter front: the shorts must not cover the hands), 55° and
  125°, and by the blink strip. In the squat the hands hold the bar at the
  shoulders, far from the shorts, so the hands check cannot tell the two
  orders apart there; it binds once an exercise with the hands near the
  hip is drawn (a deadlift, a curl).
- Layers: `Piel` (skin whole), `Musculo` (skin peeled by `Peel` over 0.5 s,
  muscles lit by moment), `RayosX` (motoreel's `Sweep` in `monito-cian` over
  0.6 s, `Huesos::Rayos`). The touch ring lasts 0.15 s (69-g2).
- **Layer changes (69-g1, `transicion.rs`).** `transicion::dibujo(&Estado, t)
  -> Option<Dibujo>` says what the figure draws at `t`; `None` where
  `grupos::capas_de` draws nothing. A `Dibujo` is either `Uno { capa, capas }`
  (one look: `capa` picks the finish and whether the ink hulls are drawn) or
  `Barrido { x_px, izquierda: (Capa, Capas), derecha: (Capa, Capas) }`.
  From the last `Cambio { desde, en }`, with `s` the window's progress:
  - `Piel → Musculo`: the skin opens over `APERTURA_PIEL_S` = 0.5 s,
    `Uno { Musculo, capas with piel = Some(s) }`.
  - `Musculo → Piel`: the skin closes over the same 0.5 s,
    `Uno { Piel, Musculo's capas with piel = Some(1 − s) }`.
  - To or from `RayosX`: the sweep over `BARRIDO_S` = 0.6 s, a vertical
    line from the figure region's left edge to its right (`FIGURA_X`),
    eased in and out, the new layer on its left and the old one on its
    right; the skin is never peeled first. Each side is evaluated with its
    own finish and its own objects (the x-ray side without ink hulls), the
    x-ray side first, as fbf's `barrer_escenas` (rotorf-sico
    `fbf/motor/src/tres_d/camara.rs`). The line is drawn over the figure as
    fbf's `linea_barrido`: three `monito-cian` veils (90, 40, 16 px at 0.06,
    0.12, 0.35) and a 5 px `monito-blanco` core, the figure region's height.
  - At and past the window's end, or with no change, the layer's end
    state, byte for byte as before 69-g1. Window bounds compare `t` with
    `en + window`, the instant a caller names (`t − en` can round below
    the window there). A change while another's window runs starts from
    the layer it left, drawn whole (only the last change is kept); a turn
    the replaced change was holding shows at once unless the new change
    holds too, so the camera never turns back.
  - A muscle layer without a scale draws nothing, so a change through it
    leaves the figure blank for its window. No exercise served today lacks
    a scale; the first that does needs this revisited.
- **The held camera.** The camera holds only while a part's paint order can
  change: until every part's facets are lifting (motoreel-humano §7). The
  skin's facets start over the first 0.4 of their opening (its `pelado()`
  stagger, private there and copied here with that citation), after the
  ink's first 0.14, so all have started at `u = 0.14 + 0.4 · 0.86 = 0.484`;
  the hold is `tempo::RETENCION_S` = 0.25 s (`u = 0.5`), checked against
  that schedule when the crate builds. The hold lives in `tempo`, beside
  `azimut_en`; `transicion` depends on `tempo`, never back. Opening, it is the
  window's first 0.25 s; closing, its last 0.25 s, where the facets land. A
  sweep does not hold the camera.
- **Blink strip:** for each exercise, each layer, and the top, middle and
  deepest served frames, frames every 5° over a full turn. Between
  neighbours no part may jump in paint order without a camera reason. Prim2
  carries no part ids, so the check is on the painted image (owner,
  2026-12-09): each frame rasterized at 270 × 480, each pixel classed as
  background, grey or one of twelve 30° hue sectors. A frame blinks when
  the share of the figure's pixels whose class differs from the same class
  in both neighbours (a change that changes back) is over four times the
  strip's median. A continuous 5° turn changes back only at edges; a part
  that jumps for one frame does over its area. (A raw colour diff changes
  80–98 % of the pixels every 5° and can never fail; a class diff between
  neighbours misses a jump under ~60 % of the figure.) Measured on the
  squat's nine clean strips the median is 0.007–0.009 (skin) and
  0.022–0.026 (muscle, x-ray), the largest frame 2.6–3.4 times it.
  Self-tests show the check fails on a frame painted in another layer's
  materials and, on the skin, on a tenth of the primitives painted last.
  **Limit:** on the muscle and x-ray layers that partial jump stays under
  the clean strip's own peaks (translucent and glowing paint), so there
  the check catches only a whole-figure blink; a part-level check needs
  part ids in motoreel's output. The touched group's outline
  centroid and label anchor move continuously (AC6, 69-g2). A failing
  sector is reported to the owner (R-0069 AC8).
- **Letters (no kerning):** the three faces keep their kerning in GPOS,
  which `ab_glyph` does not read (it reads `kern` only), so text is set
  without kerning and its widths depart slightly from the HTML mock-up; a
  future kerning would read GPOS pair adjustments (69-f1 review).
- **Letters:** `letras.rs` turns text into glyph outlines with `ab_glyph`
  from fonts embedded in the crate: the families the design uses, Saira,
  Saira Condensed and JetBrains Mono, all SIL Open Font License 1.1 (the
  licence text ships with the app; checked against each family's OFL file in
  slice 69-f). Flutter therefore paints paths only. App and reel share the
  **same geometry**; pixels may differ by antialiasing (Skia or Impeller
  against motoreel's `PpmSink`), so AC22's byte equality is tested on the
  primitives, not on rasterized pixels.

### 2.11 Modes and the reel

- `reparto.rs` holds the README's table converted to px on the 1080 × 1920
  canvas (1 pt = 2.769 px). App and reel share it above 1460 px.
- Reel mode differs in `cuadro` only: no status bar, no back button, the
  rings from `aros`, the compact card in place of the bars, nothing at or
  below 1460 px.
- `Guion = Vec<Paso>`, `Paso { t: f64, evento: Option<String>, accion:
  Accion }`. `grabar(guion, resolver: &dyn Fn(&Efecto) -> Result<Respuesta,
  Motivo>, fps, sink)` applies each action at its instant, resolves every
  effect through `resolver` at once (rotorf-sico passes one that calls
  `fitai-core`; a failure stops the recording with the effect and its
  reason, since a reel must not show a refusal it did not script), and draws
  every frame into a motoreel `FrameSink` (`PpmSink` for the MP4, `SvgSink`
  for review). `eventos(guion)` writes fbf's shape: `{"duracion": s, "fps":
  f, "eventos": {name: t}}`, from the steps that name an event.

### 2.11a The board's layout (69-f2a)

Within the README's bands, rotorf-sico's `fbf/docs/estudio/maqueta.html`
(designer, 2026-12-01) governs the board's layout (owner, 2026-12-05). The
crate embeds Mono 500 and Saira 400 only, so the mockup's 700 and 500
weights draw in those. Every height below is phone pt, the README's unit.

- **Margins.** 34 pt on each side.
- **Header.** Mono 15.2 pt. Its line box is the mockup's 442–462 pt, so the
  baseline sits at about 457 pt: the README's 444 pt is the line's top, not
  its baseline.
- **Rows**, in the README's bands (466–504 and 510–548 pt). The mockup's
  rows are 2 pt taller, so the marker's foot reaches 1 pt into the gap under
  its band.
  - The number, Mono 23 pt, on the left. It is one piece with U+202F before
    the unit, so the mockup's smaller unit is not drawn.
  - The label, Mono 14.5 pt in `monito-gris`, on the right.
  - Under them, the meter, 11 pt tall:
    - a track in `ash-dim`;
    - a fill to `min(|M| / escala, 1)` of the track's width;
    - a 2 × 17 pt marker in `bone` at the fill's end.
  - In `Musculo` the fill takes the moment's step colour (the five flat
    steps of AC13: the width is the number, the colour its step). In `Piel`
    and `RayosX` the fill is `bone`: no colour.
  - Above the scale (the mockup has no such case): «fuera de escala», Saira
    14.5 pt in `monito-naranja`, sits at the left margin on the meter's
    line, its baseline at the track's foot, and the meter starts after it.
    The bands leave no room for a third line, and the label line is full;
    that row's track is shorter, its fill full, its marker at the end.
  - In `Musculo`, when the opposite group holds the joint, the bar shows
    what the figure shows (§2.7: the extensor at step 0): an empty fill at
    step 0. The number stays the real `|M|` (owner, 2026-12-05).
- **The pill.** It sits at 96–126 pt, centred, in the app bar under its
  title, which keeps 44–96 pt (the host draws it; the crate draws nothing
  there). It sat at 348–378 pt over the figure's feet until 69-f3 (owner,
  2026-12-10). Its background:
  - a fully rounded rectangle in `monito-marino` with a 1 pt `monito-dial-apagado`
    border, 14 pt of padding;
  - its text Saira 16 pt in `monito-gris`.
  The text depends on the layer:
  - `Piel` and `RayosX`: «arrastra para girar»;
  - `Musculo`: «toca un músculo · no es activación», which becomes «el color
    no es activación» after the first touch (the touch lands in 69-g2).
  The board gains a third piece, `Pieza::Fondo`, for it (owner, 2026-12-05).
  The pill's icons come with the controls (69-g).
- **The legend.** Mono 14.5 pt, `monito-gris`: «0–850 N·m · calculado»,
  the short form §2.9 allows on a tight line. The full label measures
  1250 px in Mono and does not fit; it heads the «Cómo se calcula» sheet
  (69-f2b). In `Musculo` it opens with the mockup's five-swatch key, 36 × 10 pt, in
  the five step colours. The three between `monito-musculo` and
  `monito-naranja` are mixes, as the figure's lit groups are (AC13's steps),
  not palette tokens; every other colour on the board is a token.
- **The app-only band** (600–810 pt), in the mockup's order:
  - the playback row, 600–644 pt (69-g);
  - the work card, 656–714 pt: a 1 pt `monito-dial-apagado` border, radius
    14 pt, «TRABAJO EN LA SUBIDA» in Mono 14.5 pt and «solo la barra ·
    calculado» in Saira 14.5 pt, both `monito-gris`, and the number in
    Mono 28 pt on the right;
  - the compact line of the uncoloured moments, under the card,
    `reparto::SIN_COLOR` = 722–738 pt. The playback row takes the top of the
    band. It is the one text allowed past the right margin, within the
    canvas: the squat's two uncoloured joints fit; the exercises that serve
    more joints have no scale, hence no board, in v1, and their line gets
    its overflow rule when they do (69-k).
  The power card («mide el tiempo para verla») waits for R-0069 OQ-7.

### 2.11b The muscle card (69-f2b1)

`tarjeta.rs` draws the open card (`Estado::tarjeta`) as the mockup's bottom
sheet (`maqueta.html`, panel 4), over the board, in the app's `Musculo`
only. Data first (`tarjeta::piezas`, the board's `Pieza`s), then drawn by
`tablero::dibujar`. The board gains `Pieza::Trazo`, a stroked segment, for
the close button's cross.

- **The sheet:** from 578 pt to the canvas's foot, full width, in
  `monito-dial-apagado`, its top corners rounded 22 pt (it is drawn past the
  foot so only those show); 34 pt side margins. The handle, 40 × 4 pt at
  588 pt, is `monito-gris` half over the sheet (a mix, as the scale's steps
  are). The close button, 44 pt round in `monito-marino` with a 2 pt cross
  in `bone`, sits at the right margin in the 600–644 pt header; the cross's
  ends are square, not the mockup's round caps.
- **The text, top down:** the title, the group's name in Saira Condensed
  800, 32 pt, `bone`; «dónde», Saira 16 pt, `monito-gris`; the joint,
  «MOMENTO EN LAS DOS RODILLAS», Mono 16 pt, `bone`; the number, Mono 40 pt,
  its unit Mono 22 pt, then the qualifier, Saira 16 pt, `monito-gris`; the
  note, Saira 16 pt in `monito-gris` with its key phrase in `bone`. The
  number's line keeps the mockup's 8 pt gaps, but 4 pt after the unit: the
  mockup sets the unit at −0.06 em, which `letras` does not, so the
  qualifier starts where the mockup's does. It fits after the unit for any
  three-digit number (the standard body up to the screen's 200 kg); after
  a four-digit one (a heavy lifter's own body, AC16's real number) it takes
  its own line, and the glúteo's note may then end in the last 34 pt, still
  on the canvas. Read
  text is 16 pt with 20.8 pt lines, wrapped greedily at the margins on
  spaces only, so a number never leaves its unit (U+202F). The mockup's
  700 and 500 weights are drawn in Mono 500 and Saira 400, as on the board.
- **The number** is the board row's for the group's joint at the drawn
  frame, as served. Its qualifier follows that frame's
  `SinglePosture { at }`: `parallel` «en el fondo», `upright` «arriba»,
  `partial` «en esta postura», each followed by «· calculado»; a frame
  without it says «calculado».
- **The texts** are `fisico`'s (rotorf-sico `fbf/docs/estudio/README.md`),
  in `textos::tarjeta`, an exhaustive `match` over the figure's twelve
  groups; `grupos.rs` keeps the colour table, and a test holds the two to
  colour exactly the same groups. The squat's
  corrections, found while outlining (owner, 2026-12-16): the calf says
  «Sin color por ahora: el tobillo sí se calcula, pero el gemelo también
  cruza la rodilla.» (the ankle is served); the upper body says «Sin color:
  la sentadilla no calcula hombro ni codo.» (the lumbar is served). The
  abdomen, which the README does not name, says «Sin color: el modelo no
  reparte el momento lumbar entre músculos.», and the pectoral, trapecio
  and antebrazo take the upper body's sentence; both approved by the
  owner (2026-12-16). The squat-specific sentences («la sentadilla», «el tobillo sí se
  calcula») are revisited when another exercise is drawn. The cuádriceps
  omits the rectus femoris line (§2.7) until `fisico` confirms it.
- **The preview** picks the card with a `<select>` (twelve groups and
  «cerrada»), enabled in `Musculo` only, until touch (69-g2).
- **No card** with the card closed, outside `Musculo`, in a reel, without a
  drawn frame or a scale (no board), or for a coloured group whose joint the
  frame does not serve.

### 2.11c The «Cómo se calcula» sheet (69-f2b2)

`hoja.rs` assembles the sheet's text from the drawn `Respuesta` (§2.9,
AC17) and draws it in the card's style, taller: from under the app bar
(134 pt) to the canvas's foot, covering the scene, with the card's handle,
close button and 34 pt margins (`tarjeta::lamina`). No scrolling (that
needs touch): the squat's text fits above 810 pt, tested at every load and
AC11 body. The preview opens it with a «CÓMO SE CALCULA» button.

- **Title** «CÓMO SE CALCULA», Saira Condensed 800, 32 pt, `bone`.
- **Then, read text** (Saira 16 pt wrapped as the card's, `monito-gris`,
  in 19.2 pt lines, 16 pt at 1.2, tighter than the card's 1.3 so the squat
  fits without scrolling), one paragraph each, 4 pt apart:
  1. the full label, «Calculado con un modelo de cuerpos rígidos, no
     medido.», in `bone`, then, flowing on, one sentence per served
     assumption, the range's and every frame's, once each in order of
     first appearance (frames first); `SinglePosture` is one sentence
     whatever its posture;
  2. the measures the range ran on (`rango.body`), each with its source:
     «Medidas: muslo 43 cm (tabla) · pierna 43 cm (tabla) · tronco 50 cm
     (tabla) · tobillo 38.8° (estándar)», in the unit the description
     serves for each key (metres in whole centimetres, degrees to a tenth,
     any other unit as served; `medido`, `tabla`, `estándar`); a key the
     crate does not name shows by its key; none served, no paragraph;
  3. the load, «Carga: 100 kg en la barra.» (`settings.bar_kg`; the
     control's 2.5 kg step keeps a tenth exact), and, when
     the hip or knee is served, «Cadera y rodilla: las dos piernas juntas.»;
  4. the drawing's caveats: «Dibujo: el modelo es 2D y se viste en 3D; los
     dos lados se dibujan iguales; los anchos no se ajustan al cuerpo.»
- **The sentences** live in `textos::supuesto`, an exhaustive `match`; the
  squat's twelve are the ones the owner approved (2026-12-16), the
  standard dorsiflexion's carrying the served value. The others, which no
  drawn exercise serves yet, are drafts for the owner's review in the PR.
- **The caption.** `hoja::texto(&Respuesta)` is the same paragraphs, one per
  line, without the title: the reel's caption (69-h writes it).
- **No sheet** with it closed, in a reel, or before an answer.

### 2.12 The backend (slice 69-a)

Two fields added to `ExerciseRange`, served by every model; additive, so
SPEC-0066's clients are unaffected (SPEC-0066 gets a changelog line):

- `body_lengths`: every length of the body the range was computed on (the
  library knows nothing of figures, hence the neutral name), as
  `UsedMeasure`s in metres with the keys `thigh`, `shank`, `trunk`,
  `upper_arm`, `forearm`, `ankle_height` and `wrist_to_grip` (the grip at
  the hand's centre of mass, as the arm models place it), each with its
  `Source`: measured when the request gave it, table otherwise (the last two
  have no measurement path). No height: the figure does not need it
  (`alto_hombro` is a sum of lengths, §2.6). The library already holds all
  of them in `Body`; today
  `body` reports only the measures each model uses. The Estudio draws from
  `body_lengths`; the sheet (§2.9) states `body`, what the model used.
- `work_j`: `Option<f64>`, for a model with a bar and a bar load above zero:
  `m · g · h`, `h` the bar's rise between the deepest and the highest
  **served** frames (so a range that stopped part-way gives the work of what
  it reached), the library's `g`. `None` otherwise: no bar, or an empty one
  («solo la barra» has nothing to count).

Tests: both fields for the standard body and a measured body; `work_j` on the
squat equals the hand computation at its frames, on a stopped range too;
`None` on the arm models and at 0 kg;
the existing error cases still answer as before (unknown id `404`, invalid
body `400` naming the field, no session `401`).

### 2.13 The Flutter host (slice 69-j)

- `estudio-web`: a `cdylib` with `wasm-bindgen` exports, as §2.13a built
  them (69-p). Rejected alternative: raw
  `extern "C"` exports with hand-managed memory, which needs its own
  marshalling for every call (S-OQ-5).
- `primlist.rs`: the frame as a little-endian binary list of `Prim2` (a
  version byte, then one record per primitive: kind, style, points).
- `mobile/lib/features/estudio/`: an `EstudioCanvas` widget with a
  `CustomPainter` that decodes the list and paints it, scaled to fit with the
  canvas's aspect, a `Listener` that converts each pointer event to canvas px
  and forwards it unchanged, and an effect runner that calls the existing
  API client and answers with `Datos` or `DatosFallidos`. No layout, no hit-testing, no number
  formatting in Dart (R-0069 AC27).
- The web build ships with the API release (`deploy-web.yml`), so the range
  JSON and the module move together. The native slice must version the JSON
  contract first, because installed apps outlive a deploy (ADR 0003).

### 2.13a The web preview (slice 69-p)

A shareable web page that shows the Estudio before the Flutter host
exists, built from 69-j's own pieces so that none of it is thrown away
(owner, 2026-12-05: «dale alta prioridad»).

- **`primlist.rs`** (in `estudio`, §2.13's): the frame as a binary list,
  little-endian, version 1. Coordinates and widths are `f32`: image units
  near ±2 keep about 1e-7 of precision, far below a pixel.
  - The header is the version (`u8`) and the primitive count (`u32`).
  - Each record holds:
    - its kind (`u8`: 0 point, 1 segment, 2 polyline, 3 edges, 4 text,
      5 path);
    - its style: stroke `r g b` (`u8`), `width` and `alpha` (`f32`), then
      the fill (`u8`: 0 none, 1 flat; when flat, `r g b` and `alpha`);
    - then the kind's points:
      - polyline and edges carry a `u32` count first (for edges, of
        segments: each is two points);
      - text carries `at`, `size`, `align` (`u8`: 0 left, 1 centre,
        2 right), `face` (`u32`), then its UTF-8 bytes after a `u32` length;
      - a path carries its subpaths after a `u32` count. Each subpath is
        `start`, `closed` (`u8`: 0 or 1), then its segments after a `u32`
        count, each a tag (`u8`: 0 line, 1 cubic) and its one or three
        points.
    - A style's fill is carried on every kind, as motoreel carries it;
      only a path paints it.
  - `codificar(&[Prim2]) -> Result<Vec<u8>, ErrorPrimlist>` refuses a
    gradient fill on any kind, which the Estudio never draws (its fields are
    motoreel's and private), and a count, text length or face beyond `u32`;
    each error names the first primitive at fault.
  - `decodificar(&[u8]) -> Result<Vec<Prim2>, ErrorPrimlist>` is the
    contract the hosts' decoders follow, tested by a round trip. The header
    is read whole before the version is judged; bytes that end early are
    `Corta`, bytes after the last record `Sobrante`, and an unknown version,
    kind, fill, alignment, closing byte or segment tag is refused naming
    it. A count is the host's claim: nothing is reserved for it before its
    bytes are read.
- **`estudio-web`** (`estudio/web/`, a member of the `estudio` workspace, a
  `cdylib`). Its `wasm-bindgen` class `Estudio`, each method a thin call
  into a pure `puente.rs` that tests without a browser:
  - `new(ejercicio, carga_kg, modo)` (`modo` `"App"` or `"Reel"`), then
    `efectos()`, the opening's effects as JSON, `[]` once read;
  - `accion(json, ahora) -> efectos_json`;
  - `cuadro(t) -> Uint8Array`, the frame as a `primlist`;
  - `reproduciendo()` and `profundidad(t)`, so the host knows when to keep
    drawing and where the depth slider stands;
  - `tarjeta()` (the open card's group, by its `Elegir` name, or `null`) and
    `hoja()`, so the host's controls follow a tap that opened or closed one
    (69-g2a).
  A refused call throws a JavaScript `Error` naming the cause, and the
  state is unchanged. The JSON:
  - an action is `{"Girar": r}`, `{"Capa": "Musculo"}`, `"Reproducir"`,
    `"Pausar"`, `"VistaInicial"`, `{"Profundidad": k}`, `{"Carga": kg}`,
    `{"MedirTiempo": s}`, `{"Cuerpo": "Estandar"}`,
    `{"Datos": {"ficha": n, "descripcion": {..}, "rango": {..}}}` or
    `{"DatosFallidos": {"ficha": n, "motivo": m}}`, `m` being
    `"SinConexion"`, `"Ilegible"` or `{"Campo": "bar_kg"}`: every `Accion`
    and `Motivo`;
  - an effect is `{"PedirRango": {"ficha", "ejercicio", "cuerpo",
    "carga_kg", "cuadros"}}`.
  An unreadable action or mode is a typed error, never a panic.
- **The page** (`estudio/web/vista-previa/`) is plain HTML and JavaScript,
  with no framework and no build step beyond `wasm-pack build --target web`.
  - A canvas of 1080 × 2215 px, scaled to fit.
  - A decoder of the binary list that paints with Canvas 2D.
  - Drag to turn (`Girar`), a depth slider, play and pause, the three
    layers, and the loads the page carries.
  - It answers `PedirRango` from `datos.json`: the standard body's served
    answers at 60, 100 and 140 kg. `examples/vista_previa_datos.rs` writes
    that file with `fitai-core` exactly as the API computes them, so the
    preview needs no deployed backend. The live API predates 69-a.
  - It draws a frame only while playback runs or for one second after an
    accepted action (the layers' animations end within it). Strokes have
    round caps and joins, as motoreel's SVG sink draws them.
  - **Its fonts (69-p2)** are its own: it asks nothing of another origin
    (owner, 2026-12-09). The panel wears the brand's roles (rotorf-sico
    `palette.toml [fonts]`) with the faces the crate already embeds:
    Saira 400 for its text, Saira Condensed 800 for its title, each at the
    one weight it is declared at. They are committed copies in
    `vista-previa/fuentes/`, byte-identical to `estudio/assets/fonts/`
    (the page's served root cannot reach that folder), unsubset (Saira
    Condensed's licence reserves «Saira» for a modified font), with their
    OFL texts beside them and linked from the panel. The panel keeps its
    260 px; its buttons are 12.5 px, the widest that keeps every label on
    one line. `tests/pagina.rs` in `estudio-web` holds all of it but the
    buttons' size, checked in a browser.
  - `pkg/` (wasm-pack's output) and `datos.json` are built, not committed:
    `cargo run --example vista_previa_datos -- web/vista-previa/datos.json`
    and `wasm-pack build web --target web --out-dir vista-previa/pkg`, from
    `estudio/`.
- **Where it is published:** an Artifact (private until the owner shares
  the link). Nothing in the infrastructure or CI changes. `wasm-pack` is a
  tool, not a dependency of the crate.
- **Not in 69-p:** touch (69-g2), the layers' animations (69-g1), the card
  and the sheet (69-f2b), the user's own body, and Flutter. The page
  carries no personal data.

## 3. Code outline

```rust
/// Applies `accion` at `ahora` (seconds) to `estado`.
///
/// Returns the new state and the data it needs (`Efecto::PedirRango`).
///
/// # Errors
/// [`ErrorAccion`] naming the value when it is outside its domain
/// (R-0069 AC2); nothing is clamped.
pub fn aplicar(
    estado: &Estado,
    accion: Accion,
    ahora: f64,
) -> Result<(Estado, Vec<Efecto>), ErrorAccion> {
    let mut nuevo = estado.clone();
    let mut efectos = Vec::new();
    match accion {
        Accion::Profundidad(k) => {
            let k = Unidad::new(k).ok_or(ErrorAccion::Profundidad(k))?;
            nuevo.cuadro_i = indice(k, estado.figuras.cuadros());
            nuevo.reproduciendo = None;
        }
        Accion::Carga { lugar: l, kg } => {
            let cuerpo = nuevo.cuerpo;
            let lugar = nuevo.figuras.lugar_mut(l)?;
            lugar.carga_kg = limites::carga(&lugar.ejercicio, kg)?;
            efectos.push(lugar.pedir(cuerpo)); // a new ficha; `vigente` stays drawn
        }
        Accion::Girar(delta) => camara::girar(&mut nuevo, delta, ahora),
        Accion::Tocar(p) => return toque::aplicar(estado, p, ahora),
        // …
    }
    Ok((nuevo, efectos))
}

/// The frame for `estado` at `t`: the same primitives for the same inputs.
#[must_use]
pub fn cuadro(estado: &Estado, t: f64) -> Vec<Prim2> { /* escena + tablero + controles */ }
```

## 4. Non-goals

- Native mobile builds (after their measurement), saving (R-0068), any
  physics in the crate, frontal-plane exercises, a stopwatch, store badges.
- Changing motoreel beyond slices 69-0 and 69-0b (requirements there).

## 5. Open questions

- **AC26's wording (owner).** One constructor through the library's JSON
  instead of two constructors compared by a test (§2.3). Proposal: accept,
  and record it in R-0069's decision log.
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-1. A third stack at the root.** `estudio/` is a Rust workspace that
  is neither the backend nor the mobile app. Proposal: yes, with its own CI
  job (fmt, clippy, test, a `wasm32-unknown-unknown` build) and a line in
  `project-specifics.md`'s layout.
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-2. Arm exercises in 3D (owner).** (a) A motoreel requirement for a
  one-arm sagittal pose with its side (slice 69-0b); the arm exercises wait
  for it. (b) A pose of the crate's own (`human-figure.md` §4 allows one):
  rig code here. Proposal: (a), since rotorf-sico's reels need the same
  pose. This narrows R-0069 OQ-10's answer (the curl and the pushdown join
  later, not in the first release).
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-3. The colour table beyond glúteo and cuádriceps (`fisico`).** The
  pantorrilla against the ankle (the gastrocnemius crosses the knee), the
  bíceps against the elbow (both heads cross the shoulder), the tríceps (its
  long head crosses the shoulder), the deltoides and the dorsal against the
  shoulder. Proposal: v1 colours only glúteo and cuádriceps; every other row
  shows its number with its group uncoloured until `fisico` approves it.
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-4. The squat's load limit and scale (owner).** The reels' 0–500 N·m
  is passed at about 120 kg. Proposal: the screen offers up to 200 kg and the
  scale is whatever the test fixes for it, rounded up to 50 N·m.
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-5. `wasm-bindgen`** as the web bridge (§2.13), a new dependency.
  *Answered 2026-12-02 (owner): the proposal.*

- **S-OQ-6. The app's frame height (owner; blocks 69-f2 and 69-h).** The
  README's mock-up is a 390 × 844 pt phone; mapped by `(pt − 44) · 2.769`,
  its app-only band (600–810 pt) falls at 1540–2121 px, past the 1920 px
  reel canvas of AC21. Does the app draw on a taller canvas (≈2215 px for
  844 pt) than the reel, or fit its app-only band within 1920 px?
  *Answered 2026-12-04 (owner): the taller canvas. The app draws on
  1080 × 2215 px, the reel on 1080 × 1920; above 1460 px both are the same
  geometry (AC22), and the app-only band lies below, where the reel draws
  nothing.*

## 6. Slices and acceptance criteria

Each slice is one PR of 100–400 lines, tests first.

- [x] **69-0 (motoreel).** motoreel depends on garust by git rev. *Test:*
  this repository's CI builds a crate that depends on `motoreel-humano` by
  git.
- [ ] **69-0b (motoreel).** A one-arm sagittal pose with its side
  (S-OQ-2). Blocks 69-k only.
- [x] **69-a. Backend: `body_lengths` and `work_j`** (§2.12). *Tests:* there.
- [x] **69-b. `Respuesta` and the contract.** The `estudio/` workspace and
  its CI job; `Respuesta::de_json`. *Tests:* every library entry's
  description and range serialized from `fitai-core` parses; an unknown
  joint, group, assumption or reason is an error (AC26).
- [x] **69-c. State, actions, effects (one figure).** `Estado`, `Accion`,
  `Efecto`, `aplicar`, `tempo`, `limites`, and `camara`'s initial view and
  wrap. *Tests:* every transition and every refused value (AC1, AC2); body,
  load and opening produce `PedirRango`; `Datos` fills the place; a stale
  `ficha` is dropped; `DatosFallidos` shows its reason and keeps the drawn
  answer; every index reached by `profundidad` and by playback is a served
  frame, a stopped and a rejected range included (AC18); the camera held
  while the skin opens (the whole 0.5 s until 69-g1 sets `Peel`'s stagger).
- [x] **69-d. The fitted, posed figure (squat).** `ajuste`, `pose`,
  `escena`, `cuadro` in the three layers' end states, SVG and PPM; the
  figure's tokens (`tokens.rs`, the rest in 69-f1) and its region
  (`reparto.rs`: x 92–988 px, y 250–940 px of the README's table, the rest
  in 69-f1); the orbit camera and `pelvis_encima` (`camara.rs`). motoreel
  and motoreel-humano at motoreel `0dfc89c`; the orbit is centred on the
  hip of the first served frame (standing), so the descent shows; the bar
  is drawn without plates (plates by load need their own rule); the
  layers' animations are 69-g1's and the colour 69-e's; AC12 is tested on
  the typed refusal, its text on screen joins with `letras` (69-f). *Tests:* drawn joints
  on the served points for the standard body and the range ends (AC10,
  AC11); a refused length (AC12); equal bytes for equal states (AC3).
- [x] **69-e. Colour and scale.** `grupos`, `escala`, and the colour wired
  to the figure in `Musculo` (owner, 2026-12-03): glúteo and cuádriceps lit
  by `Capas::con(grupo, paso / 4)` from the served frame's moment (both legs
  together, fbf's rule), every other group `Fondo::SinDato(0.5)`.
  *Tests:* the table, isquiotibiales and v1's uncoloured groups without
  colour (AC13, AC14); the scale test and «fuera de escala» (AC16).
- [x] **69-f1. Letters, tokens, layout.** `letras`, `tokens`, `reparto`.
  The three fonts copied from rotorf-sico's `brand/fonts/` (untracked there;
  SHA-256 in `estudio/assets/fonts/README.md`), their OFL texts from upstream
  (google/fonts, JetBrains); the README's pt map to canvas px as
  `px = (pt − 44) · 2.769` (from the 44 pt status bar), which puts the scene's
  134–392 pt at 249–964 px around 69-d's figure region (owner, 2026-12-03).
  *Tests:* equal outlines for equal strings; sizes ≥ 16 pt and 14.5 pt,
  buttons 44 pt, U+202F between number and unit, only solid tokens (AC21);
  the fonts' licences present.
- [x] **69-f2a. Texts, board, the app's canvas.** `textos`, `tablero`, and
  `reparto`'s two canvases (S-OQ-6). The board is data first (its pieces:
  texts and step bars, in canvas px), then drawn. Its rows: hip and knee,
  each with its number and its five-step bar; under them one compact line
  with every other served moment, uncoloured, in the app only: it does not
  fit above 1460 px, so it lies at the top of the app-only band
  (`reparto::SIN_COLOR`), and in a reel those moments are in the sheet and
  the caption (69-f2b) (owner, 2026-12-04, option b; under the work card
  since the mockup governs, §2.11a, owner, 2026-12-05). *Tests:* the header
  and the «no es activación» pill that stays in `Musculo` (AC13); leg rows
  say both legs (AC15); work only when served, in the app only (AC19); no
  clinical word in any string (AC20); every piece in its band, nothing of
  the app at or below 1460 px in reel mode (AC22).
- [x] **69-f2b1. The muscle card.** `Estado::tarjeta`,
  `Accion::Elegir`, `tarjeta.rs` (§2.4, §2.11b), and a card picker in the
  web preview; wired to touch in 69-g2. *Tests:* every group has its card,
  coloured exactly as §2.7 colours it (AC14); the number equals its board
  row at five depths and four loads, its qualifier follows the frame's
  posture, and a four-digit number keeps the qualifier in the margins;
  no clinical word (AC20); every piece within the sheet and its margins at
  every load; the card only in `Musculo`, never in a reel; a layer change
  closes it.
- [x] **69-f2b2. The «Cómo se calcula» sheet.** `hoja` (one sentence per
  served assumption, an exhaustive `match`; the reel's caption) and
  `Accion::Hoja(bool)`; opening one sheet closes the other (§2.4, §2.11c);
  a «CÓMO SE CALCULA» button in the web preview. *Tests:* every assumption
  has its sentence (AC17); the text follows the served answer (measures,
  sources, load); no clinical word (AC20); it fits from 134 pt to the foot
  at every load and AC11 body; the caption is the sheet's text; a number
  never leaves its unit. The squat's sentences approved by the owner
  (2026-12-16).
- [x] **69-f3. A bigger figure, the pill off its feet.** `colocacion`,
  the region to 960 px, the pill in the app bar (§2.10, §2.11a; owner,
  2026-12-10). *Tests:* every 15°, at three depths, three heights and in
  every layer, the figure stays in its region, fills at least 90 % of the
  dimension that limits it, and never meets the pill; one scale per body
  across loads; the floor on the region's bottom; a missing length refused.
- [x] **69-g1. Camera and layers.** `transicion.rs`, the sweep in
  `escena`, the held camera of §2.10. *Tests:* the blink strip (AC8); the
  pelvis order at 35°, 55°, 125° (AC9); the animation instants and the
  held camera (AC7). AC6 (the touched outline) joins 69-g2.
- [x] **69-g2a. Touch to action.** `Accion::Tocar`, `toque.rs` (§2.4's
  touch and picking), `Estado::tocado` and the pill's second text; the
  bridge's `Tocar` and a click on the preview's canvas. *Tests:* a tap at a
  point inside each visible group picks it, at several azimuths and depths,
  and a tap off the figure picks none (AC4); every row, both close buttons
  and the legend; the layer and reel rules; the pill after the first card;
  the bridge's adversarial JSON; the getters `tarjeta()` and `hoja()`.
- [ ] **69-g2b. The touched group drawn.** It keeps its colour, a 3 px
  `monito-blanco` outline traced from its pick pass, the others 25 % toward
  the shadow; its label at the centroid with its 2 px guide, ≥ 34 pt from
  the edge (AC5); outline and label follow the camera over a full turn
  without blinking (AC6).
- [ ] **69-h. Reel mode and script (one figure).** *Tests:* reel and app
  primitives equal above 1460 px and no app piece below (AC22); a script
  recorded twice gives equal bytes, its `eventos.json` and its caption equal
  to the sheet's text (AC17, AC23); a CI smoke render of a short script
  (AC28, single figure).
- [ ] **69-i. VS.** After a second leg exercise is served (SPEC-0066's
  66-d/66-e). `vs.rs` lists each group's exercise ids and offers those the
  library serves; `Figuras::Vs`, the place A/B, `grupo`, `poner` and
  `arrastrar` (moved here from 69-c). *Tests:* VS loads per place, placing
  produces `PedirRango`, B empty at open, a tap fills the free slot or
  swaps, the 250 ms drag, the shared index, scale and camera, the dimmed
  bar and «≈» below 5 % (AC24, R-0069 OQ-8); a group with fewer than two
  served exercises says so (AC25); the CI smoke render becomes a VS script
  (AC28).
- [x] **69-p. Web preview.** `primlist`, `estudio-web` and its page (§2.13a).
  *Tests:* every `Prim2` kind but a gradient round-trips through `primlist`
  within `f32` precision. A gradient, a truncated list and an unknown
  version or kind are refused with typed errors. Every action's and
  effect's JSON reads and writes, and a malformed one is refused. The page
  is checked in a browser: it loads, draws, turns, changes layer, plays and
  changes the load.
- [x] **69-p2. The preview's own fonts.** §2.13a «Its fonts». *Tests:* the
  page and its scripts carry no absolute or protocol-relative URL; every
  family a rule draws has its face at the weight drawn; the faces are the
  crate's files byte for byte, with their licences beside them and linked,
  and `fuentes/` holds nothing else; the panel's roles and 260 px. Each
  check refuses a sample built to break it (today's Google line among
  them). In a browser: no request leaves the page's origin, both faces
  load, no button wraps.
- [ ] **69-j. Flutter web host.** `estudio-web`, `primlist` (from 69-p), `EstudioCanvas`.
  *Tests:* every `Prim2` kind round-trips through `primlist`; a widget test
  paints a fixture frame, forwards a pointer event unchanged, and runs a
  `PedirRango` effect against a fake client that answers and one that fails
  (AC27); the `qa` agent's e2e
  (AC29); the wasm module's size recorded, assets and fonts included.
- [ ] **69-k. Arm exercises in 3D.** After 69-0b. The curl and the pushdown
  with their initial views. *Tests:* elbow and wrist on the served points
  within 1e-6 m (AC11); «EL BRAZO QUE TRABAJA» (AC15); only the working
  side lit.
- [ ] **rotorf-sico (its repository).** The first VS reel recorded through
  the crate, and a test there that fails when `tokens.rs` drifts from
  `brand/palette.toml` (R-0069 OQ-2).

**When R-0069 can pass QA.** Not before 69-i (which waits for a second leg
exercise, SPEC-0066's 66-d/66-e) and 69-k (which waits for motoreel's
69-0b). Until then the roadmap shows the slices done, not the requirement.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-02 | One constructor for the served data, from the library's JSON; rotorf-sico serializes `fitai-core`'s output with the API's `Serialize`. | R-0069 AC26 asks that the app's and rotorf-sico's inputs give equal values: one parser makes it true by construction, and the contract test guards the JSON. The owner accepted the wording on 2026-12-02. |
| 2026-12-02 | No interpolation between served frames. | R-0069 AC18: a drawn posture the engine did not compute must not carry numbers; with no in-between frames, every drawn posture has its own. |
| 2026-12-02 | The figure's lengths and the work come from the server (`body_lengths`, `work_j`); the crate holds no anthropometric table and no `g`. | Architect review: deriving them in the crate is physics on the device, against R-0069 AC26 and OQ-1. |
| 2026-12-02 | The crate asks for data through effects returned by `aplicar`. | Architect review: changing body, load or exercise needs a new range, and Dart may hold no Estudio logic (AC27). |
| 2026-12-02 | Accepted, with every proposal of §5: AC26's wording, `estudio/` as its own workspace at the root, the arm exercises after a motoreel one-arm pose, colour on glúteo and cuádriceps only until `fisico` reviews the rest, the squat's 200 kg screen limit with the scale the test fixes, `wasm-bindgen` for the web. | Owner, 2026-12-02: «si, acepto las propuestas». |
| 2026-12-09 | `estudio-web` exports `new(ejercicio, carga_kg, modo)` with `efectos()`, `reproduciendo()` and `profundidad(t)` beside `accion` and `cuadro`, in place of §2.13's `nuevo(json)`; the JSON carries every `Accion` and `Motivo`. | Built in 69-p and accepted by the architect's review: the opening's effects need a read after construction, the page needs to know when playback runs and where the slider stands, and three typed arguments say more than a JSON object. 69-j inherits this surface. |
| 2026-12-09 | The MVP is the squat-only Estudio in the Flutter app on the web, the phone's browser included; native after it (ADR 0003). VS (69-i) and R-0067's own body are not in it. The figure may grow and the pill move off its feet (69-f2a's layout changes). The API is redeployed when 69-j needs it. The preview's fonts are bundled, with their licence, and Google Fonts is not requested. | Owner, 2026-12-09: «va con tus recomendaciones». |
| 2026-12-09 | 69-g1: the reverse changes animate too; a change to or from `RayosX` is the sweep alone; the blink check is on the painted image; the camera holds 0.25 s. | Owner, 2026-12-09, accepting the 69-g1 outline's recommendations. motoreel exposes no part ids in its output; the hold comes from motoreel-humano's own schedule. |
| 2026-12-10 | 69-f3: the pill moves to the app bar under the title; the figure takes the whole scene band; its scale is fitted to each body, computed once per answer from the body alone, fixed across load, depth and turn. A future VS needs one shared scale for both figures. | Owner, 2026-12-10, accepting the 69-f3 outline's recommendations (a, a). Measured: the bar sets the width, the scene band the height, and the pill sat on the floor line, so any real gain needs the pill out of the scene. |
| 2026-12-10 | 69-p2: the preview's panel wears the brand's roles with the crate's own faces (Saira 400, Saira Condensed 800), no new font file; the copies are committed in `vista-previa/fuentes/` and tested byte-identical to `assets/fonts/`; the panel keeps 260 px and only its buttons' size changes. | Owner, 2026-12-10, accepting the 69-p2 outline's recommendations (Q1 a, Q2 a). |
| 2026-12-16 | 69-f2b splits into 69-f2b1 (the card) and 69-f2b2 (the «Cómo se calcula» sheet). The card opens through `Accion::Elegir(Option<Grupo>)` on `Estado::tarjeta`, only in the app's `Musculo`; the preview picks it before touch exists; 69-g2 maps a touch to the same action. The calf's and the upper body's card texts are corrected to what the squat serves. OpenStax 11.6 is quoted for `fisico` on the rectus femoris. Built with it, for the owner's review in the PR: the preview's `<select>` (not twelve buttons); 4 pt after the unit (the mockup's letter spacing); the qualifier on its own line after a four-digit number; the upper body's sentence for the pectoral, trapecio and antebrazo and a new abdomen sentence (both approved by the owner the same day: «Sí, a las dos cosas que preguntaste»). | Owner, 2026-12-16: «Q1 a, split en dos, lee OpenStax para el recto femoral». One piece was about 1,000 lines; the card's texts are `fisico`'s and can go first, the sheet's sentences wait for their OK. |
| 2026-12-16 | 69-f2b2: the «Cómo se calcula» sheet as outlined, with the squat's twelve sentences as proposed. | Owner, 2026-12-16, relayed: «Sí, a las dos cosas que preguntaste» (Q3, the sentences). |
| 2026-12-17 | The bridge gains `tarjeta()` and `hoja()`. | A tap changes the card and the sheet from inside the canvas. The host's picker and button must follow without keeping their own state, as `reproduciendo()` and `profundidad(t)` do (2026-12-09). Architect review of 69-g2a. |
| 2026-12-17 | 69-g2 splits into 69-g2a (touch to action) and 69-g2b (the touched group drawn); the figure is picked by colour through `Capas::enciende`, four passes per tap, without changing motoreel; a tap on the figure on `Piel` or `RayosX` does nothing. | Owner, 2026-12-17: «1 color, 2 sí, 3 nada» (to: picking by colour with the current API, or ids in motoreel; split in two; a tap outside `Musculo`). |

## Changelog

- 2026-12-02 — created (Draft).
- 2026-12-02 — revision 2: the architect's review applied (served `figure`
  and `work_j`; effects; horizontal translation only; the `dz` order; the
  screen's load limit; arm exercises after a motoreel pose; letters as
  outlines with their licences; slices split; every AC mapped to a test).
- 2026-12-02 — revision 3: the re-review applied (a ticket per request,
  stale answers dropped, a failure path, the drawn answer kept while
  waiting, the load per place in VS, `body_lengths` named neutrally beside
  `body`, `work_j` at 0 kg and on a stopped range, 69-f and 69-g split, when
  QA can run).
- 2026-12-02 — accepted by the owner with §5's proposals.
- 2026-12-02 — §2.12 at the 69-a code outline: `body_lengths` uses the
  library's `UsedMeasure` keys and serves no height (owner, 2026-12-02).
- 2026-12-03 — §2.3: each frame's assumptions are read too (owner's OK on
  the 69-b outline), so an unknown one is an error rather than skipped.
- 2026-12-03 — the 69-c outline (owner, 2026-12-03, its seven departures):
  VS moves to 69-i, `tocado` to 69-g2 and `aros` to 69-h; the state holds
  the depth `k`, not a frame index; `Estado::carga_kg` dropped (the place
  holds it); `Lugar::fallo: Option<Motivo>`; `limites.rs` moves to 69-c; the
  camera holds for the whole skin opening until 69-g1.
- 2026-12-03 — §2.4 at the 69-c review: the prose names the one-figure
  actions, and the held camera covers `vista_inicial` and folds on `aplicar`.
- 2026-12-03 — the 69-d outline (owner, 2026-12-03, its six decisions):
  motoreel at `0dfc89c`; the orbit centred on the first frame's hip; the bar
  without plates; the layers' end states; the figure's region from the
  README; AC12 on the typed refusal.
- 2026-12-03 — at the 69-d build: `garust` joins §2.1's dependencies (one
  copy, `cargo tree -d` empty); a bodyweight squat's arms reach forward
  (§2.6), the owner's call pending.
- 2026-12-03 — the 69-d review: every served length must be finite and
  positive by its own key, and the trunk longer than `dz` (a square root
  would hide a sign); AC11's bodies are written out in §2.6, pending the
  owner. garust's rejected alternative: motoreel re-exporting `Motor3` and
  `Pga3`, or an orbit constructor of its own (a motoreel change for one
  call).
- 2026-12-03 — the owner accepted 69-d's three open calls («acepto las
  tres»): garust as a direct dependency, a bodyweight squat's arms forward,
  and AC11's tested bodies.
- 2026-12-03 — the 69-e outline (owner, 2026-12-03): the scale is fixed by
  the bodies the Estudio draws (850 N·m for the squat), not the library's
  literal length ends (1150 N·m); the colour joins the figure in 69-e; the
  knee of both legs colours the cuádriceps as the hip colours the glúteo.
- 2026-12-03 — the 69-e review (owner): a flexor-held joint lights its
  coloured extensor at step 0, not without data; the pantorrilla's reason is
  «pending `fisico`» (S-OQ-3), not «crosses two joints».
- 2026-12-03 — the 69-f1 outline (owner, 2026-12-03): the fonts copied from
  rotorf-sico, their OFL licences downloaded from upstream, and the pt map
  offset by the 44 pt status bar.
- 2026-12-03 — §2.9: the provenance label is «calculado con un modelo de
  cuerpos rígidos» (owner; R-0069 AC17 reworded).
- 2026-12-04 — S-OQ-6 answered (the app's taller canvas); 69-f2 split into
  69-f2a and 69-f2b, the board's rows decided (owner, 2026-12-04).
- 2026-12-04 — the board's compact line is app-only, at the top of the
  app-only band (owner, option b): it does not fit above 1460 px.
- 2026-12-05 — §2.11a, after the architect's review of 69-f2a. The mockup
  governs the board within the README's bands. The bar becomes the mockup's
  meter, coloured by step in `Musculo` only, and a flexor-held joint's bar
  shows step 0. The pill reads «arrastra para girar» in `Piel` and `RayosX`
  and has a background piece. The legend uses the short «calculado». The
  compact line moves under the work card. Numbers of four or more digits
  split their groups with U+202F (`brand/notation.md`). Owner, 2026-12-05,
  the legend and the compact line included.
- 2026-12-05 — §2.13a and slice 69-p: a web preview built from 69-j's
  pieces (`primlist`, `estudio-web`), published as an Artifact (owner:
  high priority for the app).
- 2026-12-09 — §2.13a at the 69-p build: edges count segments, the
  alignment and closing bytes named, a closing byte other than 0 or 1 and a
  count beyond `u32` refused, the header read whole before its version is
  judged, the page's redraw window and strokes, and what is built rather
  than committed.
- 2026-12-09 — 69-p's architect review: §2.13 and §2.13a name the wasm
  surface as built (`new`, `efectos`, `accion`, `cuadro`, `reproduciendo`,
  `profundidad`) and every action and motive the JSON carries; 69-p done.
- 2026-12-09 — §2.10 for 69-g1: the layer changes (`transicion.rs`), the
  sweep, the held camera of 0.25 s and the blink check on the image; the
  MVP's scope in the decision log (owner, 2026-12-09).
- 2026-12-09 — 69-g1's architect review: the hold moves to `tempo` (no
  cycle); window bounds on `en + window`; a held turn survives a reversal;
  the blink check counts transients at four times the median, with its
  limit on muscle and x-ray stated; a change through an unscaled muscle
  layer noted.
- 2026-12-10 — 69-f3: §2.10's placement and fitted scale (`colocacion`),
  the region to 250–960 px; §2.11a's pill in the app bar (owner,
  2026-12-10).
- 2026-12-10 — 69-f3's architect review: the figure's objects move to
  `montaje` (no `escena` ↔ `colocacion` cycle); the place is computed once
  per accepted answer into `Lugar::colocada`; the bound measured on the
  ink hulls, its exactness stated, its premise the squat's; the VS note
  reworded; the title's 44–96 pt kept.
- 2026-12-10 — §2.13a «Its fonts» and slice 69-p2: the preview bundles its
  fonts and requests no other origin (owner, 2026-12-10).
- 2026-12-16 — §2.4's card state and action, §2.11b the muscle card, 69-f2b
  split into 69-f2b1 and 69-f2b2, §2.7's OpenStax note (owner, 2026-12-16).
- 2026-12-16 — 69-f2b1's architect review: the qualifier's own line after a
  four-digit number; the card's text in `textos::tarjeta`, the colour table
  in `grupos.rs` (§2.7); the slice's own choices in the decision row; 69-f2b1
  done.
- 2026-12-16 — the abdomen's and the reused upper-body card texts approved
  (owner).
- 2026-12-16 — §2.4's sheet state and action, §2.11c the «Cómo se calcula»
  sheet; its squat sentences approved (owner, 2026-12-16).
- 2026-12-16 — 69-f2b2's architect review: measures in the description's
  unit, an empty measures paragraph dropped, the load's sentence in `textos`,
  the assembled text scanned for clinical words, `SUPUESTOS` kept whole by a
  compile-time witness; 69-f2b2 done.
- 2026-12-17 — §2.4's touch and picking, `tocado`; 69-g2 split into 69-g2a
  and 69-g2b (owner, 2026-12-17).
- 2026-12-17 — 69-g2a done: the skin's opening and the bar's code in §2.4,
  the bridge's two getters in §2.13a (architect review applied).
