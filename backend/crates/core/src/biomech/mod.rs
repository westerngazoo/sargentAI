//! R-0045 / SPEC-0045 — lift biomechanics: the moment at each joint of a
//! posture, and (slice B) how it moves when the lifter changes something.
//!
//! The model consumes a [`Posture`] — joint positions in **metres**, sagittal
//! plane, plus where the external load acts — and never knows what produced
//! it (SPEC-0045 §2.1, `Model × Source`): in v1 the parametric [`baseline`]
//! solve; later, the R-0044 keypoint series through a scale bridge. Pure — no
//! I/O, no model, no clock, no randomness (R-0045 AC15).
//!
//! Slice A (SPEC-0045 §2.10): the anthropometric table, the static chain
//! (since SPEC-0066 slice 66-a2, the garust kernel's tree), the lumbar row, the baseline squat solve with the
//! system-COM balance constraint, and the two rejections reachable without
//! knobs.
//!
//! ## Coordinate space (SPEC-0045 §2.1) — load-bearing
//!
//! `+x` toward the toes, `+y` up, origin on the mid-foot line at floor level.
//! Every lever arm is a difference of `x` in this space.
//!
//! ## Sign convention, stated once (SPEC-0045 §2.4.1)
//!
//! A moment is reported as the moment **resisting extension**: positive means
//! the extensors are loaded, negative means the load is assisting extension —
//! a real state, never flattened by `.abs()`. The raw coordinate sum flips
//! sign at the knee on a zig-zag chain, so the orientation is applied in
//! exactly one module, `kernel`, by its `flexion_dir × side` mapping
//! (SPEC-0066 §2.1.3). Generalized for every joint: **positive when the loads
//! tend to flex the joint**, so its extensors resist; negative, its flexors
//! do. [`Joint::resisting`] names the group from the sign.
//!
//! ## What stays out of the type system on purpose
//!
//! No `Muscle` type exists and none may be added (R-0045 AC5): a joint moment
//! is attributed to the group that resists it, and the split across the
//! muscles crossing a joint is indeterminate without a musculoskeletal model.
//! Nothing here says *risk*, *danger*, *safe* or *injury* (AC14): the output
//! describes load distribution, not risk.

#[cfg(test)]
mod tests;

mod analysis;
mod anthro;
// Crate-visible so the exercise library builds its own trees (SPEC-0066
// §2.5); still the only module that imports garust (ADR 0001).
pub(crate) mod kernel;
mod range;
mod segments;
mod squat;

use serde::{Deserialize, Serialize};

use crate::workout::LoadKg;

pub use analysis::{
    analyse_baseline, Assumption, JointMoment, LoadBasis, Mechanics, Position, ResistingGroup,
    Root, Uncertainty, COM_PLACEMENT_SPREAD_M, L5S1_PLACEMENT_SPREAD_M,
};
pub use anthro::{
    scale, Body, Length, MeasuredLengths, Segment, Table, Verification, WINTER, WINTER_VERIFICATION,
};
pub use kernel::KernelError;
pub use range::{squat_range, FrameCount, RangeEnd, RangeFrame, SquatRange};
pub use segments::ChainSegment;
pub use squat::{
    baseline, baseline_mechanics, body_moment, joint_moment, Baseline, ANKLE_BEHIND_MID_FOOT,
    HIGH_BAR,
};

/// Standard gravity, m·s⁻². One constant for the whole model (SPEC-0045 §2.2):
/// `kernel` hands it to garust as each weight's gravity vector, the API's
/// lever arithmetic uses it for the bar's term, and the pushdown turns its
/// stack into a cable's tension with it. The balance solve needs no
/// `g`: it balances `Σ m·x`.
pub const G: f64 = 9.81;

/// Where L5/S1 sits on the trunk line, as a fraction of hip → shoulder.
///
/// **Derived from the table, not chosen** (SPEC-0045 §2.5). Winter gives no
/// L5/S1 placement, but it does give the lumped HAT row — same mass, same
/// line, its own centre of mass — so the split must reproduce it. Solving
/// that identity for the one placement the table does not supply gives this
/// value, and `hat_row_is_reproduced_by_the_split` is the claim that keeps it
/// honest.
///
/// The draft's `0.10` was a convention nobody had checked, and it was wrong:
/// it put L5/S1 5 cm above the greater trochanter and left the split's centre
/// of mass at 0.539 of the trunk line against the table's own 0.626 — a 16%
/// error in every hip moment the model produced. At this value the split and
/// the lump agree to 0.2%, and L5/S1 lands 13.5 cm above the trochanter for a
/// 1.75 m lifter, which is where it belongs.
///
/// The L4-L5 segment boundary is taken as the same point, the mismatch
/// absorbed into the [`Uncertainty::l5s1_placement`] spread.
pub const L5S1_UP_THE_TRUNK: f64 = 0.267_425_301;

/// Metres. A newtype so a lever arm cannot be mistaken for a ratio, a pixel or
/// a count (SPEC-0045 §3, architect finding 22).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Metres(pub f64);

/// Newton-metres, **signed** — the moment resisting extension (SPEC-0045
/// §2.4.1). Positive: the extensors are loaded.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NewtonMetres(pub f64);

/// Weight-bearing ankle dorsiflexion. With the foot flat this **is** the
/// shank's angle from vertical — the same angle from the same neutral — which
/// is why the baseline's shank angle is a property of the lifter rather than a
/// convention to pick (SPEC-0045 §2.6.1.1).
///
/// It is a **required** input to [`baseline`]: `core::biomech` commits no
/// population default, because an uncited one would be an invented constant and
/// no sum claim could catch it. A caller with no measurement must decide for
/// itself what to tell the user.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Dorsiflexion {
    degrees: f64,
}

impl Dorsiflexion {
    /// `None` outside `0°..=90°`, the geometric domain of a shank angle from
    /// vertical — not a claim about any ankle. Slice B gives the out-of-domain
    /// case a typed home when dorsiflexion becomes a knob
    /// (`Rejection::OutOfRange`); until then there is one reason and the caller
    /// owns the message.
    #[must_use]
    pub fn from_degrees(degrees: f64) -> Option<Self> {
        (degrees.is_finite() && (0.0..=90.0).contains(&degrees)).then_some(Self { degrees })
    }

    /// The angle in degrees, as it was measured and as coaching reports it.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.degrees
    }

    /// `sin δ` — the shank's forward reach per metre of shank.
    pub(super) fn sin(self) -> f64 {
        self.degrees.to_radians().sin()
    }
}

/// A point in the sagittal plane, metres. `+x` toward the toes, `+y` up,
/// origin on the mid-foot line at floor level (SPEC-0045 §2.1).
///
/// `Serialize` so the points reach a reel or a client without anyone
/// recomputing where the knee is (SPEC-0045 §2.6.6).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Point {
    /// Horizontal, toward the toes.
    pub x: Metres,
    /// Vertical, up from the floor.
    pub y: Metres,
}

/// The external load, with the point it acts at. A bar with no position is
/// unrepresentable (SPEC-0045 §2.1, architect finding 9), and a bar with an
/// impossible mass is too: [`LoadKg`] is the crate's validated load, finite
/// and within `(0, 1000]`. Without it a negative bar solved to a plausible
/// posture, with the physics rejections standing in by accident for what is a
/// type error.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Load {
    /// Mass on the bar.
    pub kg: LoadKg,
    /// Where it acts.
    pub at: Point,
}

/// A posture the model can load: the four joint centres it needs, in metres,
/// and where the load acts. Produced by the v1 [`baseline`] solve or, later,
/// by a measurement; the model does not care which (SPEC-0045 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Posture {
    /// Ankle joint centre.
    pub ankle: Point,
    /// Knee joint centre.
    pub knee: Point,
    /// Hip joint centre (greater trochanter).
    pub hip: Point,
    /// Shoulder (glenohumeral) — the top of the trunk line.
    pub shoulder: Point,
    /// `None` is bodyweight-only; `Some` carries both the mass and where it is.
    pub load: Option<Load>,
}

impl Posture {
    /// Where joint `j` is. Ankle, knee, hip and shoulder are the posture's
    /// own points; L5/S1 is placed on the trunk line above the hip by the
    /// SPEC-0045 §2.5 convention. `None` for the elbow: the squat's arms are
    /// one lumped segment with no elbow (SPEC-0045 §2.4.2).
    #[must_use]
    pub fn at(&self, j: Joint) -> Option<Point> {
        match j {
            Joint::Hip => Some(self.hip),
            Joint::Knee => Some(self.knee),
            Joint::Ankle => Some(self.ankle),
            Joint::Lumbar => Some(self.l5s1(L5S1_UP_THE_TRUNK)),
            Joint::Shoulder => Some(self.shoulder),
            Joint::Elbow => None,
        }
    }

    /// L5/S1 placed `fraction` of the way up the trunk line. The parameter
    /// exists so the uncertainty walk can nudge the convention without a
    /// second copy of the placement rule.
    fn l5s1(&self, fraction: f64) -> Point {
        along(self.hip, self.shoulder, fraction)
    }
}

/// The point `fraction` of the way from `a` to `b`. Extrapolates beyond `b`
/// for `fraction > 1` — which is how the head & neck COM is placed on the
/// trunk line beyond the shoulder (SPEC-0045 §2.4.2).
pub(crate) fn along(a: Point, b: Point, fraction: f64) -> Point {
    Point {
        x: Metres(a.x.0 + fraction * (b.x.0 - a.x.0)),
        y: Metres(a.y.0 + fraction * (b.y.0 - a.y.0)),
    }
}

/// A joint a model reports a moment at: the squat's four (SPEC-0045 §2.8,
/// §5.3; `Lumbar` is the single L5/S1 joint of §2.5) and the arm's two
/// (SPEC-0066 §2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Joint {
    /// Hip.
    Hip,
    /// Knee.
    Knee,
    /// Ankle.
    Ankle,
    /// L5/S1, the single lumbar joint of SPEC-0045 §2.5.
    Lumbar,
    /// Elbow.
    Elbow,
    /// Shoulder (glenohumeral).
    Shoulder,
}

impl Joint {
    /// The group that resists `moment` at this joint — and nothing finer
    /// (R-0045 AC5, SPEC-0045 §2.7). It follows the sign (SPEC-0066 §2.1.3):
    /// positive, the loads tend to flex the joint and its extensors resist;
    /// negative, its flexors do. Zero counts as positive.
    #[must_use]
    pub fn resisting(self, moment: NewtonMetres) -> ResistingGroup {
        let flexing = moment.0 >= 0.0;
        match (self, flexing) {
            (Self::Hip, true) => ResistingGroup::HipExtensors,
            (Self::Hip, false) => ResistingGroup::HipFlexors,
            (Self::Knee, true) => ResistingGroup::KneeExtensors,
            (Self::Knee, false) => ResistingGroup::KneeFlexors,
            (Self::Ankle, true) => ResistingGroup::PlantarFlexors,
            (Self::Ankle, false) => ResistingGroup::Dorsiflexors,
            (Self::Lumbar, true) => ResistingGroup::SpinalErectors,
            (Self::Lumbar, false) => ResistingGroup::Abdominals,
            (Self::Elbow, true) => ResistingGroup::ElbowExtensors,
            (Self::Elbow, false) => ResistingGroup::ElbowFlexors,
            (Self::Shoulder, true) => ResistingGroup::ShoulderExtensors,
            (Self::Shoulder, false) => ResistingGroup::ShoulderFlexors,
        }
    }
}

/// The one unknown the balance equation is solved for (SPEC-0045 §2.6.3):
/// the trunk angle unless a torso angle is specified, in which case the shank
/// angle. The rule decides which rejection fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unknown {
    /// Trunk angle from vertical, θ — the baseline's unknown.
    TrunkAngle,
    /// Shank angle from vertical — the unknown when a torso angle is fixed,
    /// and the range's upright lean (SPEC-0045 §2.6.6).
    ShankAngle,
}

/// Why a requested posture was rejected (R-0045 AC9, AC13) — a closed set,
/// every variant reachable through the public solve (SPEC-0045 §2.6.4). The
/// model must not silently return numbers for a posture a human cannot hold.
///
/// Slice A carries the two variants reachable without knobs (§2.10); the
/// knobs' `OutOfRange` arrives with them in slice B and fires first, so the
/// ranges bound what the solve ever sees.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "reason")]
pub enum Rejection {
    /// The balance equation has no solution in the unknown's domain: the
    /// lifter would have to lean past horizontal (θ), or the knee would have
    /// to travel past the foot's reach (shank angle).
    DoesNotBalance {
        /// Which unknown ran out of domain.
        unknown: Unknown,
    },
    /// A solved joint angle is outside the range observed in lifting.
    ///
    /// **Unreachable in slice A**: SPEC-0045 §2.6.4 commits no limit constant
    /// until one is cited from measured squat kinematics, and a threshold
    /// nobody has sourced is not a threshold. The variant is present so the
    /// closed set does not change shape when one is.
    AnatomicallyImplausible {
        /// The joint that left its range.
        joint: Joint,
        /// The solved angle, degrees.
        angle_deg: f64,
    },
    /// The depth needs more range than the lifter has — at the baseline, more
    /// ankle dorsiflexion than they possess.
    ///
    /// This is a **finding about the lifter, not a failure of the model**:
    /// "your ankle is what stops you" is the most useful sentence available
    /// for someone whose ankles cannot reach parallel, and it beats a number
    /// for a posture they cannot hold. `needed_deg` is their own algebra
    /// (SPEC-0045 §2.6.3's `u_min`), not a comparison against a norm.
    DepthNotReachable {
        /// The joint that runs out first. At the baseline, always the ankle:
        /// it is the only joint whose range is an input.
        limiting: Joint,
        /// The least dorsiflexion at which this lift reaches this depth.
        needed_deg: f64,
        /// What the lifter has.
        available_deg: f64,
    },
}

/// Why the model gave no answer (SPEC-0066 §2.1.2): the lifter cannot be
/// placed (a [`Rejection`], a result the app shows), or the kernel's
/// cross-check failed (a modelling bug, never served; the API answers `500`).
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum ModelError {
    /// The posture is not one the lifter can hold.
    #[error("rejected: {0:?}")]
    Rejected(Rejection),
    /// Two derivations of a moment disagreed.
    #[error(transparent)]
    Kernel(#[from] KernelError),
}

impl From<Rejection> for ModelError {
    fn from(rejection: Rejection) -> Self {
        Self::Rejected(rejection)
    }
}
