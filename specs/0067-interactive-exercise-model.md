# SPEC-0067 — The interactive exercise model

- **Status:** Draft
- **Realizes:** R-0067 (Accepted 2026-11-21)
- **Author:** Claude (main session), for owner review
- **Created:** 2026-11-30
- **Depends on:** SPEC-0066 (the library and `/exercise-models`, through
  66-c2), SPEC-0059 (the squat check: its screen, tokens, playback and
  caveats), SPEC-0061 §2.10 (the design tokens and faces)
- **Module(s):** `backend/crates/core/src/exercise/` and
  `backend/crates/api/src/exercise_models/` (slice 67-0: what the screen
  needs served); `mobile/lib/src/physics/model/` (new: the screen);
  `mobile/lib/src/physics/` and `mobile/lib/src/program/` (the entries)

## 1. Motivation

R-0066 serves every modelled exercise as data: what can be changed
(`GET /exercise-models/:id`) and the range of postures for a body and a set
of values (`POST /exercise-models/:id/range`). R-0067 turns that into a
screen the lifter plays with: a standard body by default, every control
built from the server's description, and the server recomputing on each
change. The app computes no posture and no moment (R-0067 AC13).

Three things the screen needs are not served yet. Slice 67-0 adds them
before any Flutter code, so that no number and no exercise-specific
knowledge is compiled into the app (R-0067 AC3, "every number on the screen
comes from the server"):

1. **How to draw an exercise.** A range's frames carry named points
   (`ankle`, `knee`, … for the squat; `shoulder`, `elbow`, …, `pulley` for
   the arm). Which points join, and which line is a cable, is the model's
   knowledge, not the app's.
2. **The standard bodies.** R-0067 OQ-1 fixed 1.75 m / 75 kg and 1.62 m /
   60 kg, and AC4 makes height and mass controls. Their values and the
   controls' ranges are numbers on the screen.
3. **Which control to move back** after a refusal (R-0067 AC8). The squat's
   typed reason names a limiting joint; mapping a joint to a control key is
   the model's knowledge.

## 2. Design

### 2.1 Slice 67-0 — what the screen needs served (backend)

**The figure, on the description.** `Description` gains
`figure: &'static [Link]`:

```rust
/// Two named frame points the app joins with a line.
pub struct Link {
    pub from: &'static str,
    pub to: &'static str,
    pub kind: LinkKind,
}

#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// A body segment.
    Segment,
    /// A cable, from its attachment to its pulley.
    Cable,
}
```

- The back squat: `ankle–knee`, `knee–hip`, `hip–shoulder` (segments).
- The curl: `shoulder–elbow`, `elbow–wrist`, `wrist–hand` (segments).
- The pushdown: the same, plus `hand–pulley` (cable).
- A frame point that no link names is drawn as a load marker: `bar` and
  `dumbbell` as a plate, `pulley` as a wheel. The marker's kind is the
  point's name. That name list is the one piece of drawing vocabulary the
  app holds, and an unknown name is drawn as a plain dot, never an error.
- A test holds every library description to it: every link's points
  appear in every frame the model returns.

**The standard bodies.** `GET /standard-bodies` (behind a session, as the
other routes) returns:

```json
{
  "bodies": [
    {"id": "standard_175", "name_es": "Cuerpo estándar 1.75 m", "name_en": "Standard body 1.75 m",
     "height_m": 1.75, "mass_kg": 75.0},
    {"id": "standard_162", "name_es": "Cuerpo estándar 1.62 m", "name_en": "Standard body 1.62 m",
     "height_m": 1.62, "mass_kg": 60.0}
  ],
  "height_m": {"unit": "m", "min": 1.40, "max": 2.10, "step": 0.01},
  "mass_kg":  {"unit": "kg", "min": 40.0, "max": 150.0, "step": 0.5}
}
```

- The bodies live in `core::exercise::STANDARD_BODIES`, the one home, with
  R-0067 OQ-1 as their source.
- The control ranges are a slider's: a subset of SPEC-0059's validation
  bounds (0.5–3.0 m, 20–500 kg), which still apply to the request.
  **Proposed values, for the owner (§5, OQ-C).**
- A profile outside the slider's range is sent as it is, and the slider
  shows it pinned at its end with the exact value beside it.
- The standard body's dorsiflexion is not repeated here: it is
  `dorsiflexion_deg.standard` on the description (SPEC-0066 §2.3.1).

**Which control to move back.** `End::Stopped` and `End::Rejected` gain
`move_back: Option<&'static str>`, a key of the exercise's description
(parameter or body measure):

- the squat, `DepthNotReachable { limiting: Ankle }` → `dorsiflexion_deg`;
- the squat, `DoesNotBalance` → `bar_kg` when a bar is loaded, else `None`;
- every other reason → `None`, and the screen shows the reason alone.
- A test holds every `move_back` the library can return to a key of its own
  description.

**The plan names the model.** `PlanExercise` (`core::plan`) gains
`model: Option<&'static str>`, the library id matched over every entry's
aliases (exact, after `lift_key`), whatever the entry's `in_plan_as`.
`physics` stays as it is (`"squat"`) for installed builds until
`/biomech/squat/range` and `in_plan_as` are removed together (R-0066 AC10).
An unknown `physics` token already reads *Pronto* on old builds
(`Lift.fromWire`), so the new field breaks nothing.

### 2.2 The client model (mobile, slice 67-a)

`lib/src/physics/model/`:

- **`data/exercise_models_api.dart`:** `list()`, `describe(id)`,
  `standardBodies()` and `range(id, ModelRequest)`. A `400` names its
  field, as `SquatCheckApi`.
- **`domain/model_description.dart`:**
  - the description parsed once: parameters as a sealed
    `NumberControl | ChoiceControl`, each with its group (`motion`,
    `machine`, `load`), plus the body measures, the pairs and the figure;
  - unknown fields are ignored, and an unknown group or kind drops that one
    control and keeps the screen.
- **`domain/model_range.dart`:**
  - the range: `End` as a sealed class (`Complete`,
    `Stopped(reached, reason, moveBack?)`, `Rejected(reason, moveBack?)`);
  - frames with points, angles and moments (joint, resisting, moment,
    uncertainty), plus settings, spreads, the used body and assumptions.
- **`domain/model_inputs.dart`:** the values on screen.
  - **Fields:** the chosen body (a standard id or *mine*), height, mass,
    the body measures the lifter set, and the parameter values.
  - **`toRequest()`:** every current value in one request (R-0067 AC6).
  - **Defaults from the description:** reset one control or a whole group
    (AC5).
  - **Pure.** Tested without a server.
- **`application/model_controller.dart`:** a Riverpod notifier per
  exercise id. The rules:
  - **Throttle (AC7):** at most one request per 150 ms while a control is
    dragged, leading and trailing, so the drag's final value is always
    sent. The interval is one constant, `recomputeInterval`.
  - **Stale answers dropped (AC6):** each request carries a sequence
    number, and an answer older than the newest one drawn is discarded.
    The last answer stays on screen while a request is in flight.
  - **Offline (AC9):** a connection failure keeps the last answer and sets
    `offline: true`. Nothing is computed locally, and the next change
    retries.
  - **A `400`** names the control and keeps the last good answer. It
    should not happen, because the controls are bounded by the same
    description.
- **My body (AC2):**
  - height and mass come from the profile (`height_cm / 100`, `weight_kg`);
  - the dorsiflexion is the session's from the squat check
    (`squatDorsiflexionProvider`), when the lifter typed one;
  - no limb length is stored yet (R-0058), so every length comes from the
    table and the screen says so from the range's `body[].source`;
  - with no profile, *Mi cuerpo* is disabled with a line saying why.

### 2.3 The screen (mobile, slices 67-b1 and 67-b2)

`ExerciseModelScreen(id)`, in SPEC-0061 §2.10's tokens and faces:

- **Header:** the exercise's name in the app's language, and the body in
  use: *Cuerpo estándar 1.75 m* or *Mi cuerpo*, always visible (AC1). A
  switch shows both standard bodies and *Mi cuerpo*.
- **Figure** (a generic `CustomPainter`):
  - the served links, segments in ink and cables dashed to their pulley;
  - load markers by point name;
  - the floor line when the frames reach `y = 0`;
  - the fit takes the bounding box of every frame's points over the whole
    range, so playback never rescales.
- **Playback:** play/pause and a scrubber over `progress`, interpolating
  between returned frames, display only (AC13), as SPEC-0059's playback
  does for the squat.
- **Controls (AC3, AC4):** built from the description and grouped as
  - ***Cuerpo:*** height, mass, then the description's body measures;
  - ***Movimiento***;
  - ***Máquina***, shown only when the description has machine
    parameters;
  - ***Carga***.

  The widgets:
  - a number control is a slider with its unit and value in the mono
    face, its range and step served;
  - a choice is a segmented control;
  - each control has a reset when it differs from its default, and each
    group a *Restablecer* (AC5);
  - an ordered pair keeps its low end below its high end by clamping the
    dragged end at the other's value, so the request never breaks a pair.
- **Readouts (AC10, OQ-2 of R-0067):** the frame's served angles as
  read-outs, never controls, then each joint's moment ± its uncertainty and
  its resisting group.
- **Moment bars:** one per reported joint, in the tension ramp; a negative
  moment draws left of zero in the neutral grey, as SPEC-0059 §2.4.
- **Live graph:** each joint's moment against `progress`, the current point
  moving. The squat check plots against bar height; the library has no bar
  for every exercise, so progress is the common axis.
- **What changed (AC11):** after a change, each joint's peak `|moment|`
  over the range beside its difference from the previous answer, in N·m
  and %. The difference is display arithmetic on two served numbers, not
  physics, and it holds until the next change.
- **Refusals (AC8):** a `Rejected` end replaces the figure with the
  server's typed reason (catalogue strings per reason, as SPEC-0059) and
  highlights the `move_back` control with "mueve esto de vuelta". A
  `Stopped` end draws its frames and says how far the motion got.
- **Offline (AC9):** a banner, *Sin conexión — mostrando el último
  resultado*, and the controls stay usable.
- **Caveats (AC12)**, always visible:
  - R-0059's caveats;
  - "el cuerpo estándar es un promedio de tabla, no tú", shown while a
    standard body is in use;
  - "la máquina es una geometría genérica", shown when the range states
    `GenericCableStation` (and, from 66-e, the guided machines' own
    assumption);
  - the served assumptions, each with its catalogue line;
  - an unknown assumption shows its wire name instead of breaking.
- **No injury or safety claim (AC15):** the word-list test over the
  catalogue entries the screen uses, as SPEC-0059's.
- **Nothing saved (AC14):** values live in the notifier for the session; the
  profile is never written.

### 2.4 The entries (slices 67-b1 and 67-c)

- **The models list (67-b1, proposed: §5 OQ-A).** A *Modelos* entry in the
  physics area lists `GET /exercise-models` (name, equipment, joints) and
  opens any exercise's screen, whether or not today's plan has it. This
  makes the curl and the pushdown reachable as soon as the screen exists.
- **From the squat check (67-c, R-0067 OQ-5).** The check gains *Jugar con
  el modelo*, opening the screen on `back_squat` with the check's
  dorsiflexion and load carried over. The check stays as it is.
- **From the day (67-c).** An exercise whose `model` is set and has no
  check of its own (the curl, the pushdown) opens the screen directly from
  its *Física* button. `model: null` reads *Pronto*, as today. The squat's
  button still opens its check (OQ-5).

### 2.5 Slicing

| Slice | Content | Stack | Lines (est.) |
|---|---|---|---|
| 67-0 | `figure` on the description, `GET /standard-bodies`, `move_back` on the end, `model` on plan exercises; their tests | backend | ~300 |
| 67-a | API client, the parsed description and range, `ModelInputs`, the controller (throttle, stale answers, offline, my body); tests | mobile | ~400 |
| 67-b1 | the screen: header and body switch, the generic figure, playback, the controls and resets; the *Modelos* list | mobile | ~400 |
| 67-b2 | readouts, moment bars, live graph, what changed, refusals, offline banner, caveats, the word-list test | mobile | ~400 |
| 67-c | *Jugar con el modelo* from the check; *Física* opens the screen for `model` entries; the qa agent's e2e | mobile | ~200 |

**The owner can try it from 67-b1:** the *Modelos* list opens the squat,
the curl and the pushdown on the standard body, with every control live, on
the simulator or a phone against the local stack. 67-b2 adds the numbers
beside the figure, and 67-c the entries from the day.

**Note on R-0067 OQ-3:** "checked on a mid-range Android". The 150 ms
interval is measured in 67-b1 on the owner's phone over mobile data, against
the deployed API, and the result is recorded here. A local release build
computed a 41-frame squat range in about 60 ms (measured during PM-22), so
the round trip should be dominated by the network.

## 3. Code outline

```rust
// core/src/exercise/description.rs — 67-0
pub struct Description {
    // … as today …
    /// How the app draws a frame: which named points join (R-0067 AC10).
    pub figure: &'static [Link],
}

// core/src/exercise/range.rs — 67-0
pub enum End {
    Complete,
    Stopped { reached: f64, reason: Reason, move_back: Option<&'static str> },
    Rejected { reason: Reason, move_back: Option<&'static str> },
}

// core/src/exercise/standard.rs — 67-0
pub const STANDARD_BODIES: [StandardBody; 2] = [ /* 1.75 m / 75 kg, 1.62 m / 60 kg */ ];

// core/src/plan … — 67-0
pub fn library_id_for(exercise: &str) -> Option<&'static str>;   // every entry's aliases
```

```dart
// mobile/lib/src/physics/model/application/model_controller.dart — 67-a
const recomputeInterval = Duration(milliseconds: 150);

class ModelController extends FamilyNotifier<ModelState, String> {
  void change(ModelInputs Function(ModelInputs) edit, {bool dragging = false});
  void reset({String? key, ControlGroup? group});
  void useBody(BodyChoice choice);   // standard_175 | standard_162 | mine
}

class ModelState {
  final ModelDescription? description;
  final ModelInputs inputs;
  final ModelRange? range;          // the newest answer drawn
  final ModelRange? previous;       // for "what changed"
  final bool inFlight;
  final bool offline;
}
```

## 4. Non-goals

- **Saving a variant** (R-0067 OQ-4, AC14).
- **Comparison with the lifter's video** (R-0065).
- **Setting a solved angle directly** (R-0067 OQ-2): solved angles are
  read-outs.
- **Measured limb lengths.** They wait for R-0058. *Mi cuerpo* uses the
  profile's height and mass, and the table.
- **A generic *La cuenta*** (§5 OQ-B).
- **Front view, 3D, or the Blender figure** (R-0068's question, not this
  spec's).

## 5. Open questions

- **OQ-A. The *Modelos* list.** R-0067 names the *Física* check as the
  entry (OQ-5). A list of every modelled exercise is a second entry, so the
  curl and the pushdown can be opened without being in today's plan.
  *Proposal:* yes, in 67-b1, as the way to try the screen first.
- **OQ-B. *La cuenta* on this screen.** R-0067 AC10 lists *La cuenta*
  among R-0059's parts. The squat's comes from the old endpoint's `hip`
  lever fields, which the library's range does not carry. *Proposal:* v1
  shows each joint's moment ± uncertainty and its resisting group, and
  amends AC10 to say so. The check (which keeps *La cuenta*) is one tap away
  for the squat. A generic *La cuenta* (each external load's force and its
  lever about each joint, served) is a later R-0066 addition.
- **OQ-C. The slider ranges for height and mass.** *Proposal:* 1.40–2.10 m
  in steps of 0.01, and 40–150 kg in steps of 0.5, served by
  `/standard-bodies`.

## 6. Acceptance criteria

- **67-0:**
  - every description's figure names points its frames carry, at every
    frame;
  - `/standard-bodies` serves both bodies and the two ranges (401 without a
    session);
  - every `move_back` the library returns is a key of its own description,
    tested on a stopped and a rejected squat;
  - `model` is `back_squat`, `dumbbell_curl` or `triceps_pushdown` for each
    entry's aliases and null otherwise, while `physics` is unchanged for
    the squat.
- **67-a (R-0067 AC6, AC7, AC9, AC2, AC16):**
  - a description and a range parse, including unknown fields and an
    unknown control kind;
  - `toRequest()` carries every value;
  - reset one control and one group;
  - a drag of 1 s at 60 Hz sends at most 8 requests, and the last value is
    sent on release (fake clock);
  - an answer older than the newest drawn is dropped;
  - a connection failure keeps the last answer and sets offline;
  - *Mi cuerpo* takes the profile's height and mass, and is disabled
    without a profile.
- **67-b1 (AC1, AC3, AC4, AC5, AC10):**
  - controls built from a served fixture: the three groups, *Máquina* only
    with machine parameters, the resets;
  - the header names the body in use;
  - a pair cannot be dragged past its other end;
  - the figure painter draws one line per link and a dashed line per cable,
    checked by geometry tests;
  - the list opens each served id.
- **67-b2 (AC8, AC9, AC11, AC12, AC15):**
  - a rejected fixture shows its reason, no figure, and the `move_back`
    control highlighted;
  - the offline banner appears and the last figure stays;
  - what changed shows N·m and % from two fixtures;
  - the caveats include the standard-body and generic-machine lines when
    their conditions hold;
  - the word-list test passes over every catalogue entry the screen uses.
- **67-c and the e2e (qa agent, R-0067 AC16):** open the pushdown from
  *Modelos*, move `pulley_height_m`, and see the elbow's moment change
  against the local stack.
- **Every slice:** `flutter analyze`, `dart format --set-exit-if-changed .`
  and `flutter test` green; for 67-0, the Rust gates.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-11-30 | The figure's links, the standard bodies and the control to move back are served (67-0), not compiled into the app. | R-0067 AC3 and §1: every number and every exercise-specific fact comes from the server. |
| 2026-11-30 | Plan exercises gain `model` (the library id); `physics` stays until the old endpoint is removed. | Non-breaking for installed builds (`Lift.fromWire` reads unknown tokens as *Pronto*). |
| 2026-11-30 | The live graph's axis is `progress`, not bar height. | Not every exercise has a bar; progress is every range's coordinate. |

## Changelog

- 2026-11-30 — created (Draft).
