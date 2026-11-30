//! SPEC-0066 §2.5 — the arm the curl and the pushdown share: one arm rooted
//! at a fixed shoulder, its posture at an upper-arm and an elbow angle, its
//! tree on the kernel, and the range that sweeps the elbow.
//!
//! The lifter faces `+x`, `y` up, the shoulder at its upright height (ankle
//! height + shank + thigh + trunk, the segment sums the squat's upright uses),
//! so "my body" moves where a pulley pulls from.

use super::body::{used_length, BodyMeasures, UsedMeasure};
use super::description::{Group, Parameter, ParameterKind};
use super::input::{Invalid, Values};
use super::range::{End, ExerciseRange, Frame, NamedAngle, NamedPoint, NamedSpread};
use crate::biomech::kernel::{moment_of, moments, PlanarTree, Side};
use crate::biomech::{
    Assumption, Body, FrameCount, Joint, JointMoment, KernelError, Metres, NewtonMetres, Point,
    Root, WINTER,
};

/// The grip's placement spread along the hand, metres (SPEC-0066 §2.5).
const GRIP_SPREAD_M: f64 = 0.02;

/// What every arm frame's numbers hold under.
const FRAME_ASSUMPTIONS: [Assumption; 9] = [
    Assumption::SagittalPlane,
    Assumption::QuasiStatic,
    Assumption::RigidSegments,
    Assumption::FixedRoot { at: Root::Shoulder },
    Assumption::BalanceNotModelled,
    Assumption::OneArm,
    Assumption::GripAtHandCom,
    Assumption::TableDerivedMasses,
    // The hand has no measurement path, so some length is always the table's.
    Assumption::TableDerivedLengths,
];

/// What hangs on the arm beyond its own segments, at the grip.
#[derive(Clone, Copy, Debug)]
pub(super) enum ArmLoad {
    /// A mass under gravity.
    Dumbbell {
        /// Kilograms.
        kg: f64,
    },
    /// A cable pulling toward a fixed pulley.
    Cable {
        /// The pulley, posture coordinates.
        pulley: Point,
        /// Newtons.
        tension_n: f64,
    },
}

/// The elbow's sweep: the upper arm held at one angle, the elbow moving from
/// `from_deg` to `to_deg` of flexion.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sweep {
    /// The upper arm, degrees from hanging, the elbow forward positive
    /// (shoulder flexion).
    pub(super) upper_arm: f64,
    /// Elbow flexion at the first frame, degrees from straight.
    pub(super) elbow_from: f64,
    /// Elbow flexion at the last frame, degrees.
    pub(super) elbow_to: f64,
}

/// The arm at one pair of angles.
struct ArmPosture {
    shoulder: Point,
    elbow: Point,
    wrist: Point,
    /// The hand's Winter centre of mass.
    hand: Point,
    /// Where the load attaches: the hand's centre of mass, nudged along the
    /// hand by the grip spread's corners.
    grip: Point,
}

/// Floor → shoulder with the lifter upright.
pub(super) fn shoulder_height(body: &Body) -> f64 {
    body.ankle_height() + body.shank() + body.thigh() + body.trunk()
}

/// The arm's range: every frame's points, angles, the elbow's and the
/// shoulder's moments with the grip's spread, and what they hold under.
///
/// # Errors
///
/// [`KernelError`] when a moment's two derivations disagree.
pub(super) fn arm_range(
    body: &Body,
    measures: &BodyMeasures,
    settings: &Values,
    frames: FrameCount,
    sweep: Sweep,
    load: ArmLoad,
) -> Result<ExerciseRange, KernelError> {
    let n = frames.get();
    let last = f64::from(n - 1);
    let frames = (0..n)
        .map(|i| {
            let progress = f64::from(i) / last;
            let elbow_deg = sweep.elbow_from + progress * (sweep.elbow_to - sweep.elbow_from);
            frame(body, progress, sweep.upper_arm, elbow_deg, load)
        })
        .collect::<Result<_, _>>()?;
    Ok(ExerciseRange {
        end: End::Complete,
        frames,
        settings: settings.clone(),
        spreads: vec![NamedSpread {
            name: "grip_placement",
            metres: Metres(GRIP_SPREAD_M),
        }],
        body: used_body(body, measures),
        assumptions: vec![Assumption::InterpolatedMotion],
    })
}

/// One frame: the posture, its moments and their spread.
fn frame(
    body: &Body,
    progress: f64,
    upper_arm_deg: f64,
    elbow_deg: f64,
    load: ArmLoad,
) -> Result<Frame, KernelError> {
    let at = |nudge| posture(body, upper_arm_deg, elbow_deg, nudge);
    let p = at(0.0);
    let stated = arm_moments(body, &p, load)?;
    let low = arm_moments(body, &at(-GRIP_SPREAD_M), load)?;
    let high = arm_moments(body, &at(GRIP_SPREAD_M), load)?;
    let moments = [Joint::Elbow, Joint::Shoulder]
        .into_iter()
        .zip(stated.into_iter().zip(low.into_iter().zip(high)))
        .map(|(joint, (m, (lo, hi)))| JointMoment {
            joint,
            resisting: joint.resisting(m),
            moment: m,
            uncertainty: NewtonMetres((lo.0 - m.0).abs().max((hi.0 - m.0).abs())),
        })
        .collect();
    let named = |name, at| NamedPoint { name, at };
    let load_point = match load {
        ArmLoad::Dumbbell { .. } => named("dumbbell", p.grip),
        ArmLoad::Cable { pulley, .. } => named("pulley", pulley),
    };
    Ok(Frame {
        progress,
        points: vec![
            named("shoulder", p.shoulder),
            named("elbow", p.elbow),
            named("wrist", p.wrist),
            named("hand", p.hand),
            load_point,
        ],
        angles: vec![
            NamedAngle {
                name: "upper_arm",
                deg: upper_arm_deg,
            },
            NamedAngle {
                name: "elbow_flexion",
                deg: elbow_deg,
            },
        ],
        moments,
        assumptions: FRAME_ASSUMPTIONS.to_vec(),
    })
}

/// The arm at `upper_arm_deg` and `elbow_deg`, the grip `nudge` metres along
/// the hand from its centre of mass. Pure.
fn posture(body: &Body, upper_arm_deg: f64, elbow_deg: f64, nudge: f64) -> ArmPosture {
    // Hanging is −y; flexing turns counter-clockwise (SPEC-0066 §2.1.3).
    let hanging = |deg: f64| {
        let r = deg.to_radians();
        (r.sin(), -r.cos())
    };
    let shoulder = pt(0.0, shoulder_height(body));
    let upper = hanging(upper_arm_deg);
    let fore = hanging(upper_arm_deg + elbow_deg);
    let elbow = ahead(shoulder, upper, body.upper_arm());
    let wrist = ahead(elbow, fore, body.forearm());
    let hand_com = WINTER.hand.com_from_proximal * body.hand();
    ArmPosture {
        shoulder,
        elbow,
        wrist,
        hand: ahead(wrist, fore, hand_com),
        grip: ahead(wrist, fore, hand_com + nudge),
    }
}

/// The elbow's and the shoulder's moments, from the kernel.
fn arm_moments(
    body: &Body,
    p: &ArmPosture,
    load: ArmLoad,
) -> Result<[NewtonMetres; 2], KernelError> {
    let mut tree = PlanarTree::new();
    let shoulder = tree.link(None, p.shoulder);
    tree.report(shoulder, Joint::Shoulder, Side::Anatomical);
    let upper_com = lerp(p.shoulder, p.elbow, WINTER.upper_arm.com_from_proximal);
    tree.weight(shoulder, upper_com, body.mass_of(&WINTER.upper_arm));
    let elbow = tree.link(Some(shoulder), p.elbow);
    tree.report(elbow, Joint::Elbow, Side::Anatomical);
    let forearm_com = lerp(p.elbow, p.wrist, WINTER.forearm.com_from_proximal);
    tree.weight(elbow, forearm_com, body.mass_of(&WINTER.forearm));
    tree.weight(elbow, p.hand, body.mass_of(&WINTER.hand));
    match load {
        ArmLoad::Dumbbell { kg } => tree.weight(elbow, p.grip, kg),
        ArmLoad::Cable { pulley, tension_n } => tree.cable(elbow, p.grip, pulley, tension_n),
    }
    let all = moments(&tree)?;
    Ok([
        moment_of(&all, Joint::Elbow)?,
        moment_of(&all, Joint::Shoulder)?,
    ])
}

/// A motion angle in degrees, a whole-degree step.
pub(super) fn degrees(key: &'static str, min: f64, max: f64, default: f64) -> Parameter {
    Parameter {
        key,
        group: Group::Motion,
        kind: ParameterKind::Number {
            unit: "deg",
            min,
            max,
            step: 1.0,
            default: Some(default),
        },
    }
}

/// The validated number for `key`: absent only when `settings` were not
/// validated against this description, a programming error.
pub(super) fn setting(settings: &Values, key: &'static str) -> Result<f64, Invalid> {
    settings.number(key).ok_or(Invalid { field: key })
}

/// The arm the range ran on: each length measured or from the table.
fn used_body(body: &Body, measures: &BodyMeasures) -> Vec<UsedMeasure> {
    vec![
        used_length(measures, "upper_arm", body.upper_arm()),
        used_length(measures, "forearm", body.forearm()),
    ]
}

fn ahead(from: Point, (dx, dy): (f64, f64), length: f64) -> Point {
    pt(from.x.0 + dx * length, from.y.0 + dy * length)
}

fn lerp(a: Point, b: Point, fraction: f64) -> Point {
    pt(
        a.x.0 + fraction * (b.x.0 - a.x.0),
        a.y.0 + fraction * (b.y.0 - a.y.0),
    )
}

fn pt(x: f64, y: f64) -> Point {
    Point {
        x: Metres(x),
        y: Metres(y),
    }
}
