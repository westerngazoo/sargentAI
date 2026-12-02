# SPEC-0067 — The interactive exercise model

- **Status:** Draft, revision 3 (architect review §9 and re-review applied;
  architect: no further review needed; owner decisions pending in §5)
- **Realizes:** R-0067 (Accepted 2026-11-21)
- **Author:** Claude (main session), for owner review
- **Created:** 2026-11-30
- **Depends on:** SPEC-0066 (the library and `/exercise-models`, through
  66-c2), SPEC-0059 (the squat check), SPEC-0061 §2.10 (the design tokens
  and faces), R-0061 AC7–AC9 (amended by §5 OQ-D)
- **Module(s):** `backend/crates/core/src/exercise/` and
  `backend/crates/api/src/exercise_models/` (67-0: what the screen needs
  served); `mobile/lib/src/physics/model/` (new: the screen);
  `mobile/lib/src/home/` and `mobile/lib/src/program/` (the entries)

## 1. Motivation

R-0066 serves every modelled exercise as data: what can be changed
(`GET /exercise-models/:id`) and the range of postures for a body and a set
of values (`POST /exercise-models/:id/range`). R-0067 turns that into a
screen the lifter plays with. It opens on a standard body, builds every
control from the server's description, and recomputes on the server after
each change. The app computes no posture and no moment (R-0067 AC13).

Four things the screen needs are not served yet. Slice 67-0 adds them
before any Flutter code, so that no number and no exercise-specific word is
compiled into the app (R-0067 AC3, "every number on the screen comes from
the server"), and so that 66-d and 66-e reach the screen with no app release:

1. **What each control and read-out is called.** Today a parameter, a body
   measure, a choice option and an angle carry only a key
   (`pulley_height_m`, `knee_flexion`). Labels compiled into the app would be
   exercise-specific knowledge.
2. **How to draw an exercise:** which named points join, which line is a
   cable, which point is a weight or a pulley, and whether `y = 0` is the
   floor.
3. **The standard bodies** (R-0067 OQ-1: 1.75 m / 75 kg and 1.62 m / 60 kg)
   and the height and mass controls' ranges.
4. **Which control limits a refusal** (R-0067 AC8), when the model can name
   one.

Closed physics vocabularies stay catalogue entries in the app: joints,
resisting groups, end kinds, reasons, assumptions and units. Each falls back
to its wire name when the app does not know it (§2.2).

## 2. Design

### 2.1 Slice 67-0 — what the screen needs served (backend)

**Names.**
- `Parameter`, `BodyMeasure` and each choice option gain `name_es` and
  `name_en`.
- A choice's options become `&'static [ChoiceOption { key, name_es, name_en }]`.
  Validation compares `key`.
- The wire changes for 66-c2's `hands`, which no client reads yet.
- `Description` gains `angles: &'static [AngleName { name, name_es, name_en }]`,
  the read-outs its frames carry, all in degrees.

**The figure.** `Description` gains `figure: Figure`:

```rust
pub struct Figure {
    /// Pairs of named frame points the app joins with a line.
    pub links: &'static [Link],
    /// Frame points drawn as a weight or a pulley, fixed-size (a generic
    /// screen cannot know which setting is the plate's mass).
    pub markers: &'static [Marker],
    /// Whether `y = 0` in the frames is the floor, drawn as a line.
    pub floor: bool,
}
pub struct Link { pub from: &'static str, pub to: &'static str, pub kind: LinkKind }
#[serde(rename_all = "snake_case")]
pub enum LinkKind { Segment, Cable }
pub struct Marker { pub point: &'static str, pub kind: MarkerKind }
#[serde(rename_all = "snake_case")]
pub enum MarkerKind { Weight, Pulley }
```

The three exercises:

| Exercise | Links | Markers | `floor` |
|---|---|---|---|
| Back squat | segments `ankle–knee`, `knee–hip`, `hip–shoulder` | `bar` (weight, only in frames that carry it) | true |
| Dumbbell curl | segments `shoulder–elbow`, `elbow–wrist`, `wrist–hand` | `dumbbell` (weight) | false |
| Triceps pushdown | the same segments, cable `hand–pulley` | `pulley` (pulley) | false |

The curl and the pushdown have no floor because only the arm is drawn. A
marker whose point is missing from a frame is not drawn in that frame (the
squat's `bar` without a load).

**The standard bodies.** `GET /standard-bodies` (behind a session) returns:

```json
{
  "bodies": [
    {"id": "standard_175", "name_es": "Cuerpo estándar 1.75 m", "name_en": "Standard body 1.75 m",
     "height_m": 1.75, "mass_kg": 75.0},
    {"id": "standard_162", "name_es": "Cuerpo estándar 1.62 m", "name_en": "Standard body 1.62 m",
     "height_m": 1.62, "mass_kg": 60.0}
  ],
  "height_m": {"name_es": "Estatura", "name_en": "Height", "unit": "m",
               "min": 1.40, "max": 2.10, "step": 0.01},
  "mass_kg":  {"name_es": "Masa", "name_en": "Mass", "unit": "kg",
               "min": 40.0, "max": 150.0, "step": 0.5}
}
```

- The bodies and the two ranges live in `core::exercise::standard`, with
  R-0067 OQ-1 as the bodies' source.
- **The range policy (one for every control):** a control's range is the one
  served for it.
  - For a parameter or a body measure, that is its validation range.
  - Height and mass are not parameters. Their validation range (SPEC-0059:
    0.5–3.0 m, 20–500 kg) comes from the profile and is no use as a slider,
    so their control ranges are served separately here (§5 OQ-C).
  - A profile value outside the slider's range is sent as it is. The slider
    sits at its end with the exact value beside it.
- The standard body's dorsiflexion is `dorsiflexion_deg.standard` on the
  description (SPEC-0066 §2.3.1).

**Which control limits a refusal.** `End::Stopped` and `End::Rejected` gain
`limiting_control: Option<&'static str>`, a key of the exercise's
description. It is named apart from the squat reason's own `limiting` (a
joint, `"ankle"`) so a client cannot read the wrong one.

- **One case:** the squat's `DepthNotReachable { limiting: Ankle }` →
  `dorsiflexion_deg`. The reason carries the needed and available degrees,
  which give the direction.
- **Every other reason → `None`.** The squat's `DoesNotBalance` has three
  causes the wire cannot tell apart (no window, more than 90° of ankle
  needed, too much dorsiflexion: SPEC-0045 §2.6.1). Naming a control there
  would be a guess. R-0067 AC8 is amended to "and, when the model can name
  one, which control limits it" (§5 OQ-E).
- **Well-formedness:** a test holds every `limiting_control` to a key of
  its own description. Parameter keys and body-measure keys are disjoint.

**The squat's arms, stated.** The squat check's caveat about where the arms
go (R-0059 AC5) is computed in the app today. Here every caveat comes from
served data (§2.3). The `back_squat` adapter therefore adds
`Assumption::ArmsByConvention` to its range (not core `squat_range`, so the
old endpoint's lines do not change).

**The plan names the model.**
- `PlanExercise` gains `model: Option<&'static str>`. It is
  `exercise::model_id_for(name)` in `exercise/plan.rs`, beside `model_for`:
  the library id matched over every entry's aliases, exact after `lift_key`.
- `physics` stays as it is (`"squat"`). Installed builds read only `name`
  and `physics` (`PlanExercise.fromJson`), so `model` breaks nothing.
- The pushdown is two-handed by default (66-c2, owner), so a plan's
  "Triceps Pushdown" with its stack weight reads correctly per arm.

**The old endpoint stays.** The check keeps `/biomech/squat/range` (R-0067
OQ-5), and installed builds call it. Its removal, with `in_plan_as`,
`physics`, and moving `height`, `mass` and `frame_count` out of
`api::biomech::request`, waits for a generic *La cuenta* (§5 OQ-B). At that
point the check can move onto the library endpoint (R-0066 AC10). SPEC-0066
§2.4, OQ-B and its 66-b2b entry are amended to say so.

### 2.2 The client model (mobile, slices 67-a1 and 67-a2)

`lib/src/physics/model/`:

**Data and parsing (67-a1).**
- `data/exercise_models_api.dart`: `list()`, `describe(id)`,
  `standardBodies()` and `range(id, ModelRequest)`, mapping errors to
  `ApiException` as `SquatCheckApi` does.
- `domain/model_description.dart`: the description, parsed once.
  - Parameters are a sealed `NumberControl | ChoiceControl`, each with its
    names, group, range, step and default.
  - Also parsed: the body measures, pairs, angle names and figure.
- `domain/model_range.dart`: the range.
  - `End` is a sealed `Complete | Stopped(reached, reason, limitingControl?) |
    Rejected(reason, limitingControl?) | UnknownEnd(kind)`.
  - Frames carry named points, angles and moments (`joint`, `resisting`,
    `moment`, `uncertainty`, kept as wire strings with a catalogue lookup).
  - Also parsed: settings, spreads, the used body (`key`, `value`, `source`)
    and the assumptions.
- **Forward compatibility (66-d and 66-e must not need an app release):**
  - unknown fields are ignored;
  - an unknown `joint`, `resisting`, `Reason.source` or assumption shows its
    wire name;
  - an unknown `End.kind` shows the frames, if any, and its wire name;
  - an unknown `LinkKind` is drawn as a segment, an unknown `MarkerKind` as
    a dot;
  - an unknown control kind or group drops that control, and the screen
    keeps the rest;
  - a parameter whose `default` is null, shown or dropped, makes the whole
    model unavailable ("necesita una versión más nueva de la app"), and no
    request is sent. The server requires that value, and starting it at
    `min` would invent an uncited default.
  - The squat check's `Joint.fromWire` throws on unknown tokens and is not
    reused.

**Inputs (67-a1).** `domain/model_inputs.dart` is pure.
- **State:**
  - the body choice (`standard_175`, `standard_162` or `mine`);
  - height and mass;
  - `measures`, the body measures the lifter set (only keys the description
    lists);
  - `values`, the parameters.
- **`toRequest()`** carries every current value (R-0067 AC6), the
  description's keys only:
  - height and mass;
  - every set parameter;
  - in `body`, only the measures the lifter set. A length the lifter did
    not set is never sent, so it stays `table` and the screen can say so
    (AC2).
  - `dorsiflexion_deg` is sent only when the description lists it (a curl
    rejects it, SPEC-0066 §2.3.1).
- **The *Cuerpo* controls:**
  - A length has no default: the table scales it from height. Its slider
    shows the last answer's `body[].value` with its source (*tabla* or
    *medido*). Before the first answer it shows a placeholder. While unset,
    it follows height.
  - Moving it sets the measure. Its reset removes the key, back to `table`.
  - Dorsiflexion's default is its served `standard`.
- **Opening (`open(entry)`, the reading of AC1):**
  - From *Modelos* or Física, the screen resumes this exercise's session
    state when there is one, and otherwise starts on the first standard
    body (`standard_175`) with every default. A fresh open is always the
    standard body, and a resumed one says which body it is in the header.
  - From the squat check (§5 OQ-F), the entry overwrites the state with the
    body OQ-F chooses and the check's load as `bar_kg`.
  - That entry, in the squat check's own code, is the one place that knows
    `back_squat` and `bar_kg`: the one exercise-specific bridge, named
    here.
- **Body choice.** `useBody(choice)` sets height, mass and (for *mine*) the
  session dorsiflexion. It clears `measures`, because a measure set on one
  body is not the other body's. The motion, machine and load values are
  kept.
- ***modificado*** is derived: it is shown while any *Cuerpo* input differs
  from the chosen body's base (its height, mass and, for *mine*, the session
  dorsiflexion; no set measure). A reset that restores the base clears it.
  The header keeps the body's name and adds *modificado* (AC1), for any
  body. While a standard body is modified, the standard-body caveat stays,
  and the table line from `body[].source` names which lengths are still
  the table's. No other caveat line changes.
- **Resets (AC5):**
  - a control's reset restores its default (*Cuerpo*: the chosen body's
    value, or unset for a length);
  - a group's reset restores every control in the group;
  - resetting one end of an ordered pair resets both ends, so the pair
    stays valid.
- **Ordered pairs** (validation is strict `low < high`): a dragged end is
  clamped one `step` short of the other end's value.
- **Groups:** the client's `ControlGroup` is `body | motion | machine |
  load`. `body` is the client's own group, since the server's `Group` has
  no body.

**The controller (67-a2).** `application/model_controller.dart` is a
Riverpod family notifier per exercise id. It is invalidated when the
session changes, so one user's *Mi cuerpo* never reaches the next.

- **Throttle (AC7):** a pure `Throttle` with an injected clock and timer
  (no new dependency).
  - At most one request per `recomputeInterval` (150 ms) while dragging.
  - The first change sends at once (leading).
  - The latest value is sent when the interval ends (trailing).
  - On release, the final value is sent at once, cancelling a pending
    trailing send.
- **Sequencing (AC6):**
  - every request carries an increasing `seq`;
  - an answer is drawn only if its `seq` is greater than the drawn one's,
    so intermediate answers still draw during a drag;
  - the last answer stays on screen while any request is outstanding
    (`inFlight`).
- **Failures:**
  - a transport failure (`ApiErrorKind.transport`, timeouts included) whose
    `seq` is newer than the drawn answer's sets `offline` and keeps the
    last answer (AC9);
  - a stale failure is ignored;
  - a success clears `offline`;
  - nothing is computed locally, and the next change retries.
- **Other errors:**
  - a `400` names the control and keeps the last answer. It should not
    happen: the controls are bounded by the same description.
  - a `404` means "este modelo ya no está disponible", with a way back.
  - a `500` means "el modelo no pudo calcular esta combinación", keeping
    the last answer.
- **Opening offline** with no answer yet shows the offline state and a
  retry button, with no figure.
- **My body (AC2):**
  - height and mass come from the profile (`height_cm / 100`, `weight_kg`);
  - dorsiflexion comes from the session's squat check
    (`squatDorsiflexionProvider`), when typed and listed by the
    description;
  - no limb length is stored yet (R-0058), so every length is `table`, and
    the screen says so from `body[].source`;
  - with no profile, *Mi cuerpo* is disabled with a line saying why.
- **State:**

```dart
class ModelState {
  final ModelDescription? description;
  final ModelInputs inputs;
  final ModelRange? range;      // the newest answer drawn
  final ModelRange? baseline;   // the answer to the previous gesture's last request
  final bool inFlight;
  final bool offline;
}
```

### 2.3 The screen (mobile, slices 67-b1a, 67-b1b and 67-b2)

`ExerciseModelScreen(id)`, in SPEC-0061 §2.10's tokens and faces.

**Reuse.**
- The squat check's widgets are typed on the squat's `RangeFrame` and
  `Posture` (`playbackAt`, `maxAbsMoment`, `GraphScale`, `caveatLines`).
  `momentBar` has a rule this screen cannot use (below).
- The screen therefore has its own generic versions in `model/`: playback
  over named points, the moment scale, the graph scale and the caveats.
- Each carries a comment naming its squat-check twin. The duplication ends
  when the check moves onto the library endpoint (§2.1, "The old endpoint
  stays").
- The tokens, faces and tension ramp are shared.

**Header (67-b1a).**
- The exercise's name in the app's language.
- The body in use, always visible (AC1): *Cuerpo estándar 1.75 m*, *Cuerpo
  estándar 1.62 m* or *Mi cuerpo*, with *modificado* when a *Cuerpo* value
  was changed.
- A switch offers the three choices.

**Figure (67-b1a).** A generic `CustomPainter`:
- the served links: segments in ink, cables dashed;
- markers, fixed-size;
- the floor line when `floor`.
- **Scale:** fixed once per screen at the first answer, with headroom for
  the tallest body. The box is scaled about its anchor (the floor when
  `floor`, else the tree's root point) by `height_m.max / current height`,
  using the served height range. So a body made taller draws taller, and the
  two standard bodies draw at their true difference ("and if…?"). A body
  switch does not reset it. It grows only when a frame leaves the box, which
  only machine points such as a high pulley can do. A rescale is harmless
  there.

**Playback (67-b1a).** Play/pause and a scrubber over `progress`,
interpolating between returned frames, display only (AC13).

**The *Modelos* list (67-b1a, §5 OQ-A, OQ-D).** It lists
`GET /exercise-models` (name, equipment, joints) and opens any exercise's
screen.

**Controls (67-b1b, AC3, AC4, AC5).** They are built from the description
and the standard bodies, labelled by the served names, and grouped as:
- ***Cuerpo:*** height, mass, then the description's body measures;
- ***Movimiento***;
- ***Máquina***, only when the description has machine parameters;
- ***Carga***.

Widgets:
- a number control is a slider with its unit and value in the mono face;
- a choice is a segmented control.

Resets and pairs work as §2.2 states.

**Readouts (67-b2, AC10, R-0067 OQ-2):**
- the frame's angles, by their served names, as read-outs, never controls;
- each joint's moment ± its uncertainty;
- each joint's resisting group, by its catalogue name.

**Moment bars (67-b2).** One per reported joint.
- **Heat:** by `|moment|` in the tension ramp. Under SPEC-0066's sign rule a
  negative moment means the flexors resist: the curl's elbow is negative and
  working, so it must heat.
- **Side:** by sign.
- **Label:** the resisting group.
- This is a new widget. The squat check's `momentBar` (no heat for a
  negative moment, R-0059 AC4's older reading) is not reused.

**Live graph (67-b2).** Each joint's moment against `progress`, with the
current point moving. Progress is every range's coordinate; not every
exercise has a bar.

**What changed (67-b2, AC11).**
- **The baseline** is the answer to the previous gesture's last request: a
  drag, a tap, a reset or a body switch. If a new gesture starts before that
  answer arrives, the baseline is set when it arrives, so "what changed"
  never spans two gestures.
- **What is shown:** each joint's peak `|moment|` over the range, with its
  difference from the baseline in N·m and %.
- **When it is shown:** only between two `Complete` answers (a stopped
  prefix spans a different range). The % is omitted when the baseline's
  peak is under 0.5 N·m.
- It is display arithmetic on served numbers, and it holds until the next
  gesture.

**Refusals (67-b2, AC8).**
- A `Rejected` end replaces the figure with the server's typed reason
  (catalogue strings per reason, as SPEC-0059).
- A `Stopped` end draws its frames and says how far the motion got, in
  progress (%). The generic line has no load phrase: SPEC-0059's "sin carga
  / con 80 kg" needs to know which setting is the bar, which a generic
  screen does not.
- In both, a served `limiting_control` highlights that control with "esto te
  limita" and the reason's needed and available degrees. "Mueve esto de
  vuelta" would mislead when the lifter moved something else.

**Offline (67-b2, AC9).** A banner, *Sin conexión — mostrando el último
resultado*. The controls stay usable.

**Caveats (67-b2, AC12).** Always visible, and only from served data, never
keyed on the exercise id:
- the table line from `body[].source`;
- the standard-body line ("el cuerpo estándar es un promedio de tabla, no
  tú") while a standard body is in use;
- one catalogue line per served assumption, among them
  `joints_advance_together` (the squat's leg convention),
  `arms_by_convention`, `generic_cable_station` ("la máquina es una
  geometría genérica") and `fixed_root`;
- an unknown assumption by its wire name.

**No injury or safety claim (AC15).** The word-list test runs over every
catalogue entry the screen uses, as SPEC-0059's.

**Nothing saved (AC14).** Values live in the notifier for the session; the
profile is never written.

### 2.4 The entries (slices 67-b1a and 67-c)

Placement follows R-0061's one-screen rules, amended (§5 OQ-D):

- **The model screen is a panel** over the main screen, under R-0061 AC1's
  closing rules, like Program or Measurements. Its controls are too many
  for the day region.
  - It opens with `scrolls: false` (`showPanel`).
  - The figure, playback and moment bars are pinned at the top, and only
    the controls scroll beneath them, so the figure stays in view while a
    slider moves.
  - A highlighted `limiting_control` is scrolled into view.
- ***Modelos* (67-b1a):** an entry in the profile menu (R-0061 AC8's panel
  list gains it). It opens a `PanelFlow`: the list page, then the model
  page, as Programa does, not a panel over a panel. Closing or tapping
  outside pops the whole flow back to the main screen (R-0061 AC1).
- ***Jugar con el modelo* (67-c):** a control in the squat check (R-0061
  AC7's check controls gain it). It opens the model panel on `back_squat`,
  with the body chosen per §5 OQ-F.
- **Física (67-c)**, as a rule:
  - an exercise with `physics` opens its check inside the day, as today;
  - otherwise one with `model` opens the model panel (R-0061 AC9 gains it);
  - otherwise it reads *Pronto*.
  - `MainScreen.didUpdateWidget` compares `model` as well as `physics`.
- The exact-controls test (`mobile/test/home/main_screen_test.dart`) is
  updated in the slice that adds each control.

### 2.5 Slicing

The estimates include tests. 66-c ran at about 1 280 lines against ~350,
because its estimate excluded tests.

| Slice | Content | Stack | Lines (est., with tests) |
|---|---|---|---|
| 67-0a | names on parameters, measures, options and angles; the figure (links, markers, floor); their well-formedness tests | backend | ~400 |
| 67-0b | `/standard-bodies`; `limiting_control` on the end; `ArmsByConvention`; `model` on plan exercises; SPEC-0066 amendments | backend | ~350 |
| 67-a1 | API client, parsed description and range with every fallback, `ModelInputs`; tests | mobile | ~500 |
| 67-a2 | `Throttle`, the controller (sequencing, failures, my body, session); tests | mobile | ~450 |
| 67-b1a | the panel shell, header and body switch, generic figure, playback, *Modelos* list and menu entry | mobile | ~500 |
| 67-b1b | controls, groups, resets and pairs | mobile | ~450 |
| 67-b2 | readouts, moment bars, live graph, what changed, refusals, offline, caveats, word-list test | mobile | ~550 |
| 67-c | *Jugar con el modelo*; Física for `model` entries; the e2e | both | ~300 |

**Order:** 67-0a and 67-0b branch from main after 66-c2 (PR #200) merges.
67-0a changes `hands`' options to `ChoiceOption`, and 67-0b's `model` field
emits `triceps_pushdown`, which needs `hands`.

**The owner can try it from 67-b1a:** the *Modelos* list opens the squat,
the curl and the pushdown on the standard body, with the figure and playback
live, on the simulator or a phone against the local stack. The controls
arrive in 67-b1b, the numbers in 67-b2.

**R-0067 OQ-3 ("checked on a mid-range Android"), measured in 67-b1b:**
- the round-trip time and the response size of a 41-frame range, on the
  owner's phone over mobile data, against the deployed API;
- **pass:** median round trip ≤ 400 ms and response ≤ 150 KB (the arm
  repeats its assumptions in every frame);
- otherwise the interval or the payload is discussed with the architect, and
  no client-side model is added (R-0067 §4);
- the result is recorded here.

## 3. Code outline

```rust
// core/src/exercise/description.rs — 67-0a
pub struct Parameter { pub key: &'static str, pub name_es: &'static str, pub name_en: &'static str,
                       pub group: Group, pub kind: ParameterKind }
pub struct Description { /* … */ pub angles: &'static [AngleName], pub figure: Figure }

// core/src/exercise/range.rs — 67-0b
pub enum End {
    Complete,
    Stopped { reached: f64, reason: Reason, limiting_control: Option<&'static str> },
    Rejected { reason: Reason, limiting_control: Option<&'static str> },
}

// core/src/exercise/standard.rs — 67-0b
pub const STANDARD_BODIES: [StandardBody; 2] = [ /* 1.75 m / 75 kg, 1.62 m / 60 kg */ ];
pub const HEIGHT_CONTROL: ControlRange = ControlRange { unit: "m", min: 1.40, max: 2.10, step: 0.01 };
pub const MASS_CONTROL: ControlRange = ControlRange { unit: "kg", min: 40.0, max: 150.0, step: 0.5 };

// core/src/exercise/plan.rs — 67-0b
pub fn model_id_for(exercise: &str) -> Option<&'static str>;   // every entry's aliases
```

```dart
// mobile/lib/src/physics/model/application/throttle.dart — 67-a2
class Throttle {
  Throttle(this.interval, {required this.now, required this.schedule});
  void push(void Function() send);   // leading, then trailing within [interval]
  void flush(void Function() send);  // on release: send now, cancel the trailing one
}

// mobile/lib/src/physics/model/application/model_controller.dart — 67-a2
const recomputeInterval = Duration(milliseconds: 150);

class ModelController extends FamilyNotifier<ModelState, String> {
  void open(ModelEntry entry);       // fromList | fromDay | fromCheck(bodyChoice, barKg)
  void change(ModelInputs Function(ModelInputs) edit, {bool dragging = false});
  void release();
  void reset({String? key, ControlGroup? group});
  void useBody(BodyChoice choice);   // standard_175 | standard_162 | mine
}
```

## 4. Non-goals

- **Saving a variant** (R-0067 OQ-4, AC14).
- **Comparison with the lifter's video** (R-0065).
- **Setting a solved angle directly** (R-0067 OQ-2): solved angles are
  read-outs.
- **Measured limb lengths:** they wait for R-0058. *Mi cuerpo* uses the
  profile's height and mass, and the table.
- **A generic *La cuenta*** (§5 OQ-B), and with it moving the check onto
  the library endpoint and retiring `/biomech/squat/range`.
- **Drawing a rail or a lever (R-0067 AC10)** arrives with 66-d and 66-e.
  Until then an unknown link kind draws as a segment.
- **Front view, 3D, or the Blender figure** (R-0068's question).

## 5. Open questions (owner)

- **OQ-A. The *Modelos* list.** R-0067 names the *Física* check as the
  entry (OQ-5). A list of every modelled exercise is a second, user-visible
  entry.
  - Without it the curl cannot be reached at all: no archetype day names it
    by an alias ("Incline Dumbbell Curl" is another exercise).
  - *Proposal:* yes, recorded as an R-0067 decision, placed per OQ-D.
- **OQ-B. *La cuenta* on this screen.** R-0067 AC10 lists it among R-0059's
  parts. The squat's comes from the old endpoint's `hip` lever fields, which
  the library's range does not carry.
  - *Proposal:* v1 shows each joint's moment ± uncertainty and its resisting
    group, and AC10 is amended to say so.
  - A generic *La cuenta* becomes a named R-0066 slice, **66-f**, right
    after 66-e: each external load's force and its lever about each joint,
    plus the body's share, all from the kernel, as `lever.rs` does today. It
    is what makes this screen checkable by hand, and it lets the check move
    onto the library endpoint.
- **OQ-C. The height and mass control ranges.** *Proposal:* 1.40–2.10 m in
  steps of 0.01, and 40–150 kg in steps of 0.5.
- **OQ-D. Placement (R-0061 amendments).**
  - *Proposal:* the model screen is a panel.
  - *Modelos* goes in the profile menu (amends R-0061 AC8).
  - *Jugar con el modelo* goes in the squat check (amends AC7).
  - Física opens the model panel for an exercise with a model and no check
    (amends AC9).
- **OQ-E. R-0067 AC8's wording.** The model can name the limiting control
  only for the depth limit (the ankle).
  - *Proposal:* amend AC8 to "and, when the model can name one, which
    control limits it".
- **OQ-F. The body when opening from the check.**
  - *Proposal:* (a) *Mi cuerpo*, carrying the check's dorsiflexion and load
    (`bar_kg`, 0 when the check has none). This is a stated exception to
    AC1: the lifter arrives from their own squat.
  - The alternative (b) is the standard body, carrying only the load.

## 6. Acceptance criteria

**67-0a**
- Every parameter, body measure and choice option has a name in both
  languages.
- Every angle a frame carries is named on its description.
- Every link's points appear in every frame the model returns, at the
  defaults and at every parameter's maximum.
- Each marker's point appears for some valid input: the parameters at their
  maxima.
- Parameter keys and body-measure keys are disjoint.
- Validation still compares choice keys: `hands` accepts `one` and `two`
  and rejects `three`.

**67-0b**
- `/standard-bodies` serves both bodies and both ranges; `401` without a
  session.
- A stopped squat (1.75 m, mass 80 kg, bodyweight, 25°) carries
  `limiting_control: "dorsiflexion_deg"`.
- `DoesNotBalance` carries none: thigh 0.70 m and trunk 0.30 m (any
  dorsiflexion), and thigh 0.30 m and trunk 0.80 m at 60° (the "too much
  ankle" cause).
- Every `limiting_control` is a key of its own description.
- The squat's range states `ArmsByConvention`, while the old endpoint's
  golden is unchanged.
- `model` is each entry's id for each of its aliases (`back_squat`,
  `dumbbell_curl`, `triceps_pushdown`) and null otherwise, with `physics`
  unchanged.

**67-a1 (R-0067 AC2, AC3)**
- A description and a range parse. A fixture with a novel key and its served
  name builds a labelled control.
- Each fallback in §2.2 is tested: unknown joint, reason, end, link,
  control kind; a null default makes the model unavailable and sends
  nothing.
- `toRequest()` sends only the description's keys and the measures the
  lifter set. It never sends a table length, and never `dorsiflexion_deg`
  to the curl.
- Resets work for one control, one group and one end of a pair, and the
  pair stays valid.
- `useBody` clears the measures and keeps the values.

**67-a2 (AC6, AC7, AC9, AC2)**
- With a fake clock, a 1 s drag at 60 Hz sends a leading request at t = 0,
  at least 6 and at most 8 during the drag, and the released value at once
  on release, with the final payload equal to it.
- An older answer is dropped; a newer one draws mid-drag.
- The last answer stays while a request is in flight.
- A newer transport failure sets offline; a stale one does not; a success
  clears it.
- A `404` and a `500` are handled as §2.2.
- *Mi cuerpo* takes the profile and the session dorsiflexion, and is
  disabled without a profile.
- The notifier is invalidated when the session changes.

**67-b1a (AC1, AC10)**
- The header names the body in use, plus *modificado*.
- The painter draws one line per link, dashed for cables, and markers and
  the floor per the figure (geometry tests).
- The scale holds across answers for one body and grows only when a frame
  leaves the box.
- Play, pause and scrub work.
- The list opens each served id.
- The menu entry exists, with the exact-controls test updated.

**67-b1b (AC3, AC4, AC5)**
- The groups are built from a fixture: *Máquina* only with machine
  parameters.
- Labels are the served names; a length shows its source.
- Resets work per control and per group.
- A pair cannot be dragged to equality.
- OQ-3 measured and recorded.

**67-b2 (AC8, AC9, AC11, AC12, AC15)**
- A rejected fixture shows its reason and no figure.
- A stopped fixture highlights `limiting_control` with the degrees.
- Offline shows the banner and keeps the figure.
- What changed shows N·m and % from two Complete fixtures. It is omitted
  across a Stopped answer, and its % is omitted for a near-zero baseline.
- Bars heat a negative moment by its magnitude.
- Caveats come only from served data: the standard-body line while a
  standard body is in use, the generic-machine line on the pushdown, and the
  table line from `body[].source`.
- A mock Dio sees no profile write (AC14).
- The word-list test passes.

**67-c and the e2e (qa agent, R-0067 AC16)**
- **Rust half:** over a real listener, the pushdown's elbow moment changes
  when `pulley_height_m` moves, as R-0059's e2e did in
  `backend/crates/api/tests/biomech.rs`.
- **Flutter half:** widget tests with a mocked Dio. Open the pushdown from
  *Modelos*, move the pulley's height, and see the new answer drawn. Física
  opens the panel for a `model` entry; *Jugar con el modelo* opens the squat
  per OQ-F.

**Every slice:** `flutter analyze`, `dart format --set-exit-if-changed .`
and `flutter test` green; for 67-0, the Rust gates.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-11-30 | Names, the figure, the standard bodies and the limiting control are served (67-0), not compiled into the app. | R-0067 AC3 and §1: every number and every exercise-specific word comes from the server, and 66-d/66-e reach the screen with no app release. |
| 2026-11-30 | Plan exercises gain `model` (the library id); `physics` stays. | Non-breaking for installed builds. |
| 2026-11-30 | The live graph's axis is `progress`, not bar height. | Not every exercise has a bar. |
| 2026-11-30 | Moment bars heat by magnitude, side by sign. | SPEC-0066's sign rule: a negative moment is the flexors working (the curl's elbow), not the load assisting. |
| 2026-11-30 | The old endpoint and the check stay until a generic *La cuenta* (66-f). | R-0067 OQ-5 keeps the check, installed builds call the endpoint, and *La cuenta* needs its lever fields (R-0066 AC10, "until the app no longer calls it"). |

## 8. Changelog

- 2026-11-30 — created (Draft).
- 2026-11-30 — revision 2: the architect's ACCEPT WITH CHANGES applied (§9).
  The open questions for the owner are §5 OQ-A to OQ-F.
- 2026-11-30 — revision 3: the architect's re-review (ACCEPT WITH CHANGES,
  12 text fixes) applied:
  - the scale's headroom comes from the served height range;
  - the panel pins the figure and scrolls only the controls, and *Modelos*
    is a `PanelFlow`;
  - `open(entry)`;
  - `limiting_control`;
  - names for height and mass;
  - markers missing from a frame are not drawn;
  - the stopped line has no load phrase;
  - *modificado* is derived;
  - a null default makes the model unavailable;
  - the baseline across overlapping gestures;
  - the fixtures;
  - 67-0 waits for PR #200.

## 9. Architect review — ACCEPT WITH CHANGES (2026-11-30), applied in revision 2

| # | Finding | Where applied |
|---|---------|---------------|
| 1 | Control names not served (AC3) | §1, §2.1 Names, §6 67-0a |
| 2 | `DoesNotBalance → bar_kg` wrong; causes indistinguishable | §2.1 `limiting_control` (depth only), §5 OQ-E |
| 3 | Clamping at the other end gives `400` | §2.2 pairs (one step short), resets |
| 4 | *Cuerpo* semantics undefined | §2.2 Inputs |
| 5 | Entries vs R-0061 | §2.4, §5 OQ-D |
| 6 | Pushdown one arm in plans | answered by 66-c2 (`hands`, default two), §2.1 |
| 7 | Bars: negative moments must heat | §2.3 Moment bars, §7 |
| 8 | Squat caveats on other exercises | §2.3 Caveats from served data; `ArmsByConvention` |
| 9 | What changed baseline | §2.2 `baseline`, §2.3 |
| 10 | Forward compatibility | §2.2 |
| 11 | Scale, floor, markers | §2.1 Figure, §2.3 Figure |
| 12 | Body from the check | §5 OQ-F |
| 13 | Old endpoint's removal | §2.1, §7, SPEC-0066 amended |
| 14 | Reuse vs duplication | §2.3 Reuse |
| 15 | Throttle test | §3 `Throttle`, §6 67-a2 |
| 16 | Stale rule, offline gating | §2.2 controller |
| 17 | 500, 404, offline at open | §2.2 controller |
| 18 | Range policy | §2.1 standard bodies |
| 19 | Refusal copy, Stopped `limiting_control` | §2.3 Refusals |
| 20 | `model_id_for` in `exercise/plan.rs` | §2.1, §3 |
| 21 | Fixed-size markers | §2.1 Figure |
| 22 | Física rule, `didUpdateWidget` | §2.4 |
| 23 | Sizes with tests; splits | §2.5 |
| 24 | Testability gaps | §6 |
| 25 | Performance note, pass criterion | §2.5 OQ-3 |
| 26 | Session scoping | §2.2 controller |
| 27 | e2e halves | §6 |
