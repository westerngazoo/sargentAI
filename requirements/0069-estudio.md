# R-0069 — The Estudio: the 3D figure that shows each joint's moment, in the app and in the reels

- **Status:** Accepted (owner, 2026-12-02)
- **Milestone:** M6 (the lift model, shown to the lifter)
- **Owner:** see [`project-specifics.md`](../project-specifics.md)
- **Created:** 2026-12-02
- **Depends on:** R-0066 (the exercise model library: every number on this
  screen), R-0067 (the standard body and the lifter's own body, AC1 and AC2),
  R-0058 (the lifter's measured segment lengths). ADR 0001 (garust is the
  kernel) and ADR 0002 (the one written exception to the thin client, the
  precedent for OQ-3).
- **Outside this repository:** motoreel R-0023 and its crate
  `motoreel-humano` (the figure: layers, fit, poses; contract in motoreel's
  `docs/human-figure.md`), merged in
  [westerngazoo/motoreel#15](https://github.com/westerngazoo/motoreel/pull/15)
  and [westerngazoo/motoreel#16](https://github.com/westerngazoo/motoreel/pull/16).
  The approved design lives in rotorf-sico, `fbf/docs/estudio/`: the mock-up
  (`maqueta.html`, `designer` SHIP 2026-12-01) and the VS prototype
  (`comparador/`, `fisico` and `designer` SHIP 2026-12-02,
  [westerngazoo/rotorf-sico#210](https://github.com/westerngazoo/rotorf-sico/pull/210),
  [westerngazoo/rotorf-sico#211](https://github.com/westerngazoo/rotorf-sico/pull/211)).
- **Related:** R-0068 (the gym studio, Draft): its OQ-3 asks how the 3D figure
  is drawn, which this requirement would answer; its AC13 is discussed in OQ-6.
- **Realized by:** SPEC-0069 (to be written)
- **QA:** `qa` agent run scoped to this requirement

> **Accepted with §5's proposals** (owner, 2026-12-02). A criterion that
> names an open question follows that question's answer.

## 1. Statement

Físico Buen Físico App (the public name, owner 2026-12-02; Goose Physics
inside this repository) has a screen, the **Estudio**. It shows a modelled
exercise on a 3D human figure fitted to the lifter's measurements. The lifter
switches the figure between skin, muscle and x-ray; turns it with a finger;
touches a muscle group to see the joint it extends and that joint's moment in
N·m; plays the repetition or scrubs its depth. In **VS mode** the lifter picks
a muscle group and places two exercises side by side, each figure with its own
moment bars on one shared scale.

A Rust crate, `estudio`, in this repository draws everything on the screen:
the figure on motoreel and `motoreel-humano`, the bars, the controls and the
cards. Flutter hosts the canvas and passes it the touches. The crate is a pure
state machine: an action turns a state into a state, and a state at an instant
gives a frame, the same frame every time.

The crate has a **reel mode**. The reels of @fisicobuenfisico are recordings of
this screen: rotorf-sico depends on the crate by path, plays a scripted list of
actions through it and records the frames with motoreel. So a reel shows the
app, and a number in a reel is the number the app shows for the same body,
exercise and load.

Every number comes from the app's engine (R-0066's library on garust) for the
body the figure is fitted to. The crate computes no physics. It draws what the
engine answered.

## 2. Rationale

- **The audience learns the app before it exists.** The owner wants to get
  @fisicobuenfisico's audience used to the metrics (2026-12-01: "una screen
  que se vaya a quedar en el app para irlos acostumbrando a las métricas…
  vamos homologando el formato"). If every reel is a recording of the
  Estudio, every reel is also a tutorial.
- **One image and one number, or the claim breaks.** R-0066 found the reels'
  own scripts disagreeing with the model by 35 % on the squat (its decision
  log, 2026-11-21). A reel that is a frame of the app's screen, fed by the
  app's engine, cannot disagree with the app.
- **The lifter's own body.** The product's claim is mechanics from your own
  measurements. `motoreel-humano` can now fit its figure to a person's lengths
  in three stages, so the figure that shows the numbers is the body the
  numbers were computed for.
- **The design is done.** The layout, tokens, colour rules and texts passed
  `designer` and `fisico` in rotorf-sico. This requirement carries them over
  as acceptance criteria instead of redesigning.
- **R-0067 and R-0068 both need a figure.** R-0068 OQ-3 asks how a 3D figure
  reaches the app. Building it once, as this crate, answers it for both.

## 3. Acceptance criteria

### The state and the actions

- **AC1. The state.** The crate's state holds, and nothing else on screen
  depends on anything outside it and the served answer (AC24):
  - the exercise (a library id), the load and the body (standard or the
    lifter's, R-0067 AC1–AC2);
  - the depth `k` ∈ [0, 1] and whether the repetition is playing;
  - the layer: `Piel`, `Musculo` or `RayosX`;
  - the camera's azimuth (free, AC8) and its elevation *(OQ-9)*;
  - the touched group, `Option<Grupo>`;
  - the mode, `App` or `Reel`;
  - one figure, or VS: a muscle group and two slots, A and B, either of which
    may be empty;
  - the measured lift time, `Option<seconds>` *(OQ-7)*.
- **AC2. The actions.** `girar(delta)`, `vista_inicial()`, `capa(c)`,
  `tocar(x, y)`, `reproducir()` / `pausar()`, `profundidad(k)`,
  `medir_tiempo(t)`, and in VS `grupo(g)`, `poner(ejercicio)` and
  `arrastrar(…)`. Each is a pure function from a state to a state. A value
  outside its domain (`k` outside [0, 1], a time that is not finite and
  positive, an exercise outside the chosen group) is a typed error naming the
  value, never clamped.
- **AC3. Deterministic frames.** `cuadro(estado, t)` returns a list of 2D
  primitives. Two calls with the same state and instant give the same bytes
  once written as SVG and as PPM. The crate reads no clock, no randomness, no
  file and no network.

### Touch

- **AC4. Hit-testing.** `tocar(x, y)` inside the projected outline of a group
  selects that group. A touch on a board row selects its group. A touch on a
  control acts on it. The outline used for the test is the one drawn in the
  frame for the same state.
- **AC5. The touched group.** It keeps its moment colour and gets a 3 px
  outline in `monito-blanco`; the other groups dim 25 % toward the shadow.
  Its label is anchored at the group's projected centroid with a 2 px guide,
  34 pt or more from the edge. The card puts the joint first and says the
  colour is what the joint asks, not what the muscle does (texts in
  rotorf-sico's `fbf/docs/estudio/README.md`).
- **AC6. Following the camera.** While the camera turns, the outline and the
  label follow the group without blinking. Tested on a strip of frames over a
  full turn.

### Layers and the camera

- **AC7. Layer changes animate as in the reels.** The skin opens in facets
  (about 0.5 s), the x-ray sweeps in `monito-cian` (0.6 s), a touch leaves a
  ring (0.15 s). The camera holds while the skin starts to open
  (`motoreel-humano`'s limit, its §7).
- **AC8. Free rotation.** A horizontal drag turns the azimuth through the
  full circle, with no end stop. Each exercise opens on its own initial view
  (the squat: 125°, toward the back, elevation 1°), and a button returns to
  it. For every exercise shipped, a frame every 5° over the full circle passes
  the blink check. A sector that fails is reported to the owner, not quietly
  fenced off (`motoreel-humano` §7 names two known limits: the head painted
  after the neck, and muscle–muscle pairs without an order rule).
- **AC9. The pelvis order follows the camera.** Whether the skin's pelvis is
  painted over the torso (`pelvis_encima`) is decided from the camera, never
  fixed per exercise. Tested at 55°, 125° and a three-quarter front view
  where the shorts must not cover the hands.

### The figure fitted to the lifter

- **AC10. Fitted from the computed body.** The figure is fitted with
  `motoreel-humano`'s three stages from the body the engine computed with:
  `Base { alto_hombro, hombro_agarre }`, `TramosBrazo { brazo, antebrazo }`
  and `Medidas { muslo, espinilla, tronco, tobillo }`. The spec maps each
  field to fitAI's segment lengths and says how a field fitAI does not
  measure is derived *(OQ-5)*. The screen says which lengths are measured and
  which come from the table, as R-0067 AC2 does.
- **AC11. What is drawn is what was computed.** For the standard body and the
  bodies at the ends of R-0067's ranges, the drawn hip, knee, ankle and
  shoulder lie on the served joint points to 1e-9 m and the grip within
  0.02 m (`motoreel-humano` §4, `PoseSagital`). A figure that cannot follow
  the body's lengths does not meet this criterion.
- **AC12. A refused length is shown, never bent.** A length
  `motoreel-humano` refuses (outside 0.5×–2× of its own, `ErrorMedidas`) is
  shown as a refusal naming the field. The figure is not drawn on the
  standard body in its place without saying so.

### Colour, numbers and their provenance (fbf's rules)

- **AC13. Colour is the joint's moment.** In `Musculo`, each group takes the
  moment at the joint it extends (glúteo ← caderas, cuádriceps ← rodillas),
  on one fixed scale per exercise, in five flat steps from `monito-musculo`
  to `monito-naranja`; the bars use the same colours. The header says
  «COLOR = MOMENTO EN LA ARTICULACIÓN» («MOMENTO EN LA ARTICULACIÓN» in the
  other layers). While there is colour the screen says «no es activación»,
  and in `Musculo` that pill stays. Never activation, never a muscle's force
  (`motoreel-humano` §5).
- **AC14. The two-joint rule is per group.** A group that crosses two joints
  of the model (isquiotibiales) has no colour, and its card says why. The
  cuádriceps takes the knee's colour and its card says the rectus femoris
  also crosses the hip, once that line is confirmed against its source
  (rotorf-sico's brief, §7); unconfirmed, the line is dropped. A group whose
  joint the exercise does not compute (pantorrilla, the upper body in a
  squat) has no colour and a card that says so.
- **AC15. Both legs together.** Leg moments are both legs together, as the
  library computes them (`biomech::segments`: the thigh and shank are both
  legs). The rows say so («2 CADERAS · GLÚTEO», «CADERAS · LAS 2 JUNTAS»),
  and per-side numbers are never mixed in. An arm exercise says «EL BRAZO
  QUE TRABAJA». The crate labels what the engine serves; it never doubles or
  halves a number.
- **AC16. The scale is never clipped in silence.** The scale is fixed for an
  exercise (for a muscle group in VS) and is at least the largest moment the
  screen can show at the largest load the screen allows; a test over the load
  parameter fixes it. A moment above the scale shows its real number and its
  bar is marked «fuera de escala».
- **AC17. Every number says where it comes from.** Each number reads
  «calculado con un modelo de cuerpos rígidos» or names what was measured
  (a short «calculado» where a line is tight: the board's legend reads
  «0–850 N·m · calculado», and the full label heads the sheet). The legend opens a
  «Cómo se calcula» sheet that gives the model and its assumptions. Its text
  is built from the served model's own description (body, load, plane,
  quasi-static) and not copied from the reels, whose text names their own
  model. The same text is the caption of every Estudio reel.
- **AC18. Numbers only where the engine computed.** Colour and numbers appear
  at postures the engine served. A frame drawn between two served postures is
  drawing and carries the numbers of neither, or the spec shows the engine
  computes it. (The comparador showed the leg only at the bottom for this
  reason.)
- **AC19. Work and power.** Work is «TRABAJO EN LA SUBIDA · solo la barra ·
  calculado», W = m·g·h with h the bar's rise in the served postures. Power
  appears only with a measured time: P = W / t of the lift, «medido: tiempo ·
  calculado: trabajo» *(OQ-7)*.
- **AC20. Physics, not clinic.** No «es seguro», «previene lesiones», no
  diagnosis, no prescription (R-0045 AC14).

### The modes

- **AC21. App mode.** The layout, sizes and tokens are those of rotorf-sico's
  `fbf/docs/estudio/README.md` (its table in pt, on a 1080 × 1920 canvas,
  1 pt = 2.769 px): read text ≥ 16 pt, labels ≥ 14.5 pt, buttons 44 pt,
  U+202F between a number and its unit. Only solid tokens *(OQ-2)*.
- **AC22. Reel mode.** No status bar and no back button; each touch leaves a
  44 pt ring in `monito-blanco`; the compact card takes the bars' place. For
  the same state, the reel frame and the app frame are identical above
  1460 px; at and below 1460 px the reel carries nothing of the app (the
  subtitle and caption zone).
- **AC23. The reel script.** A reel is a list of `(t, action)`. Played
  through the crate and recorded with motoreel it gives the frames of the
  MP4, and its instants are written to `eventos.json` in fbf's format, for the
  voice and the sound. Recording the same script twice gives the same bytes.
- **AC24. VS mode.** The lifter picks a muscle group, then places exercises
  of that group in A (blue) and B (pink). It opens with B empty. A tap puts
  an exercise in the free slot, or swaps A and B; a drag starts after a
  250 ms press, so it does not fight the scroll. The two figures share the
  depth, the playback and the camera, and their bars share the group's
  scale. The bar that reads less dims to 0.4 *(OQ-8 for a near tie)*. The
  reels of the Estudio use this mode (owner, 2026-12-01).
- **AC25. Only modelled exercises.** The exercises offered are the library's
  served entries (R-0066 AC7), for the body shown. A group with fewer than two
  says so in VS instead of offering a placeholder. *(OQ-10 for which groups
  ship first.)*

### The boundaries of the crate

- **AC26. A pure drawing crate.** `estudio` has no I/O and no physics. Its
  input is the state and one type holding the engine's answer (postures,
  moments, the bar's path, the model's description). The app builds that type
  from R-0066's JSON; rotorf-sico builds it from `fitai-core` directly. Both
  constructors are tested to give equal values for the same request.
- **AC27. Flutter hosts, Rust draws.** Flutter paints the crate's primitives
  and forwards touches with their coordinates. Dart does no hit-testing, no
  layout of the Estudio and no number formatting. *(OQ-3 for where the crate
  runs.)*
- **AC28. The reel path is guarded here.** A test in this repository renders
  a short VS script in reel mode to PPM and `eventos.json`, so a change here
  that would break rotorf-sico's recording fails in this repository's CI.
- **AC29. Tests.**
  - Unit (crate): each action's state transition and each refused value;
    byte-equal frames for equal states (SVG and PPM); hit-tests inside and
    outside each group's outline, on board rows and controls; the 5° strip
    over the full circle without blinks; the pelvis order at the three named
    views; the fit's joints against the served points (AC11) and a refused
    length (AC12); the scale test over the load (AC16); no colour on the
    isquiotibiales and on groups without a joint; no number between served
    postures (AC18); reel frame equal to app frame above 1460 px and empty of
    app pieces below.
  - Backend: the served answer for the Estudio carries what AC26 needs, with
    its error cases (unknown exercise, invalid body, load out of range).
  - Client: the canvas shows the crate's frame and forwards a touch to the
    crate unchanged.
  - The e2e tests are owned by the `qa` agent: a lifter opens the Estudio on
    the standard body, turns the figure, switches to `Musculo`, touches the
    glúteo and reads the hips' moment with its provenance, then switches to
    their own body and sees the figure and the number change; and a VS
    comparison of two leg exercises, played through.

## 4. Constraints & non-goals

- **No new physics.** The crate draws. An exercise the library lacks (the
  45° leg press until SPEC-0066 ships it; any frontal-plane exercise, such as
  the lateral raise) is a library entry through R-0066's process first.
- **The figure turns in 3D; the model does not.** The model is sagittal and
  quasi-static (R-0066). «Cómo se calcula» says the model is 2D from the side,
  each posture held still, and that both sides of the body are drawn alike.
- **Widths are not fitted** (`motoreel-humano` §7): only lengths. The sheet
  says so.
- **No saving, no authoring.** Saving a variant is R-0068's.
- **No activation.** Measured activation (EMG), if ever wanted, is its own
  requirement, as reported data with its source.
- **motoreel is not changed here.** What the Estudio needs from motoreel (for
  instance garust by git, OQ-4) is a requirement in motoreel's repository.
- **No store badges.** «Próximamente para iPhone y Android» until a
  pre-order or pre-registration exists (rotorf-sico decision, 2026-12-02).
- **No new dependency is decided here.** OQ-3 and OQ-4 may need some; the
  spec names each with the alternative it rejected.

### Cross-references this draft proposes (not applied; their owners decide)

- R-0068 OQ-3: answered by this requirement's crate, if accepted.
- R-0068 AC13 ("never coloured or scaled by force, effort or activation"):
  admit the joint-moment colour under AC13–AC16 here (OQ-6).
- R-0067: whether its screen opens the Estudio's figure (OQ-6).
- `project-specifics.md`, Domain notes: the thin-client exception, if OQ-3 is
  answered (a), through an ADR.

## 5. Open questions

- **OQ-1. Where the numbers come from (the shared physics).** Today the
  reels' moments come from fbf's models (`fbf/motor/src/prensa_sentadilla.rs`,
  `fbf/motor/src/lateral.rs`) and physics-lab's `mecanica` crate. For a
  number in a reel to be the app's number for the user's measurements, one
  model must be shared as a crate.
  - (a) **fitAI's library is the one source.** `fitai-core` is already pure
    (no I/O; serde, thiserror, garust) and computes for any body. rotorf-sico
    depends on it by path for the reels' numbers, as it will on `estudio`.
    fbf's models and `mecanica` become prior art and oracles, as R-0066
    already treats the reels.
  - (b) **Extract a shared crate from fbf's models or `mecanica`.** It
    reverses R-0066's decision of 2026-11-21 ("every exercise's physics comes
    from the app's engine") and ADR 0001 §5, and gives the app a second
    kernel beside garust.
  - (c) **Move `mecanica` into fitAI.** The same two problems as (b).

  Proposal: (a). Consequences the owner should accept knowingly: the reels'
  published numbers will move where the models disagree (the squat's 445 and
  242 N·m come from fbf's model, not fitAI's); the comparador's pairs need
  the library to have both exercises (the leg press is SPEC-0066's, not yet
  shipped; the lateral raises are frontal-plane and not in the library). Split
  `fitai-core` only if a second reason appears; pulling all of it by path
  costs rotorf-sico nothing at run time.

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-2. Where the app takes the brand tokens from.** The palette is
  rotorf-sico's `brand/palette.toml` (the `monito-*` tokens) and its fonts and
  shapes are in `brand/rf-marca`, a crate that also pulls motoreel-typeset,
  ttf-parser, ab_glyph and guion-video-creator's crates.
  - (a) fitAI reads `palette.toml` by path at build time. fitAI's CI would
    need rotorf-sico checked out beside it.
  - (b) fitAI depends on `rf-marca`. The same CI problem, and its weight.
  - (c) **fitAI owns a copy** of the tokens the Estudio uses, in the
    `estudio` crate, with the rotorf-sico commit it came from; a test in
    rotorf-sico (where both repositories are present) fails if they drift.
  - (d) A small tokens-only crate or file both repositories depend on.

  Proposal: (c) now, (d) if a third consumer appears. Since the reels are the
  crate's frames, the reels take their colours from the crate, so the copy
  is the one that reaches the screen. The fonts drawn by Rust must also be
  embedded: their licences must allow shipping them in a store app (to be
  checked in the spec).

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-3. Where the crate runs.** Rust draws and Flutter hosts (owner). A
  drag that turns the figure needs a frame in a few milliseconds, so:
  - (a) **On the device.** WebAssembly in the web build; a native library on
    Android and iOS (an FFI bridge: a new dependency). The physics stays on
    the server; only drawing moves. It needs an ADR, as ADR 0002 did for pose
    estimation. The record: the fitAI spike measured 19 ms a frame
    (`Faceted`) and 48 ms (x-ray) in wasm before motoreel R-0022 made the
    order 4–9× faster (2.5 ms natively on an Apple M5). No measurement on a
    mid-range Android phone exists.
  - (b) **On the server.** Every turn of the camera is a round trip: not
    viable for a drag.

  Proposal: (a), web first (wasm), native after a measurement on a mid-range
  Android phone, with ADR 0003 "drawing on the device".

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-4. The build chain.** motoreel depends on garust by the path
  `../../../garust`; fitAI pins garust by git rev. As a git or path
  dependency of fitAI, motoreel's own path would not resolve in fitAI's CI.
  Proposal: a motoreel requirement to depend on garust by git rev; `estudio`
  exchanges plain numbers with `fitai-core`, never garust types, so two garust
  revisions in one build do not meet.

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-5. The measurements the figure needs and fitAI does not take.**
  `alto_hombro`, `hombro_agarre` and `tobillo` are not among R-0067's segments
  (trunk, upper arm, forearm, thigh, shank), and `motoreel-humano`'s `tronco`
  is the vertical hip-to-shoulder distance. Proposal: derive them from the
  same table as the standard body, and say so on screen (AC10). Measuring them
  is a later change to R-0058.

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-6. R-0067 and R-0068.** Is the Estudio its own screen, or the figure
  of R-0067's interactive model? Proposal: its own screen first (it is what
  the reels record); R-0067's screen adopts the figure in a later slice, and
  R-0068 builds on it. R-0068 AC13 forbids colouring the muscle layer by
  force, effort or activation; the joint-moment colour here is none of those,
  but the wording should say so (a cross-reference for R-0068's owner).

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-7. Where the lift time comes from.** Power needs a measured time.
  Proposal: the state keeps `medir_tiempo`, and the app offers no stopwatch in
  this requirement, so power does not appear in the app until a source exists
  (the lifter's video, R-0044/R-0065). A reel script may set a time only if it
  names its measurement.

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-8. The near tie.** 242 against 234 N·m dims B as if it lost clearly.
  Proposal (from the comparador): show «≈» and keep both lit below a 5 %
  difference.

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-9. The camera's elevation.** Proposal: fixed at 1° in this
  requirement; a vertical drag does nothing. Free elevation would cross
  `motoreel-humano`'s limit for the head (painted after the neck, right only
  above the waist and in front).

  *Answered 2026-12-02 (owner): the proposal.*

- **OQ-10. The first exercises and groups.** The library serves the squat,
  the dumbbell curl and the triceps pushdown; the lat pulldown, the 45° leg
  press and the hack squat come with SPEC-0066's later slices. Proposal: ship
  the single-figure mode on the three served exercises, and VS with the leg
  group (squat against the leg press, or the hack squat) once the second leg
  exercise lands.

  *Answered 2026-12-02 (owner): the proposal.*

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-01 | Rust draws everything (figure, bars, controls, card) on motoreel; Flutter hosts the canvas and passes the touches. | Owner, recorded in rotorf-sico's `fbf/docs/decisions.md` (2026-12-01): the reel and the app are the same image. |
| 2026-12-01 | The `estudio` crate lives in fitAI; rotorf-sico uses it by path to record the reels. | Owner, same record. |
| 2026-12-01 | The Estudio's reels are "X against Y": the screen has a VS mode. | Owner, same record. |
| 2026-12-02 | The app's public name is «Físico Buen Físico App». | Owner, rotorf-sico decision log, 2026-12-02. |
| 2026-12-02 | Recorded as a Draft; a new requirement, not an amendment of R-0067 or R-0068. | R-0067 is Accepted and in spec review; R-0068 is a Draft about saving. This adds the drawing crate, its modes and the reel path, and proposes cross-references instead of editing them. |
| 2026-12-02 | Accepted, with the proposal of every open question: OQ-1 (a) fitAI's library is the one source of numbers, the reels included; OQ-2 (c) the crate owns a copy of the tokens with a drift test in rotorf-sico; OQ-3 (a) the crate runs on the device, web first, through ADR 0003; OQ-4 a motoreel requirement for garust by git rev; OQ-5 derived lengths from the table; OQ-6 its own screen first; OQ-7 no stopwatch, so no power in the app yet; OQ-8 «≈» below 5 %; OQ-9 elevation fixed at 1°; OQ-10 single figure on the served exercises, VS with the leg group once a second leg exercise lands. | Owner, 2026-12-02: «si», to "¿Me das el OK y las respuestas a las preguntas abiertas?" after the proposals and their consequences (the reels' published numbers move where the models disagree) were laid out. |
| 2026-12-02 | AC26 is met by one constructor: the app and rotorf-sico both parse the library's JSON (rotorf-sico serializes `fitai-core`'s output with the API's `Serialize`), so their inputs are equal by construction, guarded by a contract test (SPEC-0069 §2.3). | Owner accepted SPEC-0069 §5 on 2026-12-02: «si, acepto las propuestas». |
| 2026-12-02 | OQ-10 narrowed: the curl and the pushdown join the Estudio after a motoreel one-arm sagittal pose (SPEC-0069 S-OQ-2, slices 69-0b and 69-k); the first release draws the squat, then the leg exercises as they enter the library. | Same answer. motoreel's pose applies to both arms and has no working side, and R-0069 §4 keeps rig code in motoreel. |
| 2026-12-05 | The board's legend says the short «calculado»; the full provenance label heads the «Cómo se calcula» sheet. | Owner, 2026-12-05: under the mockup's mono legend the full label (~1250 px) does not fit the 1080 px canvas (SPEC-0069 §2.11a). |
| 2026-12-03 | The provenance label is «calculado con un modelo de cuerpos rígidos», not «calculado, no medido»; not «simulación», since the model is quasi-static and simulates no motion. | Owner, 2026-12-03: «calculado no medido» is ambiguous; accepted the proposal («me gusta aceptada tu propuesta»). |
| 2026-12-10 | Accepted for the MVP, as a follow-up: on the muscle and x-ray layers AC8's blink check catches only a whole-figure blink. A part-level check waits for part ids in motoreel's output. | Owner, 2026-12-10, on PR #218 (69-g1): translucent and glowing paint hides a partial jump under the clean strip's own peaks (SPEC-0069 §2.10). |
| 2026-12-10 | Accepted for the MVP, as a follow-up: AC9's hands-versus-shorts check passes with either pelvis order in the squat (the hands hold the bar at the shoulders). It binds once an exercise with the hands near the hip is drawn. | Owner, 2026-12-10, on PR #218 (69-g1). |
| 2026-12-10 | The figure's scale is fitted to each body, once per answer, fixed across load, depth and turn; the help pill moves to the app bar. A future VS (AC24) needs one scale shared by both figures. | Owner, 2026-12-10, accepting the 69-f3 outline (SPEC-0069 §2.10, §2.11a). |

## Changelog

- 2026-12-02 — created (Draft).
- 2026-12-02 — accepted by the owner with §5's proposals.
- 2026-12-03 — AC17's provenance label reworded (owner).
- 2026-12-05 — AC17: the board's legend uses the short «calculado»; the full
  label heads the sheet (owner).
- 2026-12-10 — decision log: 69-g1's two accepted follow-ups (AC8, AC9) and
  69-f3's fitted scale with its VS note (owner).
