# R-0070 — The Análisis view: the forces behind the colour, as a machine-vision HUD

- **Status:** Accepted (owner, 2026-12-04, with §5's proposals and the
  scan's look amended: red only while it plays, then the metrics in green)
- **Milestone:** M6 (the lift model, shown to the lifter)
- **Owner:** see [`project-specifics.md`](../project-specifics.md)
- **Created:** 2026-12-04
- **Depends on:** R-0069 (the Estudio: its state and actions, its layers, the
  colour by joint and the fixed scale, its reel mode, its layout and letters);
  R-0066 (the exercise model library: the served points, moments and settings).
- **Realized by:** SPEC-0070 (to be written)
- **QA:** `qa` agent run scoped to this requirement

> **Accepted** (owner, 2026-12-04). Prompted by the owner's reaction to a
> scratch test reel («esta genial me encanta… podría ser nuestro filtro al
> cambiar de vista»). Nothing here is built; the test reel was drawn outside
> the crate.

## 1. Statement

The Estudio gets a fourth view beside Piel, Músculo and RayosX: **Análisis**.
Choosing it plays a scan in the style of a machine's targeting vision (a red
wash, scanlines, a scan line down the figure); when the change of view ends
the red leaves, and the figure stays in the Músculo layer's own look,
coloured by R-0069's rule, with the mechanics drawn on it in green, in the
manner of a terminal's green text: targeting brackets on the joints that
carry the colour, the vectors and the panel.

The display shows what the moment at a joint is made of, from served numbers
only:

- the external load's weight as an arrow along its line of action, `F = m·g`;
- at each coloured joint, the load's **lever arm**: the distance from the
  joint to that line, drawn and labelled in centimetres;
- per joint, the **total** moment the engine served beside the **load's
  share**, `F·d`; the difference is the body's own segments;
- per joint, the colour step the figure is lit at, as five swatches with the
  group's name;
- the legend: colour is the moment at its joint, on a stated scale, and is
  never muscle activation; every number's provenance.

Reel mode draws the same view, so a reel can be recorded in Análisis.

## 2. Rationale

- **The colour explains itself.** A lit glúteo says "the hip's moment is
  large"; the lever arm and the load's share show *why*: the bar's line falls
  far from the hip. That is the lesson @fisicobuenfisico teaches, on screen.
- **It is the app's signature view.** The owner wants it as the filter the app
  plays when the view changes (2026-12-04).
- **It is honest by construction.** Every drawn quantity is served or a stated
  combination of served quantities, labelled as such; the gap between the
  total and the load's share is named, not hidden.
- **The test reel worked.** A scratch render (2026-12-04, the squat at 100 kg
  on the standard body) showed the view reads at reel size: hip total 361 N·m
  of which the bar's share was 267 N·m at the bottom, knee 323 of 152.

## 3. Acceptance criteria

### The view

- **AC1. A fourth view.** `Análisis` is chosen like a layer, from the same
  control, and is part of the state (R-0069 AC1). The figure is drawn in the
  Músculo layer with R-0069's colour and scale (its AC13–AC16).
- **AC2. The scan.** Entering Análisis plays, over 0.8 s, a red wash behind
  the figure, scanlines over the frame and a scan line down the figure's
  region; then the red and the scanlines leave and the mechanics appear.
  Leaving Análisis plays nothing. The camera holds while the scan plays, as
  it holds while the skin opens (R-0069 AC7); there is no automatic turn.
  Frames are deterministic (R-0069 AC3).
- **AC3. The look after the scan.** The figure in the Músculo layer's own
  look (no wash, no scanlines); the vectors, lever arms, targeting brackets,
  panel and legend in green, in the mono face, with the frame's corner marks.
  Only solid palette tokens (R-0069 AC21): the scan's red is `red-hot`, the
  metrics' green `toy-verde` unless `designer` adds a token for it (OQ-3);
  read text at least 16 pt and labels at least 14.5 pt; read text meets WCAG
  AA contrast (4.5:1) on its background. No film's name, logo or character
  appears.

### The mechanics drawn

- **AC4. The load's vector.** When the served range has a load point (`bar`,
  or a grip holding a load) and the load's direction is known, an arrow from
  that point along the load's line of action, labelled `F = … N` (U+202F
  before the unit), and the line of action drawn across the figure. A free
  weight's direction is vertical; a cable's is the served cable direction
  *(OQ-5)*. With no load (a bodyweight squat) or no known direction, no
  vector, and the panel says why.
- **AC5. The lever arm.** For each joint whose group is coloured, the
  perpendicular distance from the joint's served point to the load's line of
  action, drawn as a segment from the joint to the line and labelled in cm.
- **AC6. Total and the load's share.** For each coloured joint the panel shows
  the served moment («momento total») and the load's share («solo la carga:
  F·d») in N·m, and says the difference is the body's own segments. Where
  `F·d` and `d` come from is OQ-1; the crate computes no physics (R-0069
  AC26) unless the owner's answer to OQ-1 says otherwise.
- **AC7. The step bars.** For each coloured joint, five swatches from
  `monito-musculo` to `monito-naranja`, lit up to the step the figure's group
  is lit at (R-0069 AC16), with the group's name; above the scale, all five
  and «fuera de escala».
- **AC8. The legend and provenance.** «color = momento en su articulación ·
  escala N N·m · no es activación» and «calculado con un modelo de cuerpos
  rígidos» (R-0069 AC17); «las dos piernas juntas» on leg joints (AC15).
- **AC9. Numbers only where the engine computed.** Every vector, distance and
  number is drawn at a served frame from that frame's numbers (R-0069 AC18).

### Modes

- **AC10. Reel.** Reel mode draws Análisis with the same geometry as the app
  above 1460 px (R-0069 AC22); a reel script can enter and leave it.
- **AC11. VS.** In VS each figure carries its own vectors and panel on the
  shared scale (R-0069 AC24). *(Follows R-0069's slice 69-i.)*
- **AC12. Physics, not clinic.** No safety, injury, diagnosis or
  prescription claims (R-0069 AC20); nothing reads as a muscle's force or
  activation.

## 4. Constraints & non-goals

- **Not new physics.** No ground reaction, joint reaction forces, muscle
  forces or activation; no dynamics (the model is quasi-static).
- **Not a design system change.** The view uses existing palette tokens; the
  rest of the Estudio keeps fbf's look.
- **Not before R-0069's layers.** It builds on R-0069's slices 69-e
  (colour), 69-f (letters, board) and 69-g1 (layer transitions).

## 5. Open questions

- **OQ-1. Who computes the load's share and lever arm?** (a) The library
  serves, per joint, the load's lever arm and share of the moment, with the
  load's line of action, beside the total: the crate stays physics-free
  (R-0069 AC26) and the numbers are the engine's. (b) The crate derives them
  from served points and settings (`F = m·g`, `d` from the served
  coordinates): no backend change, but a computation in the crate.
  *Proposal: (a), a small backend slice like R-0069's 69-a.*
  *Answered 2026-12-04 (owner): the proposal.*
- **OQ-2. The scan's duration and the camera.** The test reel used 2.6 s with
  a turn to profile. *Proposal: 0.8 s, camera held, no automatic turn; the
  reel script turns the camera when it wants.*
  *Answered 2026-12-04 (owner): the proposal, and the red is the scan's
  only: when the change of view ends the figure returns to the Músculo look
  and the metrics stay on screen in green (AC2, AC3).*
- **OQ-3. The look's ownership.** The red machine vision departs from fbf's
  navy toy palette. *Proposal: a `designer` review in rotorf-sico of the test
  reel's frames before SPEC-0070; tokens `red`, `red-hot`, `monito-blanco`.*
  *Answered 2026-12-04 (owner): the proposal; the metrics' green is
  `toy-verde` unless that review adds a green token.*
- **OQ-4. Scanlines in the app.** About 320 lines per frame. *Proposal: one
  path of many subpaths in the app and in reels alike (one primitive).*
  *Answered 2026-12-04 (owner): the proposal; scanlines show during the
  scan only (AC2).*
- **OQ-5. Non-vertical loads.** The pushdown's and the pulldown's cable pull
  along the cable. *Proposal: the library serves the cable's direction with
  its range; until then, those exercises show no vector and say so (AC4).*
  *Answered 2026-12-04 (owner): the proposal.*
- **OQ-6. The view's name.** «Análisis», or «Visión», «Fuerzas»?
  *Proposal: «Análisis».*
  *Answered 2026-12-04 (owner): the proposal.*
- **OQ-7. The board in Análisis.** Does the HUD panel replace R-0069's board
  rows in this view, or sit beside them? *Proposal: it replaces them in
  Análisis (same rows, the HUD's style and the two extra numbers).*
  *Answered 2026-12-04 (owner): the proposal.*

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | A new requirement, not an amendment of R-0069. | Owner, 2026-12-04 («dale» to the proposal): R-0069 is Accepted and large; this view depends on it and adds its own open questions. |
| 2026-12-04 | Accepted with every open question's proposal; the red is the scan's only, then the figure in the Músculo look and the metrics in green. | Owner, 2026-12-04: «acepto tus propuestas para R-0070, para el escaneo cuando termina de cambiar de toma que regrese al filtro sin rojo y digamos musculatura y se quedan las métricas en pantalla pero en verde matrix». |

## Changelog

- 2026-12-04 — created (Draft).
- 2026-12-04 — accepted (owner); AC2 and AC3 amended: the red only while the
  scan plays, the metrics in green after it.
