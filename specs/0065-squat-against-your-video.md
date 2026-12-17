# SPEC-0065 — Your squat against the model, from your own video

- **Status:** Draft (revision 3: the architect's re-review applied; ACCEPT WITH CHANGES). Awaiting the owner.
- **Realizes:** R-0065
- **Author:** Claude (main session), with the owner
- **Created:** 2026-12-17
- **Depends on:**
  - SPEC-0045: the squat model (`Posture`, `Body`, balance over the
    mid-foot);
  - SPEC-0059: `POST /biomech/squat/range`, the `SquatCheck` widget, its
    readouts, caveats and no-log test;
  - SPEC-0066: signed moments; `Mechanics`;
  - ADR 0001: garust is the kernel, and `kernel.rs` is its only importer;
  - ADR 0002: the video stays on the phone.
- **Module(s):**
  - `backend/crates/core/src/biomech/kernel.rs`: forward kinematics by angle
    and the camera map, both on garust;
  - `squat.rs`: the bar's place on the trunk becomes a parameter;
  - `analysis.rs`: `Position::Observed` and two assumptions;
  - `backend/crates/core/src/biomech/video/` (new): `marks.rs`, `fit.rs`,
    `fill.rs`, `least.rs`, `mod.rs`;
  - `backend/crates/api/src/biomech/`: one route;
  - `mobile/lib/src/features/squat_video/` (new).

## 1. Motivation

R-0059 draws the squat that the model computes from the lifter's
measurements. R-0065 asks for the lifter's own squat:

- The lifter marks ankle, knee, hip, shoulder and bar on five key frames of
  their own side-view video.
- The server fits those marks to the lifter's segments, fills the frames in
  between, and runs the R-0045 model on every frame.
- It then finds, per joint, the least demand the same body, load and depth
  allow, and the change that gets there.
- Only the marked points travel (ADR 0002).

This spec also settles the two questions R-0065 carried here:

- **OQ-5:** whether "the minimum" is well defined (§2.5).
- **The 2026-11-13 note:** whether AC5's fit estimates the camera angle
  (§2.3.4).

## 2. Design

### 2.1 What a side-view squat video shows

The owner pointed to a public short of a back squat filmed from the side. It
was looked at only, never downloaded, and nothing from it is in the repo. It
shows the conditions this design must survive:

- **The camera sits on the bar's axis.** The plate hides the head, the
  shoulder and the bar's end. The plate's centre is the bar, so the bar is
  always markable. The shoulder often is not.
- **The plate is a circle.** Its outline reads round only when the camera
  looks along the bar, so its aspect ratio checks the view. It is not a
  ruler: it sits far nearer the camera than the body (§2.3.2).
- **Hip, knee and ankle stay visible** through the whole rep.
- **The rack's posts are vertical.** They give the image a direction for
  gravity (§2.3.3).

### 2.2 The marks (AC3, AC4): `video/marks.rs`

```rust
/// A key frame of the rep, fixed (R-0065 OQ-1).
pub enum KeyFrame { Top, HalfDown, Bottom, HalfUp, TopAgain }

/// A point in the frame's own pixels: origin top-left, +y down.
pub struct Pixel { pub x: f64, pub y: f64 }

pub struct MarkedFrame {
    pub key: KeyFrame,
    pub t_s: f64,                    // seconds from the video's start
    pub ankle: Pixel,
    pub knee: Pixel,
    pub hip: Pixel,
    pub shoulder: Option<Pixel>,     // None: hidden, never guessed
    pub bar: Pixel,                  // the plate's centre
}

/// Marked once per video, both optional.
pub struct Plate { pub width_px: f64, pub height_px: f64 }
pub struct Vertical { pub from: Pixel, pub to: Pixel }   // two taps on a rack post

/// `Marks::new` is the one constructor: the §2.2 rules below.
pub struct Marks {
    frames: [MarkedFrame; 5],
    plate: Option<Plate>,
    vertical: Option<Vertical>,
    width_px: u32,
    height_px: u32,
}
```

**`Marks::new` rejects** each of the following, and the API answers each
with `400 validation` naming the field:

- not exactly five frames, one per `KeyFrame` in order;
- `t_s` not finite, or not strictly increasing;
- a pixel that is not finite or lies outside the frame;
- a frame side outside `1..=8192`;
- a `Vertical` shorter than 20 px;
- a plate extent `≤ 0`.

**Required points.** Ankle, knee, hip and bar are required on every frame;
the shoulder is optional. A frame where one of the four required points
cannot be seen is a frame the lifter picks again.

### 2.3 The fit (AC5, AC6): `video/fit.rs` on `kernel.rs`

#### 2.3.1 The figure: the kernel's, by angle

The marks are fitted to the figure the moments are computed on. There is no
second skeleton.

ADR 0001 keeps garust behind `kernel.rs`, and dependencies point inward.
`squat.rs` already imports `kernel`, so the kernel gains only **generic**
primitives. It knows nothing of the squat and nothing of pixels:

```rust
// kernel.rs: a planar chain by absolute angles, through garust `Tree::fk` (motors)
pub(crate) fn planar_chain_points(root: Point, links: &[(f64 /*len*/, f64 /*angle*/)]) -> Vec<Point>;

// squat.rs composes it
/// The squat's joint centres and its load for these angles (SPEC-0045 §2.6.6
/// conventions). Tested equal to `pose` to 1e-12 m.
pub(crate) fn squat_at(body: &Body, bar_kg: Option<LoadKg>, a: Angles, bar_on_trunk: f64) -> Posture;
```

- `Angles` are `α` (shank), `φ` (femur) and `θ` (trunk), all from vertical,
  forward positive.
- `bar_on_trunk` is where the bar sits along the hip→shoulder line. Today
  `squat.rs` fixes it at `HIGH_BAR = 0.95`. That constant becomes the default
  of a parameter that `pose` and `balanced` take (a named change to
  `squat.rs`). Every existing call passes `HIGH_BAR`, so their results are
  unchanged and their tests are unchanged.
- The lifter's value is fitted, shared by the five frames, with sign: a value
  above 1 is past the shoulder.

**Origin.**
- As in R-0045, the ankle is pinned a fixed fraction of the foot behind the
  mid-foot (`ANKLE_BEHIND_MID_FOOT`), at the table's ankle height.
- The heel and toe are not marked, so the foot is the model's foot (§2.7
  caveat).

#### 2.3.2 The camera: a garust motor and a pinhole, per video

`kernel.rs` gains the image map too. It is generic, on garust, and returns
plain coordinates rather than `video::Pixel`:

```rust
/// Where a model point lands in the image: the body plane's similarity, a
/// motor (a rotor `ρ` about the view axis, a translator to `(x₀, y₀)`) and a
/// scale `1/s` pixels per metre; then, for points off that plane, the
/// pinhole's push away from the principal point `c` by `k`.
pub(crate) fn image_of(cam: &PlaneCamera, p: Point, k: f64) -> [f64; 2];
```

**One scale per video, fitted.**
- Whether the video was filmed near or far, `s` (metres per pixel) is that
  video's own. No distance is assumed.
- *Why it is exact:* under a pinhole (`x' = f·x/z`), a plane parallel to
  the image sits at one depth `Z`. Its image is a similarity: the uniform
  scale `f/Z`, a rotation and a shift. That is the motor plus `1/s` above.
- The scale `1/s` is pixels per metre, the inverse of `s`.

**Points off the plane.** A point at depth `Z − d`, nearer the camera,
images at `c + k·(p − c)`, where:

- `p` is where it would land on the plane;
- `k = Z/(Z − d)`;
- `c` is the principal point, taken as the frame's centre. On a phone it is
  within a few pixels of that, and this is stated as the assumption
  `PinholeCentred`, with no lens distortion.

That gives three cases:

- **The bar.** The plate's centre lies on the bar's axis, about 0.7–0.9 m
  nearer than the mid-plane. It images at `c + k_bar·(p_bar − c)`.
  - `k_bar` is fitted once per video, `≥ 1`; about 1.3 at 3 m.
  - Its residual is divided by `k_bar`, so it counts in body-plane metres
    like the others.
- **The near side.** The marked ankle, knee and hip lie in one plane, about
  0.09 m off the mid-plane. Being coplanar, that offset is absorbed exactly
  by `s` and the origin. The error that remains is the shoulder's, about
  0.18 m off the mid-plane, against the leg's plane:
  `(k_sh/k_leg − 1)·|p − c|`. That is about 2.5 cm at 2 m and 1.5 cm at 3 m.
  - This is stated as the assumption `NearSideOnMidPlane`.
  - It shows up in the frame's residual, under `PoorFit`'s 4 cm. The 2 m
    oracle case checks that it does not trip `PoorFit`.
- **The plate's size** is never used: it is about 30% larger than the body at
  3 m.

#### 2.3.3 Gravity: measured, never fitted

**The roll `ρ` cannot be fitted.** The ankle is pinned in the model and no
mark is on the floor. So turning the whole figure by `ε` about the ankle and
the camera by `−ε` reproduces the same marks: the Jacobian loses a rank.
Yet `ρ` decides where "down" is, and so the moments and the balance. Three
degrees of roll would read as three degrees of trunk.

So `ρ` comes from the marks or from a stated assumption:

- **With `Vertical`** (two taps on a rack post, once per video), `ρ` is that
  line's angle from the image's vertical, taken modulo 180°, so the order
  of the taps does not matter. It is measured.
- **Without it,** `ρ = 0`, stated as `CameraLevel` and shown as a caveat:
  *Supusimos el teléfono derecho; marca un poste del rack para medirlo.*

#### 2.3.4 The camera's yaw and pitch: checked, never fitted

A plane that is not parallel to the image maps by a homography, not a
similarity. That happens under yaw (the camera turned off the side) or pitch
(the phone tilted up). Five frames identify either one only weakly, and that
error trades against the marking error. A fitted number would look more
certain than it is. So they are checked, and either check can refuse:

1. **The plate, when marked.**
   - Yaw shortens the plate's width and pitch shortens its height. Neither
     depends on distance.
   - `ratio = width_px / height_px` outside `[cos 15°, 1/cos 15°]` =
     `[0.966, 1.035]` is the refusal `NotSideView { ratio }`.
2. **The segments, always.** Per frame and segment, the marked length (in
   pixels, times `s`) is compared with the lifter's length. A ratio outside
   `[0.85, 1.15]` is the refusal `SegmentMismatch { key, segment, ratio }`.
   A systematic yaw or pitch shortens some segments more than others, and
   this check catches it.

These thresholds are proposals and are not sourced (§5 OQ-B).

#### 2.3.5 The method

**Unknowns, 20 in all:**

- `s`, `x₀`, `y₀`, `k_bar` and `bar_on_trunk`, shared by the five frames;
- three angles per frame.

`ρ` is not among them (§2.3.3).

**Observations: 40 to 50.** That is four or five points per frame, each with
two coordinates.

**The solve is damped least squares,** the scheme of garust's own IK
(`Chain::ik_dls`, which adds `λ²I` to the normal matrix). It runs over the
five frames and the shared unknowns at once, and the damping is updated as
in Moré 1978 (*The Levenberg–Marquardt algorithm: implementation and
theory*).

- **Residual:** each marked point against `image_of(squat_at(…))`, converted
  to body-plane metres. The bar's residual is also divided by `k_bar`.
- **Jacobian:** central finite differences, as `ik_dls` does (RFC-013 §3.3).
  `Tree::fk` takes `&[f64]` at the pinned rev, so dual numbers are not an
  option.
- **Start:**
  - `s` from the mean marked shank over the lifter's shank;
  - `k_bar = 1` and `bar_on_trunk = HIGH_BAR`;
  - the angles from the marked segments' directions.
- **Stop** when the step falls below 1e-10 or after 100 iterations.
- **The normal equations** are a 20×20 Cholesky in `fit.rs`, with its own
  tests. `nalgebra` was rejected: a new dependency for one small solve.

**Identifiability.** `k_bar`, `bar_on_trunk` and `θ` separate only because
the hip moves between frames:

- One frame alone cannot split "a bar further along the trunk" from "a
  larger push from `c`".
- Five frames at different hip heights can.
- A test checks this with every shoulder hidden (§6).

**Result:**

```rust
pub struct FittedFrame {
    pub key: KeyFrame,
    pub t_s: f64,
    pub angles: Angles,
    pub posture: Posture,
    pub residual_m: f64,        // RMS of this frame's points (AC5)
    pub worst: Worst,           // { landmark, residual_m }
}

pub struct Fit {
    pub frames: [FittedFrame; 5],
    pub m_per_px: f64,
    pub origin_px: Pixel,
    pub roll: Roll,             // Measured(deg) | AssumedLevel
    pub bar_push: f64,          // k_bar
    pub bar_on_trunk: f64,
}
```

#### 2.3.6 Refusals (AC6), in the order they are evaluated

They form one closed enum. The order is fixed, so every test is
deterministic and each refusal names the first problem found.

| # | Refusal | When | Checked on |
|---|---|---|---|
| 1 | `OutOfOrder { key }` | the hip's image `y` does not go down Top→HalfDown→Bottom and up Bottom→HalfUp→TopAgain (image `y` grows downward; `ρ` applied first) | the marks, before the fit |
| 2 | `NotSideView { ratio }` | §2.3.4 check 1 | the plate, before the fit |
| 3 | `FitDidNotConverge` | 100 iterations without the step stopping | the fit |
| 4 | `SegmentMismatch { key, segment, ratio }` | §2.3.4 check 2 | per frame, in key order |
| 5 | `PoorFit { key, residual_m }` | RMS above 4 cm (OQ-B) | per frame, in key order |
| 6 | `TrunkPastHorizontal { key, trunk_deg }` | a fitted `θ` outside `[−10°, 90°]` | per frame, in key order |

Every variant is reachable from marks, and §6 builds each one through
`analyse_video`. The exception is `FitDidNotConverge`. No valid input is
known to reach it, and a refusal that only a forced cap reaches cannot claim
otherwise. So its test drives `fit::fit_with(params)` (`pub(crate)`) with an
iteration cap of 1, and §6 says so.

### 2.4 The frames in between (AC7): `video/fill.rs`

The motion is filled in **angle space, never point space**, because points
would stretch the segments.

- `α(t)`, `φ(t)` and `θ(t)` are interpolated across the five key times by
  monotone piecewise-cubic Hermite interpolation (Fritsch & Carlson 1980,
  SIAM J. Numer. Anal. 17(2)). It never overshoots the key values; a plain
  cubic spline would push the bottom deeper than the lifter went.
- **The times sampled** are the union of `n` evenly spaced times from
  `t(Top)` to `t(TopAgain)` and the five key times, sorted. So every key
  frame is a frame, `marked: true`. Top and TopAgain coincide with the
  uniform ends, and times within 1 ms of a key time merge into it. So a
  response holds at most `n + 3` frames: 64 at the default `n = 61`.

**Every frame carries:**

- the posture;
- `Mechanics` through the new door below;
- `balance_m`, the horizontal distance of the system's centre of mass (body
  plus bar) from the mid-foot.

The lifter's posture is what they did, so it is never forced to balance. A
large `balance_m` says the marks, the lengths or the roll are off.

**The door.** SPEC-0045 rules that the source carries its assumptions:

```rust
/// A posture fitted to marks (`marked`) or filled between them. Built only
/// by `fill`.
pub struct Observed { posture: Posture, marked: bool }

pub fn analyse_observed(body: &Body, p: &Observed) -> Result<Mechanics, KernelError>;
```

Its source assumptions are:

- `SinglePosture { at: Position::Observed }`, where `Position` gains
  `Observed`;
- `FittedToMarks`;
- on filled frames, also `FilledBetweenMarks`;
- `NearSideOnMidPlane` and `PinholeCentred`;
- `CameraLevel` when no vertical was marked.

`FilledBetweenMarks` is not SPEC-0066's `InterpolatedMotion`.
`InterpolatedMotion` says a motion was invented between a setting's two
ends. `FilledBetweenMarks` says the motion is a lifter's observed one,
interpolated between frames that were measured. Different claims get
different words.

### 2.5 The model's minimum (AC8; R-0065 OQ-5): `video/least.rs`

#### 2.5.1 Well defined: the argument

**Depth.** The rep is indexed by the hip height `h`, the hip's `y` in model
metres. It is measured, and it is what "the same depth" means.

`range.rs` says to index a video comparison by knee flexion, but knee
flexion belongs to the §2.6.6 convention. The lifter's own frames have no
such convention, so `h` is used.

**One degree of freedom per depth.** Take the femur's angle `φ` as the free
variable.

- At a fixed `h`, `L_s·cos α + L_t·cos φ = h − ankle height` gives
  `α = acos((h − ankle height − L_t·cos φ) / L_s)`, on the branch
  `α ∈ [0, δ]`.
- `δ` is the lifter's dorsiflexion: a knee further forward is out of their
  reach. That bound is the lifter's own, from R-0059's input.
- `θ` is then solved by balance (SPEC-0045 §2.6.3), and the bar sits at the
  lifter's fitted `bar_on_trunk`.

So trunk lean, knee travel and the bar's place move **together**, as one
curve. R-0065 AC8 lists them as if they varied apart (§5 OQ-A).

`α` is not used as the free variable, because at a fixed `h` it gives two
branches of `φ`. The standing frame's femur even sits at `φ < 0`.

**The admissible set** at `h` is the set of `φ` for which:

- `α` lies in `[0, δ]`;
- balance has a `θ` in `[0°, 90°]`.

It is a closed set, but it may be several pieces. The balance function is
monotone on the `φ ≥ 0` branch only while `tan α·|cot φ| < a/c`, which is
about 1.07 under load: realistic, but not guaranteed. So the search covers
every piece the scan finds.

**What is minimised:** `|M_j(h, φ)|`. Moments are signed (SPEC-0066 §2.1.3),
and a demand is a magnitude.

- `|M_j|` is continuous on a closed, bounded set.
- So if the set is non-empty, its minimum exists (Weierstrass).
- If the set is empty, this body cannot hold that depth in balance at that
  load, and the frame's `least` is `None` (§2.5.3).

**Trunk ranges.** The lifter's fitted trunk may sit in `[−10°, 90°]`
(§2.3.6), which allows for marking noise around upright. The minimum's
trunk is held to SPEC-0045's `[0°, 90°]`. The asymmetry is deliberate: one
is an observation, the other a solve.

**Over the rep.** A quasi-static model couples no frame to the next, so the
choices at each depth are independent, and

```text
P*_j = max over h ( min over φ |M_j(h, φ)| )
```

is the least peak any balanced path through those depths can have. `P*_j`
is unique.

The minimum is **pointwise**: `φ*(h)` may jump from one local minimum to
another between frames. So the least figure is not a movement anyone could
perform continuously. The screen shows it frame by frame and says so (§2.7).

**Ties.** The minimiser set is closed, and two values within 1e-9 N·m count
as tied. Among tied values, take the `φ` closest to the lifter's own at that
depth, then the smaller `φ`. One value remains, so the reported change is
the smallest change from what the lifter did. `widest_at` ties go to the
earlier frame.

#### 2.5.2 Computation

At each frame's `h`:

1. Scan `φ` on 256 steps over `[−90°, 180°]`, keeping only the steps that
   are admissible (`|cos α| ≤ 1`, `α ∈ [0, δ]`, a balancing `θ`). **One kernel call per step gives
   all four moments**, along with whether balance has a `θ` in range.
2. Bisect each piece's ends to 1e-9 rad.
3. Per joint, refine the best grid point with golden-section search to
   1e-6 rad.

`|M_j|` has a kink where `M_j` crosses zero, so it is not smooth there.
Golden section needs only a bracketed minimum, and the grid supplies the
bracket. The stated assumption is that no two local minima of `|M_j|` lie
closer than one step. That is the same kind of claim as `SCAN_STEPS` in
`range.rs`.

**Cost.** 64 frames × (256 + about 4 × 30) ≈ 24,000 kernel calls. This is
measured in 65-c against a target under 300 ms on the container.

#### 2.5.3 What is reported (AC8)

```rust
pub struct JointGap {
    pub joint: Joint,
    pub lifter_peak: NewtonMetres,       // max over frames of |M_j|
    pub least_peak: Option<NewtonMetres>, // P*_j over the feasible depths; None only if none is
    pub gap: Option<NewtonMetres>,       // lifter − least, signed
    pub gap_pct: Option<f64>,
    pub widest_at: Option<FrameIndex>,   // where |M_j| exceeds that depth's least the most
    pub change: Option<Change>,          // least − lifter at widest_at
}

pub struct Change { pub trunk_deg: f64, pub knee_forward_cm: f64, pub bar_over_midfoot_cm: f64 }
```

**Depths with no balanced posture** are listed in
`infeasible_frames: Vec<FrameIndex>`, and `P*_j` is taken over the rest. If
a lifter's bottom is past their stated dorsiflexion, only that depth leaves
the game, not the whole joint. The screen names those frames (§2.7).

**The gap can be negative.** The lifter's frames are never exactly
balanced, so their posture is not in the admissible set, and a frame can sit
below the least. When it does, the gap is reported with its sign, and the
frame's `balance_m` says why. It is never clamped.

**Least postures.** For the game, every frame carries `least: { hip, knee,
ankle, lumbar }`, each an `Option<Posture>`. At 64 frames that is at most
256 postures, about 45 kB of JSON with the pixels.

### 2.6 The endpoint (AC4 to AC8, AC13, AC14): `api/biomech`

**`POST /biomech/squat/video`.**

- It is authenticated and stateless.
- **It logs nothing from the body.** This is tested the way
  `api/tests/biomech.rs` (`the_body_is_never_logged`) does: recognisable
  numbers sent down the valid path, the `JsonRejection` path and the refusal
  path, then absent from the captured tracing, with a positive-control
  marker.

**The request** is its own struct with `#[serde(deny_unknown_fields)]`. It
repeats SPEC-0059's fields rather than flattening `RangeRequest`, because
serde ignores `deny_unknown_fields` under `flatten`.

```json
{
  "height_m": 1.78, "mass_kg": 77.0, "thigh_m": null, "shank_m": null, "trunk_m": null,
  "dorsiflexion_deg": 29.0, "bar_kg": 84.0, "frames": 61,
  "video": { "width_px": 1080, "height_px": 1920 },
  "plate": { "width_px": 300, "height_px": 304 },
  "vertical": { "from": [96, 200], "to": [98, 1500] },
  "key_frames": [
    { "key": "top", "t_s": 0.40, "ankle": [512, 1700], "knee": [540, 1480],
      "hip": [470, 1230], "shoulder": null, "bar": [505, 760] }
  ]
}
```

- An unknown field such as `video_bytes` or `uri` gets `400`. That is the
  server's half of AC2.
- An invalid field gets `400 validation` naming it, for example
  `key_frames[2].hip`.

**The response** is always `200` for a well-formed request, tagged like
SPEC-0059's `end`:

```json
{ "kind": "analysis",
  "fit": { "m_per_px": 0.00094, "roll": { "measured_deg": 1.2 }, "bar_push": 1.27,
           "bar_on_trunk": 0.97,
           "frames": [ { "key": "top", "residual_m": 0.011,
                         "worst": { "landmark": "hip", "residual_m": 0.019 } } ] },
  "frames": [ { "t_s": 0.40, "marked": true, "posture": {}, "mechanics": {},
                "balance_m": 0.012, "image_px": {}, "least_image_px": {}, "least": { "hip": {}, "knee": {}, "ankle": null, "lumbar": {} } } ],
  "gaps": [ { "joint": "knee", "lifter_peak": 182.0, "least_peak": 151.5, "gap": 30.5,
              "gap_pct": 0.168, "widest_at": 31,
              "change": { "trunk_deg": 6.5, "knee_forward_cm": -3.1, "bar_over_midfoot_cm": 0.4 } } ],
  "table_lengths": ["trunk"], "assumptions": [] }
```

A refusal looks like this:

```json
{ "kind": "refusal", "reason": "segment_mismatch", "key": "bottom", "segment": "thigh", "ratio": 1.22 }
```

### 2.7 The app (AC1 to AC3, AC9 to AC12): `mobile/lib/src/features/squat_video/`

**Entry (AC1).** `SquatCheck` gains *Compárate con tu video*, for modelled
exercises only. Today that is the squat.

**Two new dependencies**, each with the alternative it beat (§5 OQ-C):

- **`image_picker`** (`pickVideo`, gallery or camera), from the Flutter team,
  for Android, iOS and the web. On the web it gives an object URL, so the
  bytes stay in the browser.
  - Rejected: `file_picker`, which on the web reads the file into memory as
    bytes.
- **`video_player`** (Flutter team), for playback and seeking.
  - Rejected: `media_kit`, which ships libmpv just to play and seek.
  - **Web risk:** an iPhone's HEVC video does not play in Chrome or Firefox.
    The app detects the failed load and says *Este formato no se reproduce
    en el navegador; grábalo en «Más compatible» o desde Android*. 65-d tests
    that path with a fake controller.

**Marking (AC3).**

- **Five steps,** one per key frame: *Arriba*, *Bajando, a la mitad*,
  *Abajo*, *Subiendo, a la mitad*, *Arriba otra vez*.
- **On each step** the lifter scrubs in 1/30 s steps (`video_player` gives
  no frame rate, so this is a time step, not a frame), then taps ankle,
  knee, hip, shoulder (or *no se ve*) and bar, in that order.
- **Every point can be dragged** afterwards.
- **Optional, once per video:** *El disco* (four edges) and *Un poste
  vertical* (two taps).
- **Submitting.** A progress row shows what is missing, and *Enviar* stays
  disabled until all five frames are marked.
- **Coordinates.** Taps map to video pixels through the player's fitted
  box.

**Request (AC2, the client's half).** The request is built from the marks
only. A widget test captures it through a fake client and asserts:

- the keys are exactly the ones specified;
- no value is a path, a URI or base64.

**Overlay (AC9).**

- **The figure.** A `CustomPaint` over the video draws the frame's points as
  the server sends them in video pixels (`image_px`, and `least_image_px`
  for the minimum). The server maps them through `image_of`, so the camera's
  math lives in one place and the app only draws (AC13).
- **Between frames** the overlay is interpolated for display only (AC13).
- **Readouts and moment bars** are SPEC-0059's.

**The game (AC10).**

- **Joint chips:** *Cadera*, *Rodilla*, *Tobillo*, *Lumbar*.
- ***Mínimo*** draws that joint's least posture as an outlined second
  figure, frame by frame, with the note *el mínimo se calcula cuadro por
  cuadro; no es un movimiento continuo*. A frame without one reads *a esta
  profundidad no hay postura en equilibrio*.
- ***Ir al mayor*** seeks to `widest_at`.
- **The change** reads, for example, *Inclina el tronco 6,5° más · rodilla
  3,1 cm atrás · barra 0,4 cm adelante*. All its numbers are the server's.

**Caveats (AC11).** SPEC-0059's, plus:

- *Solo se midieron los 5 cuadros que marcaste; los demás se rellenan.*
- per marked frame, *a N cm del ajuste*;
- *De lado solo se ve el plano lateral: el ancho de pies y el ángulo del pie
  no se miden.*
- *El pie es el del modelo, no el tuyo.*
- *Supusimos el teléfono derecho*, only without a vertical.

**AC12.** The copy goes through the literal-string guard (R-0061 1a) and
SPEC-0059's forbidden-word test.

### 2.8 Privacy (AC14)

R-0024's inventory (§3) gains one row: *squat video marks and body
measurements: processed, not stored, not logged*. The video gets no row,
because it never reaches the server. The row rides in 65-c's tracking
commit. R-0024 stays Draft; the row is an inventory fact.

## 3. Code outline

```rust
// core::biomech::video
pub fn analyse_video(
    body: &Body, bar_kg: Option<LoadKg>, ankle: Dorsiflexion,
    marks: &Marks, frames: FrameCount,
) -> Result<Result<VideoAnalysis, VideoRefusal>, KernelError> {
    let fit = match fit::fit(body, marks)? { Ok(f) => f, Err(r) => return Ok(Err(r)) };
    let observed = fill::fill(body, &fit, frames);
    let analysed: Vec<Frame> = observed.iter()
        .map(|o| frame(body, bar_kg, o)).collect::<Result<_, _>>()?;
    let least = least::per_joint(body, bar_kg, ankle, fit.bar_on_trunk, &analysed)?;
    Ok(Ok(VideoAnalysis { fit, frames: analysed, least }))
}

// core::biomech::video::least — the pure search, tested on its own
pub(crate) fn least_on(pieces: &[(f64, f64)], f: impl Fn(f64) -> f64, near: f64) -> Option<f64>;
```

The outer `Result` is the kernel's cross-check: a bug, answered with `500`.
The inner one is the lifter's answer. This is SPEC-0066's split.

## 4. Non-goals

- **Automatic pose.** That is R-0044, on the phone (ADR 0002).
- **Deadlift and bench.** They wait for R-0062 and R-0063.
- **Saving marks.** R-0065 OQ-2 keeps it out of v1.
- **What a side view cannot give:** a front view, stance width, the lifter's
  own foot.
- **Accelerations.**
- **Fitting yaw, pitch or roll.** Yaw and pitch are checked (§2.3.4); roll
  is measured or assumed (§2.3.3).
- **Fixtures from a third-party video.** The fixtures are synthetic (§6).
  A real-video check uses the owner's own video and keeps only its points.

## 5. Open questions

- **OQ-A. AC8's wording.** Proposal: "varying the femur's angle, with the
  knee's travel, the trunk lean and the bar's place that follow from the
  depth and balance", and "per joint, the posture at each depth that asks
  the least of that joint". No behaviour changes.
- **OQ-B. The thresholds.** All are proposals, unsourced, and shown on
  screen as model settings:
  - the plate ratio within `[0.966, 1.035]` (15°);
  - segments within ±15%;
  - a frame's RMS under 4 cm;
  - the trunk within `[−10°, 90°]`.

  They are tuned with the owner's own video once 65-d runs.
- **OQ-C. Two mobile dependencies,** `image_picker` and `video_player`
  (§2.7).
- **OQ-D. The vertical.** Make the rack-post taps required, or keep them
  optional with `CameraLevel` assumed? Proposal: optional, with the caveat
  on screen. Almost every rack has a post in view, and the guide asks for
  one. Under pitch, a post far from the frame's centre leans in the image
  and biases `ρ`. The guide asks for the post nearest the lifter.

## 6. Acceptance criteria

**The oracle is a 3D pinhole written in the test**, independent of
`image_of`:

- Take a SPEC-0045 range posture for a known body.
- Place its points in 3D: the near hip and knee 0.09 m off the mid-plane,
  the shoulder 0.18 m, the plate's centre 0.8 m.
- Put a camera at 2 m, 3 m and 5 m, with roll 0° and 4°, the principal
  point at the frame's centre, and a 0.3 m vertical post 1 m behind the
  lifter.
- Project, round to pixels, and optionally add seeded ±3 px noise.

The fit's own map never generates its own test data.

**Core, 65-a1 and 65-a2:**

- [ ] `squat::squat_at` (on `kernel::planar_chain_points`) equals `squat::pose` to 1e-12 m over a grid of
  angles. `image_of` with `k = 1` is the motor similarity.
- [ ] **Fit, exact data.** Noise-free marks recover, at every distance and
  both rolls (with the vertical):
  - `s` to 1%;
  - the angles to 0.5°;
  - `bar_on_trunk` to 0.02;
  - each frame's residual within the near-side bound of §2.3.2.

  (AC5)
- [ ] **Fit, noisy.** With ±3 px noise the recovery stays within stated
  bounds, and the residuals are reported and positive. (AC5)
- [ ] **Roll unmeasured.** With a 4° roll and no vertical, the fit converges
  under `CameraLevel` and the assumption is listed. The test asserts the
  documented bias (θ off by about 4°), so the caveat is shown to matter.
- [ ] **Hidden shoulder.** With every shoulder `None`, `θ`, `k_bar` and
  `bar_on_trunk` are still recovered. The same holds with one shoulder
  hidden.
- [ ] **Every refusal through `analyse_video`, in §2.3.6's order:**
  - frames swapped → `OutOfOrder`;
  - plate 300×340 → `NotSideView`;
  - thigh +25% → `SegmentMismatch`;
  - one frame from another body → `PoorFit`;
  - trunk past horizontal → `TrunkPastHorizontal`.

  `FitDidNotConverge` is reached through `fit_with` with a cap of 1. When
  two refusals apply, the earlier one wins. (AC6)
- [ ] **Each `Marks::new` rule rejects its case.** (AC4)
- [ ] The Cholesky solve passes its own tests: a known SPD system, and a
  singular one, which is an `Err`.

**Core, 65-b1 and 65-b2:**

- [ ] **Fill.**
  - Key frames are present and `marked: true`.
  - Filled angles stay within their neighbours' range.
  - Segment lengths are exact.
  - Frame count is `n + 3` at most, and near-coincident times merge.

  (AC7)
- [ ] **Moments match R-0045.** `analyse_observed` on a range posture
  matches `analyse_range` to 1e-9 N·m. The assumptions differ exactly in
  the source set (§2.4). (AC15)
- [ ] **No gap at the minimum.** `least::per_joint` over frames that are
  themselves each depth's least posture for joint `j` gives `gap_j` within
  0.5 N·m of zero. (AC15)
- [ ] **The minimum is a minimum.** No sampled admissible `φ` beats the
  reported least by more than 1e-6 N·m, for every joint and frame. (AC8)
- [ ] **Search unit tests.** `least_on` over constructed functions:
  - two pieces, where the minimum lies in the second;
  - a symmetric tie, which picks the side nearer `near`;
  - an empty set, which gives `None`.
- [ ] A depth with no balanced posture gives `least: None` and a `None`
  `least_peak`.

**API, 65-c:**

- [ ] **Validation.** A valid request answers `200 analysis`. Each invalid
  field answers `400` naming it. No session answers `401`. `video_bytes`
  answers `400`. (AC2, AC4, AC15)
- [ ] **Refusals.** Each refusal answers `200 refusal`. (AC6)
- [ ] **Nothing logged,** on all three paths, with a positive control.
  (AC14)
- [ ] **Cost.** A 61-frame request is measured against the 300 ms target,
  and the number goes in the PR.

**App, 65-d and 65-e:**

- [ ] **Marking.** Taps, drags and *no se ve* work. *Enviar* stays disabled
  until all five frames are marked. A video that fails to load shows the
  format message. (AC3)
- [ ] **The request** has exactly the specified keys, and no path, URI or
  base64. (AC2)
- [ ] **The overlay** sits at the mapped points (golden test), and the bar
  is drawn with `k_bar`. (AC9)
- [ ] **The game.** *Mínimo* draws that joint's least posture. *Ir al
  mayor* seeks. The change is built from the response. A frame with no
  least shows its note. (AC10)
- [ ] **Text.** Every caveat is shown, and no forbidden word appears.
  (AC11, AC12)
- [ ] **Refusals.** A refusal's message names the frame and the reason.
  (AC6)
- [ ] **E2E.** The `qa` agent owns the end-to-end test. (AC15)

### Slices

Each slice is its own PR, with its tests written first.

| Slice | What | Size |
|---|---|---|
| **65-a1** | `squat.rs` bar parameter and `squat_at`; `kernel::planar_chain_points`, `image_of`; `video::marks`; the Cholesky | ~350 |
| **65-a2** | `video::fit`: LM, roll from the vertical, the refusals, the 3D-pinhole oracle | ~450 |
| **65-b1** | `Position::Observed`, the new assumptions, `analyse_observed`, `video::fill` | ~300 |
| **65-b2** | `video::least`, `least_on`, `analyse_video` | ~400 |
| **65-c** | the endpoint, validation, no-log, cost; the R-0024 inventory row | ~300 |
| **65-d** | app: entry, picking, player, marking, request | ~500 |
| **65-e** | app: overlay, readouts, game, caveats, refusals; qa e2e; tracking | ~450 |

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-17 | The figure fitted is the kernel's garust tree by angle, and the image map is a garust motor with a pinhole push off the plane. Both live in `kernel.rs`. The scale is fitted per video. | Owner: the scale depends on how near or far the video is, and the projections are geometric algebra. Under a pinhole, a plane parallel to the image is a similarity. ADR 0001 keeps garust behind `kernel.rs`. |
| 2026-12-17 | `kernel.rs` gains only generic primitives (a planar chain by angle, the plane camera). `squat_at` lives in `squat.rs`. The server sends the overlay's pixels. | Architect re-review: dependencies point inward, and the camera's math has one copy. |
| 2026-12-17 | Roll is measured from a marked vertical, or assumed level and stated as such. It is never fitted. | Architect: with the ankle pinned and no floor mark, roll is not identifiable, yet it rotates gravity. |
| 2026-12-17 | The plate is used for its aspect ratio only, checked both ways. The bar mark is pushed from the principal point by a fitted `k_bar`. | The plate sits about 0.8 m nearer, so it images about 30% larger. Yaw narrows it and pitch flattens it. |
| 2026-12-17 | The minimum is per joint, per depth, over the femur's angle, of the moment's magnitude: `P*_j = max_h min_φ |M_j|`. It is pointwise, may be empty, and the gap is signed. | Quasi-static frames are independent, so the min–max separates. `α` has two branches at a fixed depth. Moments are signed. The lifter's frames are not exactly balanced. Answers R-0065 OQ-5 (architect review). |
| 2026-12-17 | Synthetic marks from an independent 3D pinhole are the oracle. No fixture comes from a third-party video. | A known input checks the fit without being circular. A stranger's video has an unknown load, body and camera, and is not ours to copy. |
| 2026-12-17 | The shoulder may be hidden; ankle, knee, hip and bar are required. | The reference video's camera sits on the bar's axis. |

## Changelog

- 2026-12-17: created (Draft) by the main session.
- 2026-12-17: revision 2. The architect's review (REJECT, six blocking
  findings) is applied:
  - roll is measured or assumed, not fitted;
  - `k_bar` pushes from the principal point;
  - the minimum is over `φ`, of `|M_j|`, with the dorsiflexion bound;
  - the bar's place on the trunk becomes a `squat.rs` parameter;
  - forward kinematics and the camera live in `kernel.rs`;
  - the should-fixes on dual numbers, the plate check, key frames in the
    sampling, the signed gap, the refusal order, the door's `Position`, the
    oracles, the API's serde and the slicing.
- 2026-12-17: revision 3. The architect's re-review (ACCEPT WITH CHANGES) is
  applied:
  - the kernel holds generic primitives only;
  - `squat_at` takes `bar_kg`;
  - infeasible depths are listed, not fatal;
  - the server sends the overlay's pixels;
  - the shoulder against the leg's plane is the near-side error;
  - `φ` is scanned over `[−90°, 180°]`;
  - `n + 3` frames;
  - the vertical's tap order and the pitch caveat.
