# SPEC-0065 — Your squat against the model, from your own video

- **Status:** Draft
- **Realizes:** R-0065
- **Author:** Claude (main session), with the owner
- **Created:** 2026-12-17
- **Depends on:** SPEC-0045 (the squat model: `Posture`, `Body`, the kernel
  moments, balance over the mid-foot), SPEC-0059 (`POST /biomech/squat/range`,
  the `SquatCheck` widget, its readouts and caveats), SPEC-0066 (the
  `Mechanics` shape with signed moments), ADR 0002 (the video stays on the
  phone)
- **Module(s):** `backend/crates/core/src/biomech/video/` (new: `marks.rs`,
  `fit.rs`, `fill.rs`, `least.rs`), `backend/crates/api/src/biomech/`
  (one new route), `mobile/lib/src/features/squat_video/` (new)

## 1. Motivation

R-0059 draws the squat the model computes from the lifter's measurements.
R-0065 asks for the lifter's own squat:

- On five key frames of their own side-view video, the lifter marks the
  ankle, knee, hip, shoulder and bar.
- The server fits those marks to the lifter's segments, fills the frames in
  between, and runs the R-0045 model on every frame.
- It also finds, per joint, the least demand the same body, load and depth
  allow, and the change that gets there.

Only the marked points travel; the video never leaves the phone (ADR 0002).

This spec also settles the two questions R-0065 carried here:
- **OQ-5:** whether "the minimum" is well defined (§2.5).
- **The 2026-11-13 decision:** whether AC5's fit estimates the camera angle
  (§2.3.3).

## 2. Design

### 2.1 What a side-view squat video shows

A reference video the owner pointed to (a public YouTube short, back squat,
side view; looked at only, never downloaded, nothing from it in the repo)
shows the conditions this design must survive:

- **The camera sits on the bar's axis.** The plate hides the head, the
  shoulder and the bar's end. The plate's centre *is* the bar, so the bar is
  always markable. The shoulder often is not.
- **The plate is a circle.** Its outline reads round only when the camera
  looks along the bar, which makes it a direct check of the side view. It is
  not a ruler: it sits far nearer the camera than the body (§2.3.1).
- **Hip, knee and ankle stay visible** through the whole rep.

So the design treats a point as **markable or hidden**, never guessed (§2.2).
It also takes the plate as an optional check of the view (§2.3.3).

### 2.2 The marks (AC3, AC4) — `video/marks.rs`

```rust
/// A key frame of the rep, fixed (R-0065 OQ-1: five, in this order).
pub enum KeyFrame { Top, HalfDown, Bottom, HalfUp, TopAgain }

/// A point the lifter placed, in the frame's own pixels, origin top-left,
/// +y down (the image's convention; the fit flips it).
pub struct Pixel { pub x: f64, pub y: f64 }

/// One marked key frame.
pub struct MarkedFrame {
    pub key: KeyFrame,
    /// Seconds from the start of the video.
    pub t_s: f64,
    pub ankle: Pixel,
    pub knee: Pixel,
    pub hip: Pixel,
    /// `None`: hidden (behind the plate). Never guessed on the phone.
    pub shoulder: Option<Pixel>,
    pub bar: Pixel,
    /// Optional: the plate's outline, as its horizontal and vertical extent
    /// in pixels (§2.3.3). Marked on any one frame is enough.
    pub plate: Option<PlateExtent>,
}

pub struct PlateExtent { pub width_px: f64, pub height_px: f64 }

/// The five key frames plus the frame size. `Marks::new` is the one
/// constructor and validates everything §2.4 calls a malformed marking.
pub struct Marks { frames: [MarkedFrame; 5], width_px: u32, height_px: u32 }
```

**Validation in `Marks::new`.** These are type-level errors; the API answers
them with `400 validation`, naming the field.
- exactly five frames, one per `KeyFrame`, in order;
- `t_s` finite and strictly increasing;
- every pixel finite and inside the frame;
- the frame size within `1..=8192` on each side.

**What the phone does.** It sends the frame size, never the frame. The
shoulder is optional on every frame. Ankle, knee, hip and bar are required.
On this video's evidence those four are always visible from the side; a frame
where one is not is a frame the lifter re-picks.

### 2.3 The fit (AC5, AC6) — `video/fit.rs`

#### 2.3.1 The model being fitted: the kernel's figure, through a garust camera

The marks are fitted to **the same figure the moments are computed on**:
SPEC-0066's squat tree on the garust kernel (`kernel.rs`, ADR 0001), with
the lifter's own lengths from `Body` (measured, or from the table as in
R-0059). There is no second, hand-written skeleton.
- The joint coordinates are the tree's three angles per key frame: `α` (the
  shank), `φ` (the femur) and `θ` (the trunk), in SPEC-0045 §2.6.6's
  conventions.
- Each segment's pose comes from garust's forward kinematics
  (`Tree::fk`), as a PGA **motor**.

**The camera is a garust motor plus a projection**, the convention
`garust-anim`'s `Camera` already uses (`pose: Motor3`, `Projection`):
- A **rotor** about the view axis: `ρ`, the phone's roll.
- A **translator**: where the model's origin (the mid-foot at the floor)
  lands in the image, `(x₀, y₀)`.
- **The scale is fitted per video:** `s`, metres per pixel. A lifter filmed
  from far away and one filmed up close give different `s`. Neither is
  assumed.

**Why one scale per video is exact, not an approximation.** The fitted
points all lie in one plane, the lifter's sagittal plane. Under a pinhole
camera (`x' = f·x/z`), a plane parallel to the image plane sits at one depth
`z = Z`. Its image is therefore a **similarity**: a uniform scale `f/Z`, a
rotation and a shift. `Projection::Orthographic { scale }` with `scale =
f/Z` is that map exactly. Distance only changes the scale, and the scale is
fitted.

Perspective enters only when the plane is **not** parallel to the image: a
yaw or a pitch. The image is then a homography, not a similarity. §2.3.3
checks for that case rather than fitting it.

**Two depth offsets this has to respect:**
- **The near leg.** The marked ankle, knee and hip are those of the leg
  nearer the camera, about half a hip width (~0.1 m) off the mid-plane. At a
  typical 3 m that is a ~3% larger scale than the mid-plane. The fit absorbs
  it into `s`. It is stated as an assumption (`NearLegOnMidPlane`) and not
  corrected.
- **The plate is far off the plane.** It sits on the bar's sleeve, roughly
  0.7–0.9 m from the mid-line, toward the camera. So it images **larger**
  than the body, by `Z/(Z − d)`: about +30% at 3 m. **The plate therefore
  cannot be a ruler for the body.** It is used only for its **aspect
  ratio**, which no distance changes (§2.3.3). The bar mark itself is the
  plate's centre. It is fitted as the projection of the bar's point on the
  trunk line, shifted toward the camera by the same similarity, so it gets
  its own scale factor `k_bar ≥ 1`, fitted once per video.

**Unknowns.** **5 shared** (`s`, `x₀`, `y₀`, `ρ`, `k_bar`) **+ 1** (`b`,
the bar's distance past the shoulder on the trunk line, shared by the five
frames because the bar does not move on the back) **+ 3 per frame**: 21 in
all. Observations: **8 or 10 per frame** (4 or 5 points × 2), so 40 to 50.
The problem is overdetermined by at least 19.

**Origin.** The model places the ankle a fixed fraction of the foot behind
the mid-foot (`ANKLE_BEHIND_MID_FOOT`, SPEC-0045 §2.6.1), at the table's
ankle height. The fitted ankle is pinned there, the same in every frame, as
in R-0045. The lifter's heel and toe are not marked, so the foot is the
model's (§2.7).

#### 2.3.2 The method

**Damped least squares**, the scheme garust's own IK uses (`Chain::ik_dls`,
`λ²I` added to the normal matrix), run over all five frames and the shared
camera at once. Moré 1978, *The Levenberg–Marquardt algorithm:
implementation and theory*, covers the damping update.
- `ik_dls` itself solves one chain to one target motor. This problem has
  many point targets and a shared camera, so the loop is `fit.rs`'s. Each
  residual still goes through garust: `Tree::fk`, then the camera motor,
  then the projection.
- **The residual** is each marked point's distance from the projected
  figure's point, converted to metres in the body plane by `s`.
- **The Jacobian** is taken by central finite differences, as `ik_dls` does
  ("deliberately convention-proof", RFC-013 §3.3).
  - garust-core also carries forward-mode dual numbers (`autodiff.rs`).
  - If `Tree::fk` is generic over `Scalar` at the pinned rev, 65-a uses them
    instead and checks them against the differences.
- **Start:**
  - `s`: the mean marked shank length over the lifter's shank;
  - `ρ = 0` and `k_bar = 1`;
  - per-frame angles: the marked segments' directions;
  - `b = 0.05` m.
- **Stop** when the step falls below 1e-10, or after 100 iterations.
  Non-convergence is the refusal `FitDidNotConverge`, never a figure.

**No new dependency.** At 21 unknowns the normal equations are a 21×21
solve, a small Cholesky in `fit.rs` with its own tests. **Rejected:**
`nalgebra`, a new dependency for one small solve.

**Result, per key frame:**

```rust
pub struct FittedFrame {
    pub key: KeyFrame,
    pub t_s: f64,
    pub posture: Posture,            // SPEC-0045's, model metres
    pub angles: Angles,              // α, φ, θ in degrees
    /// RMS of this frame's point residuals, metres (AC5's "how far").
    pub residual_m: f64,
    /// The largest single point residual and which point it was.
    pub worst: (Landmark, f64),
}

pub struct Fit {
    pub frames: [FittedFrame; 5],
    pub camera: Camera,              // s, origin, roll; and the yaw check, §2.3.3
    pub bar_past_shoulder_m: f64,
}
```

#### 2.3.3 The camera angle (the 2026-11-13 question)

**Yaw is not estimated in v1; it is checked.** A camera turned off the side
view shortens horizontal lengths by `cos ψ`. With known segment lengths, a
yaw is in principle identifiable from how the segments shorten as they
rotate. It is weakly identifiable, though, and its error trades against the
marking error. A number fitted that way would look more certain than it is.

Instead, there are two checks, and either can refuse:

1. **The plate, when marked.**
   - Yaw shortens the plate's horizontal extent and not its vertical one, so
     `cos ψ ≈ width_px / height_px`, whatever the distance.
   - If `width/height < cos 15° ≈ 0.966`, the answer is the refusal
     `NotSideView { from: Plate, ratio }`.
   - The plate gives **no scale** for the body (§2.3.1: it sits ~0.8 m
     nearer the camera).
2. **The segments, always.** Per frame and segment, the marked length (pixels
   × `s`) against the lifter's length. A ratio outside `[0.85, 1.15]` is the
   refusal `SegmentMismatch { key, segment, ratio }`. Systematic yaw would
   shorten the horizontal segments at the bottom; this check catches it
   without claiming to measure it.

The 15° and the ±15% are proposals (§5 OQ-B). Neither appears in R-0065, so
both go to the owner.

#### 2.3.4 Refusals (AC6)

All refusals are one closed enum. Each one names its key frame where one
applies. None comes with a figure.

```rust
pub enum VideoRefusal {
    /// The bar or hip does not go down then up through the five frames:
    /// hip height must fall Top→HalfDown→Bottom and rise Bottom→HalfUp→TopAgain.
    OutOfOrder { key: KeyFrame },
    SegmentMismatch { key: KeyFrame, segment: ChainSegment, ratio: f64 },
    NotSideView { from: ViewCheck, ratio: f64 },
    /// A frame's RMS residual above 4 cm (OQ-B): the marks are not one body.
    PoorFit { key: KeyFrame, residual_m: f64 },
    FitDidNotConverge,
    /// The model itself refuses the fitted posture (SPEC-0045's `Rejection`),
    /// e.g. a trunk past horizontal.
    Model { key: KeyFrame, rejection: Rejection },
}
```

Every variant is reachable through the public function. Each one has a test
that builds marks to reach it (§6).

### 2.4 The frames in between (AC7) — `video/fill.rs`

The motion between key frames is filled in **angle space, never in point
space**. Interpolating points would stretch the segments.

- `α(t)`, `φ(t)` and `θ(t)` are each interpolated across the five key times
  by **monotone piecewise-cubic Hermite interpolation** (Fritsch & Carlson
  1980, *Monotone piecewise cubic interpolation*, SIAM J. Numer. Anal.).
- It does not overshoot between key frames. A plain cubic spline would push
  the bottom deeper than the lifter went.
- Frames are sampled at `n` evenly spaced times from `t(Top)` to
  `t(TopAgain)`. `n` is `FrameCount` (SPEC-0045, `2..=241`), default 61.
- A sampled time that equals a key time is that key frame itself, `marked:
  true`. Every other frame is `marked: false`.

**Every frame** carries:
- the posture;
- SPEC-0045's `Mechanics`, through a new door, `analyse_observed`;
- the **balance**: the horizontal distance in metres of the system centre of
  mass (body plus bar) from the mid-foot line.

A filled or marked frame **is not forced to balance**: the lifter's posture
is what they did. A frame whose centre of mass is far off the mid-foot is
reported with that distance, not corrected. A large distance, if it repeats,
says the marks or the lengths are off.

`analyse_observed` follows SPEC-0045's rule that the source carries its
assumptions (`analysis.rs`: "When the R-0044 source lands it gets its own
wrapper and its own door"):

```rust
/// A posture fitted to marks, and the evidence that it was.
pub struct Observed { posture: Posture, marked: bool }   // built only by `fill`

pub fn analyse_observed(body: &Body, p: &Observed) -> Result<Mechanics, KernelError>;
```

Its assumptions replace `SolvedBaseline` and `JointsAdvanceTogether` with
two new variants:

- `Assumption::FittedToMarks`: the posture is the lifter's marks fitted to
  their lengths, with the model's foot.
- `Assumption::FilledBetweenMarks`: only on filled frames.

`SagittalPlane`, `QuasiStatic`, `RigidSegments`, `RigidTrunkLumbar` and the
table assumptions stay. `QuasiStatic` matters more here: a real rep
accelerates, and the moments ignore it (R-0045 OQ-2).

### 2.5 The model's minimum (AC8; R-0065 OQ-5) — `video/least.rs`

#### 2.5.1 Is it well defined? The answer for the architect

**There is no single least-demand posture. There is one per joint, and each
is well defined.**

**Depth coordinate.** Index the rep by the **hip height** `h`: the hip's `y`
in model metres. It is what "the same depth" means, it is measured, and it
belongs to no convention. The key frames give `h` from standing down to the
lifter's bottom.

**Degrees of freedom at one depth.**
- Three angles move: `α`, `φ`, `θ`.
- Two constraints hold them:
  - the hip height, `shank·cos α + thigh·cos φ = h − ankle height`;
  - balance, with the system centre of mass over the mid-foot.
- So **one degree of freedom** is left. Take it as `α`, how far the knee
  travels forward.
- The other two quantities are outputs of that one choice:
  - `θ`, the trunk lean, is solved by balance, as in SPEC-0045 §2.6.3;
  - the bar's place over the foot follows, because the bar rides the trunk
    at the lifter's fitted `b`.

R-0065 AC8 lists "trunk lean, knee travel and the bar's place over the foot"
as what varies. They do vary, but **together**, as one curve. This spec asks
the owner to note that in AC8's wording (§5 OQ-A); it changes no behaviour.

**One joint at one depth.** `M_j(h, α)` is continuous in `α` on the closed
interval of `α` that balances, with `θ` between vertical and horizontal. If
that interval is non-empty, its minimum exists (Weierstrass). If it is empty,
the depth cannot be held in balance by this body at this load. That is
SPEC-0045's `DoesNotBalance`, and the frame says so.

**One joint over the rep.** In a quasi-static model each depth's posture is
chosen independently: nothing couples one frame to the next. So the smallest
possible peak over the rep is

```text
P*_j = max over h of ( min over α of M_j(h, α) )
```

The minimum of the max over paths equals the max of the per-depth minima,
because the choices are separable. The value `P*_j` is unique.

**Ties.** The `α` that attains the minimum may not be unique. The rule:
- take the `α` closest to the lifter's own at that depth;
- if still tied, take the smaller `α`.

So "the change" (§2.5.3) is always the smallest change from what the lifter
did.

**Why per joint.** Joints trade against each other. Leaning more lowers the
knee and raises the hip and lumbar. Weighting them into one score would be a
choice the model has no basis for, and R-0065 OQ-4 already said per joint
only. Each joint therefore gets **its own minimum curve**, and the screen
compares one joint at a time.

#### 2.5.2 Computation

At each sampled frame's `h`:

1. Bracket the balancing `α` interval: scan 256 steps, then bisect each end
   to 1e-9.
2. Evaluate `M_j` on a 256-step grid inside it.
3. Refine the best grid point with golden-section search to 1e-6 rad.

`M_j` is smooth in `α`, being a few trigonometric terms, but it is not
assumed unimodal. The grid finds the basin; golden section refines it. The
stated assumption: no two local minima closer than one grid step. That is the
same kind of claim as `SCAN_STEPS` in `range.rs`, and is held by orders of
magnitude.

#### 2.5.3 What is reported (AC8)

```rust
pub struct JointGap {
    pub joint: Joint,
    pub lifter_peak: NewtonMetres,     // max over the frames of the lifter's |M_j|
    pub least_peak: NewtonMetres,      // P*_j
    pub gap: NewtonMetres,             // lifter − least, ≥ 0 up to tolerance
    pub gap_pct: f64,                  // gap / lifter_peak
    /// The frame where the lifter's M_j exceeds that depth's minimum the most.
    pub widest_at: FrameIndex,
    /// What the minimum changed there, relative to the lifter.
    pub change: Change,
}

pub struct Change {
    pub trunk_deg: f64,                // θ_least − θ_lifter, forward positive
    pub knee_forward_cm: f64,          // knee x, least − lifter
    pub bar_over_midfoot_cm: f64,      // bar x, least − lifter
}
```

`gap ≥ 0` holds up to the solver's tolerance, because the lifter's own `α` is
inside the interval searched. The one exception: the lifter's frame does not
balance, so their `α` is outside the interval. The gap is then still
reported, and the frame's balance distance (§2.4) says why.

**The minimum's postures.** For the game, the response also carries, for
every frame and every joint, the least posture at that frame's depth: 4
postures per frame. At 61 frames that is 244 postures, about 40 kB of JSON.

### 2.6 The endpoint (AC4 to AC8, AC13, AC14) — `api/biomech`

`POST /biomech/squat/video`:
- authenticated (`AuthenticatedUser`);
- **stateless**;
- **logs nothing from the body**, neither the marks nor the measurements:
  - the existing tracing layer records method, path, status and latency
    only;
  - a test asserts that a request's points never appear in captured logs.

**Request.** SPEC-0059's body (`height_m`, `mass_kg`, the optional
`thigh_m`, `shank_m` and `trunk_m`, `dorsiflexion_deg`, `bar_kg`, `frames`),
plus:

```json
{
  "video": { "width_px": 1080, "height_px": 1920 },
  "key_frames": [
    { "key": "top", "t_s": 0.40,
      "ankle": [512, 1700], "knee": [540, 1480], "hip": [470, 1230],
      "shoulder": null, "bar": [505, 760],
      "plate": { "width_px": 300, "height_px": 305 } },
    "… four more, in order …"
  ]
}
```

The field names name no file, URL or bytes. A test asserts that a request
with any extra field (`video_bytes`, `uri`) is refused with `400`
(`deny_unknown_fields`). That is AC2's server half.

**Validation.**
- Each invalid field returns `400 validation` naming it, as SPEC-0059 does:
  `key_frames[2].hip`, `video.width_px`, `key_frames` (fewer or more than
  five, or out of order).
- A well-formed request always returns `200`, with either `result` or
  `refusal`. A refusal is an answer, not an error: the same pattern as
  SPEC-0059's `end.rejected`.

**Response:**

```json
{
  "fit": { "m_per_px": 0.00094, "roll_deg": 1.2, "bar_past_shoulder_m": 0.04,
           "frames": [ { "key": "top", "residual_m": 0.011, "worst": ["hip", 0.019] } ] },
  "frames": [ { "t_s": 0.40, "marked": true, "posture": {…}, "mechanics": {…},
                "balance_m": 0.012,
                "least": { "hip": {…posture…}, "knee": {…}, "ankle": {…}, "lumbar": {…} } } ],
  "gaps": [ { "joint": "knee", "lifter_peak": 182.0, "least_peak": 151.5, "gap": 30.5,
              "gap_pct": 0.168, "widest_at": 31,
              "change": { "trunk_deg": 6.5, "knee_forward_cm": -3.1, "bar_over_midfoot_cm": 0.4 } } ],
  "table_lengths": ["trunk"],
  "assumptions": [ … ]
}
```

or `{ "refusal": { "reason": "segment_mismatch", "key": "bottom", "segment": "thigh", "ratio": 1.22 } }`.

**Cost.** The fit is about 100 iterations of a 20×20 solve. The least search
is 61 frames × 4 joints × about 300 evaluations, roughly 75k kernel calls.
That needs measuring before 65-c merges. The target is under 300 ms on the
container. If it is slower, the grid drops to 128.

### 2.7 The app (AC1 to AC3, AC9 to AC11) — `mobile/lib/src/features/squat_video/`

**Entry (AC1).** The squat check (`SquatCheck`, SPEC-0059) gains a
*Compárate con tu video* action. Only a modelled exercise shows it: today,
the squat.

**Picking the video (AC2).** The lifter picks or records the video with
**`image_picker`** (`pickVideo`, `ImageSource.gallery | camera`):
- It is maintained by the Flutter team and works on Android, iOS and the web.
  The web is the beta's surface.
- On the web it yields an object URL: the bytes stay in the browser.
- **Rejected:** `file_picker`, which is a wider API than needed, and on the
  web it reads the file into memory as bytes. Those are bytes the app must
  then be trusted not to send.

**Playback and frame stepping.** **`video_player`** (Flutter team):
- `seekTo` for stepping, ±1/30 s per tap;
- `value.size` for the frame size.
- **Rejected:** `media_kit`, which ships native libraries (libmpv) for a
  feature that only plays and seeks.

**Both are new dependencies.** They are named here as `project-specifics.md`
and R-0065 §4 require, and need the owner's OK (§5 OQ-C).

**Marking (AC3):**
- A five-step guide, one key frame per step:
  1. *Arriba*
  2. *Bajando, a la mitad*
  3. *Abajo*
  4. *Subiendo, a la mitad*
  5. *Arriba otra vez*
- On each step, the lifter scrubs to the frame, then taps ankle, knee, hip,
  shoulder (or *no se ve*) and bar, in that order.
- Any point can be dragged afterwards.
- *Opcional: el disco* marks the plate's left, right, top and bottom edges
  once.
- A progress row shows which key frames are still missing. *Enviar* stays
  disabled until all five are complete.
- Pixels are in the video's own frame: the tap is mapped from widget space
  through the player's fitted box.

**The request (AC2's client half).** The request is built from `Marks` only.
A widget test captures the request through a fake client and asserts:
- its JSON has exactly the specified keys;
- no value is a path, a URI or a base64 string.

**The overlay (AC9).**
- The video plays under a `CustomPaint` layer that draws the returned
  frame's posture, scaled back through `fit.m_per_px`, the origin and the
  roll.
- Between returned frames the app interpolates **display only** (AC13): it
  draws, it does not compute.
- The readouts and moment bars are SPEC-0059's widgets, fed the current
  frame's `mechanics`.

**The game (AC10):**
- A joint chip row selects a joint (*Cadera*, *Rodilla*, *Tobillo*,
  *Lumbar*).
- *Mínimo* toggles that joint's least posture over the lifter's, as a
  second, outlined figure.
- *Ir al mayor* seeks to `widest_at`.
- The change reads as, for example: *Inclina el tronco 6,5° más · rodilla
  3,1 cm atrás · barra 0,4 cm adelante*.
- The numbers are the server's.

**Caveats (AC11).** SPEC-0059's caveat list, plus:
- *Solo se midieron los 5 cuadros que marcaste; los demás se rellenan.*
- per marked frame, *a N cm del ajuste* (`residual_m`);
- *De lado solo se ve el plano lateral: el ancho de pies y el ángulo del pie
  no se miden.*
- *El pie es el del modelo, no el tuyo.*

**No safety words (AC12).** The copy goes through the existing literal-string
guard (R-0061 slice 1a) and the forbidden-word test of SPEC-0059 (AC6).

### 2.8 Privacy (AC14)

- R-0024's inventory gains a row: *squat video marks and body measurements:
  processed, not stored, not logged*.
- The video is not a row, because it never reaches the server.
- This rides in 65-c's tracking commit as an edit to
  `requirements/0024-privacy-and-health-data.md` §3. R-0024 is still a
  Draft, so the change is an inventory fact, not an acceptance.

## 3. Code outline

```rust
// core::biomech::video
pub fn analyse_video(
    body: &Body,
    bar_kg: Option<LoadKg>,
    ankle: Dorsiflexion,
    marks: &Marks,
    frames: FrameCount,
) -> Result<Result<VideoAnalysis, VideoRefusal>, KernelError> {
    let fit = fit::fit(body, bar_kg, marks)?;          // Err(refusal) → Ok(Err)
    let filled = fill::fill(body, &fit, frames);        // Vec<Observed>
    let analysed = filled.iter().map(|o| frame(body, bar_kg, o)).collect::<Result<_, _>>()?;
    let least = least::per_joint(body, bar_kg, ankle, &fit, &analysed)?;
    Ok(Ok(VideoAnalysis { fit, frames: analysed, gaps: least.gaps, least: least.postures }))
}
```

The outer `Result` is the kernel's cross-check, a bug that answers `500`. The
inner one is the lifter's answer: either the analysis or a refusal. This is
SPEC-0066's split between `ModelError::Kernel` and `Rejected`, with refusals
specific to the video.

## 4. Non-goals

- Automatic pose estimation (R-0044; ADR 0002 puts it on the phone, later).
- The deadlift and the bench. They join when R-0062 and R-0063 give them
  models, each with its own key frames.
- Saving marks (R-0065 OQ-2: not in v1).
- A front view, stance width, or a measured foot.
- Accelerations: the model stays quasi-static.
- Fitting a yaw. It is checked instead (§2.3.3).
- Any test fixture drawn from a third-party video. The fixtures are synthetic
  (§6), and a real-video check uses the owner's own video, of which only the
  points are kept.

## 5. Open questions

- **OQ-A. AC8's wording.**
  - What is found: at one depth, trunk lean, knee travel and the bar's place
    move together as one degree of freedom (§2.5.1). The minimum is per
    joint, not one posture.
  - Proposal: amend AC8 to "varying the knee's travel, with the trunk lean
    and the bar's place that balance it", and "per joint, the posture at
    each depth that asks the least of that joint". The behaviour is
    unchanged.
- **OQ-B. The thresholds.** Proposals; none is sourced, so each is stated on
  screen as a model setting, not a fact:
  - the side view within 15° (plate);
  - segments within ±15%;
  - a frame's RMS residual under 4 cm.
  Tune them with the owner's own video once 65-d runs.
- **OQ-C. Two mobile dependencies,** `image_picker` and `video_player`
  (§2.7), with the alternatives they replace.
- **OQ-D. Pitch.** A phone on the floor tilted up sees the plane at a
  pitch, which is also a homography. The plate's aspect ratio does not
  reveal pitch. The segment ratios and the residual catch a strong one.
  Proposal: the marking guide says *teléfono a la altura de la cadera,
  vertical*, and v1 fits no pitch.

## 6. Acceptance criteria

Each maps to R-0065's AC. All fit and minimum tests use **synthetic marks**:

1. Take a posture solved by SPEC-0045 for a known body.
2. Project it through a known camera (scale, origin, roll, and optionally a
   yaw).
3. Round it to whole pixels.
4. Optionally add seeded noise.

The model must recover what was put in. This is the oracle.

**Core (65-a, 65-b):**
- [ ] **Fit, exact.** Noise-free marks recover the scale to 0.5%, the roll
  to 0.1°, every angle to 0.2°, and `b` to 5 mm. Every frame's residual is
  under 1 mm. (AC5)
- [ ] **Fit, noisy.** With ±3 px uniform noise, it recovers within stated
  bounds. The residuals are reported and are above zero. (AC5)
- [ ] **Hidden shoulder.** All five shoulders `None`: the fit still recovers
  `θ` from hip and bar. The shoulder hidden on one frame only: the same.
  (§2.2)
- [ ] **Every `VideoRefusal` variant is reached** by constructed marks:
  - frames swapped (`OutOfOrder`);
  - a thigh stretched by 25% (`SegmentMismatch`);
  - a plate at 300×340 (`NotSideView`);
  - one frame's points from another body (`PoorFit`);
  - non-convergence, forced through a test-only iteration cap of 1;
  - a trunk past horizontal (`Model`).
  (AC6)
- [ ] **Malformed marks rejected by `Marks::new`:** each validation rule of
  §2.2, with one case per rule. (AC4)
- [ ] **Fill.**
  - The key frames come back exactly, `marked: true`.
  - Filled angles never leave the range of their neighbouring key values
    (monotone, no overshoot).
  - Segment lengths are exact on every filled frame.
  (AC7)
- [ ] **Moments match R-0045.** At a marked frame built from a SPEC-0045
  range posture, `analyse_observed`'s moments equal `analyse_range`'s to
  1e-9 N·m. Their assumptions differ exactly by `SolvedBaseline` and
  `JointsAdvanceTogether` versus `FittedToMarks`. (AC15)
- [ ] **No gap at the minimum.** Marks built from the hip's least posture at
  every depth give a hip `gap` within 0.5 N·m of zero. (AC15)
- [ ] **The minimum is a minimum.**
  - For every joint and frame, a sampled `α` in the balancing interval never
    gives a lower `M_j` than the reported least, beyond 1e-6 N·m.
  - `least_peak ≤ lifter_peak` whenever every lifter frame balances.
  (AC8)
- [ ] **Ties go to the lifter's side.** A symmetric constructed `M_j` returns
  the tied `α` closest to the lifter's. (§2.5.1)

**API (65-c):**
- [ ] A valid request returns `200 result`.
- [ ] Each invalid field returns `400` naming it.
- [ ] No session returns `401`.
- [ ] An unknown field (`video_bytes`) returns `400`. (AC2, AC4, AC15)
- [ ] A refusal is a `200` with `refusal`, one test per reason. (AC6)
- [ ] **Nothing logged.** Captured tracing output for a request contains none
  of its coordinates or measurements. (AC14)
- [ ] **Cost.** A 61-frame request answers within the target on the CI
  container; measured and recorded in the PR.

**App (65-d, 65-e):**
- [ ] Marking a point; dragging it; *no se ve* for the shoulder; *Enviar*
  disabled until five frames are complete. (AC3)
- [ ] The captured request has exactly the specified keys, and no path, URI
  or base64. (AC2)
- [ ] The overlay is drawn at the returned frame's mapped points (golden).
  (AC9)
- [ ] *Mínimo* draws the selected joint's least posture.
- [ ] *Ir al mayor* seeks to `widest_at`.
- [ ] The change text is built from the response's numbers. (AC10)
- [ ] The caveats from §2.7 are present.
- [ ] No forbidden word on the screen. (AC11, AC12)
- [ ] A refusal's message names the key frame and the reason. (AC6)
- [ ] The e2e is owned by the `qa` agent. (AC15)

### Slices

Each slice is its own PR, tests first.

| Slice | What | Size |
|---|---|---|
| **65-a** | `video::marks` and `video::fit`: types, validation, LM fit, the refusals, the synthetic-marks oracle | ~450 |
| **65-b** | `video::fill`, `analyse_observed` and the two assumptions, `video::least`, `analyse_video` | ~450 |
| **65-c** | `POST /biomech/squat/video`, validation, no-log test, cost measured; R-0024 inventory row | ~300 |
| **65-d** | app: the entry, picking (new deps), the player, the five-step marking, the request | ~500 |
| **65-e** | app: the overlay, readouts, the game, caveats, refusals; qa e2e; tracking | ~450 |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-17 | The camera's yaw is checked (plate, segment ratios), not fitted. | Weakly identifiable from five frames, and it trades against marking error. A fitted number would overstate certainty. Settles R-0065's 2026-11-13 note. |
| 2026-12-17 | The minimum is per joint and per depth: `P*_j = max_h min_α M_j`. One free variable (knee travel) per depth, with trunk and bar following from balance. | Quasi-static frames are independent, so the min–max separates. Joints trade, and R-0065 OQ-4 keeps them apart. Answers OQ-5. |
| 2026-12-17 | Synthetic marks from SPEC-0045 postures are the oracle. No fixture comes from a third-party video. | A known input checks the fit. A stranger's video has an unknown load, body and camera, and is not ours to copy. Owner pointed to a public side-view short as a reference for what such a video looks like. |
| 2026-12-17 | The figure fitted is the kernel's garust tree, and the camera is a garust motor plus a projection. The scale is fitted per video. | Owner: the scale depends on how near or far the video is, and the projections are geometric algebra. A plane parallel to the image is a similarity under a pinhole, so one fitted scale per video is exact. |
| 2026-12-17 | The plate is used for its aspect ratio only, never as a ruler. | It sits ~0.8 m nearer the camera than the body's plane, so it images ~30% larger at 3 m. |
| 2026-12-17 | The shoulder may be hidden. Ankle, knee, hip and bar are required. | The reference video's camera sits on the bar's axis, so the plate hides the shoulder and the bar is the plate's centre. |

## Changelog

- 2026-12-17 — created (Draft) by the main session; to the architect.
