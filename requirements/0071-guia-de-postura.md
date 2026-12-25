# R-0071 — A floor guide for the stance: where the heels go, and what the width changes

- **Status:** Draft
- **Milestone:** after the MVP (not in the squat-only Estudio MVP of
  2026-12-09); placed when the owner accepts it
- **Owner:** see [`project-specifics.md`](../project-specifics.md)
- **Created:** 2026-12-10
- **Depends on:** R-0045 (the lift model: its stance-width knob, SPEC-0045
  §2.6.2, slice B, not built); R-0066 (the exercise library, which would serve
  the width as a setting); R-0067 (the lifter's own measurements); R-0069 (the
  Estudio, which draws the figure and would draw the floor)
- **Realized by:** — (no spec until Accepted)
- **QA:** `qa` agent run scoped to this requirement

> **Draft.** The owner's idea (2026-12-10). In the gym he sets a repeatable
> stance with the floor's lines: it is vector geometry. Nothing here is built.

## 1. Statement

Under the Estudio's figure, the app draws the floor as a grid and marks a
stance on it: where each heel goes and each foot's toe angle, as coordinates
the lifter can find again on a gym floor. The lifter picks the grid's unit:

- their foot length;
- their hip breadth;
- or a tile or mat they measured.

The app shows how the hip and knee moments the model computes change with the
stance's width, as far as the model computes them, and says where it stops
(§4).

The point is **repeatability**. The same foot coordinates give the same
levers, so sets done in that stance can be compared. The guide describes a
stance; it never calls one correct, safe or better.

## 2. Rationale

A lifter who sets their feet by eye lands a few cm off from set to set, and
every lever the model computes moves with them. Floor lines are a ruler
already in the gym. Expressing the stance in that ruler, or in the lifter's
own body units where the floor has none, turns "about shoulder width" into
coordinates. It also shows, with the model's numbers and their limits, what
widening the stance does to the moments the colour already shows (R-0069).

## 3. What the model computes today (checked 2026-12-10)

This bounds every acceptance criterion below.

- **The model is sagittal only.** `fitai-core`'s biomechanics takes "joint
  positions in metres, sagittal plane" (`biomech/mod.rs`; SPEC-0045 §2.1).
  Every moment is a lever in that plane.
- **Stance width is specified, not built.**
  - SPEC-0045 §2.6.2 defines a stance-width knob for slice B. Only slice A
    and slice B1 are merged (#142, #145), and the exercise library serves no
    width.
  - The knob acts through the femur's sagittal projection,
    `femur × cos α` with `α = asin((stance − hip_breadth) / 2 / femur)`.
  - Its range is 1.0–2.2 × hip breadth, a stated convention.
  - It carries two stated limits:
    - The knee tracks over the foot (`Assumption::KneesTrackFeet`).
    - The abducted femur's **frontal-plane hip moment is not computed**. So
      "wider stance, lower hip moment" is a statement about the sagittal
      projection only.
- **Toe angle is not representable.** SPEC-0045 §2.6.2 lists foot rotation as
  "none representable": it acts in the frontal and transverse planes, which a
  sagittal model cannot see. No number may change with it (R-0045's rule
  against fabrication).
- **The figure is sagittal too.** motoreel-humano's `PoseSagital` places both
  legs in one plane at the model's own hip width. A wide or turned-out stance
  cannot be drawn on the figure without a new motoreel pose, like the one-arm
  pose R-0069 needed (69-0b).
- **The body units are table values today.**
  - Foot length is 0.152 H and hip breadth 0.191 H (Winter 2009, in
    `biomech/anthro.rs`).
  - Neither is a measure the lifter can enter (`BODY_MEASURES` holds thigh,
    shank, trunk, upper arm, forearm and dorsiflexion).

## 4. Acceptance criteria (proposed)

- **AC1. The floor grid.**
  - Under the figure, on the Estudio's floor plane, a grid in the unit the
    lifter picked: foot lengths, hip breadths, or a measured tile size in cm.
  - Its origin is the mid-foot line, the model's own origin.
  - The unit is named on screen, with its source: «medido» or «de tabla».
- **AC2. The stance as coordinates.**
  - Each heel's position and each foot's toe angle, drawn on the grid and
    written as numbers in the chosen unit.
  - For example, «talón a 1.5 baldosas del centro · punta 15°».
  - The same stance converts exactly between the three units, to display
    rounding.
- **AC3. The width's effect, as the model computes it.**
  - Changing the width recomputes the hip and knee moments on the server
    (thin client), through the library's setting.
  - The screen says the numbers are the sagittal projection, that the knees
    are assumed to track the feet, and that the frontal-plane hip moment is
    not computed.
  - A width outside the model's range is refused as R-0069 AC12 refuses a
    length, never extrapolated.
- **AC4. The toe angle is a coordinate only.**
  - The toe angle is recorded and drawn for repeatability.
  - No number on screen changes with it, and the screen says so.
- **AC5. Physics, not clinic.**
  - No stance is called «correcta», «segura», «ideal», «recomendada» or
    «óptima».
  - No risk words appear: R-0069 AC20's list applies.
- **AC6. Repeatable.** A stance saved once draws the same coordinates on any
  later visit and in any unit.

## 5. Constraints & non-goals

- The intelligence stays on the server. Every moment comes from `fitai-core`,
  and the device draws only (ADR 0003).
- No frontal-plane model in this requirement (see OQ-2).
- No foot detection from video or photos, and no floor or tile detection from
  the camera.
- No coaching: the guide never suggests a stance.
- Not part of the MVP.

## 6. Open questions

- **OQ-1. What "width" measures.** Heel to heel, ankle centre to ankle centre,
  or inside edges? SPEC-0045's knob is a stance distance against hip breadth.
  The guide's mark has to match it, or say how it converts.
- **OQ-2. The frontal plane.**
  - (a) Ship the sagittal projection with its limits stated on screen.
  - (b) First add a frontal-plane hip and knee model.
  - Proposed: (a). Option (b) is its own requirement in R-0045's line.
- **OQ-3. The body units.**
  - Should foot length and hip breadth become measures the lifter can enter
    (in `BODY_MEASURES`, through R-0058's guided measuring)?
  - Or should the guide use the table values, stated as such?
- **OQ-4. The tile.**
  - The lifter enters the tile's or mat's side in cm.
  - Gym tiles vary (50 cm and 100 cm rubber mats, 60 cm ceramic). Is one
    size per lifter enough, or one per gym?
- **OQ-5. Where the stance is entered and kept.**
  - On the grid by dragging the heels, or in number fields?
  - Is it stored with the lifter's profile, or with each logged set? Per set
    ties it to R-0068 (saving) and the workout log.
- **OQ-6. Drawing the stance on the figure.**
  - The legs are sagittal, so a wide or turned-out stance needs a motoreel
    pose with hip abduction and foot rotation: a motoreel requirement first,
    like 69-0b.
  - Until then, the guide could draw the floor marks beside an unchanged
    figure.
- **OQ-7. Which exercises.** The squat first (the knob is the squat's), then
  the deadlift and other standing lifts as the library serves a width for
  them?
- **OQ-8. Where it shows.**
  - In the Estudio under the figure, as the owner describes?
  - In the Análisis view (R-0070)?
  - Or both?

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-10 | Recorded as a Draft, after the MVP. The framing is repeatability and physics, never a "correct" or "safe" stance. Body units are offered beside a measured tile, because gym tiles and mats vary. | The owner's idea and notes (2026-12-10), relayed by the orchestrating session. §3 records what the model computes today, as the owner asked. |

## Changelog

- 2026-12-10 — created (Draft).
