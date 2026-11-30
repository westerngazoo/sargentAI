//! SPEC-0066 §2.5, slice 66-c — the dumbbell curl and the triceps pushdown:
//! their oracles by hand, their signs, their validation, and what they state.
//!
//! Every expected moment re-derives the arm from [`WINTER`]'s fractions and
//! the standard body (1.75 m, 75 kg), independently of `arm.rs`: masses
//! `fraction · M`, levers `fraction · H`, the hand's centre of mass `0.506` of
//! the hand beyond the wrist, gravity 9.81.

use super::{find, validate, ExerciseRange, Value};
use crate::biomech::{
    scale, Assumption, FrameCount, Joint, MeasuredLengths, Metres, ResistingGroup, Root, WINTER,
};

const H: f64 = 1.75;
const M: f64 = 75.0;
const G: f64 = 9.81;

/// The standard body's arm, by hand.
struct ByHand {
    upper_arm: f64,
    forearm: f64,
    /// Elbow → the hand's centre of mass: `forearm + 0.506 · hand`.
    l_fh: f64,
    /// Elbow → the forearm's centre of mass.
    d_f: f64,
    m_f: f64,
    m_h: f64,
    /// Floor → shoulder, upright: ankle height + shank + thigh + trunk.
    shoulder_y: f64,
}

fn arm() -> ByHand {
    let len = |fraction: Option<f64>| fraction.unwrap_or_else(|| panic!("a table length")) * H;
    let forearm = len(WINTER.forearm.length_fraction_of_height);
    let hand = len(WINTER.hand.length_fraction_of_height);
    ByHand {
        upper_arm: len(WINTER.upper_arm.length_fraction_of_height),
        forearm,
        l_fh: forearm + WINTER.hand.com_from_proximal * hand,
        d_f: WINTER.forearm.com_from_proximal * forearm,
        m_f: WINTER.forearm.mass_fraction * M,
        m_h: WINTER.hand.mass_fraction * M,
        shoulder_y: WINTER.ankle_height.fraction_of_height * H
            + len(WINTER.shank.length_fraction_of_height)
            + len(WINTER.thigh.length_fraction_of_height)
            + len(WINTER.trunk.length_fraction_of_height),
    }
}

fn number(key: &str, n: f64) -> (String, Value) {
    (key.to_owned(), Value::Number(n))
}

/// `id`'s range for the standard body under `values`, at `frames` frames.
fn range(id: &str, values: &[(String, Value)], frames: u16) -> ExerciseRange {
    let model = find(id).unwrap_or_else(|| panic!("{id} is in the library"));
    let valid = validate(&model.describe(), values, &[]).unwrap_or_else(|e| panic!("{e:?}"));
    let body = scale(Metres(H), M, &valid.body.lengths());
    let frames = FrameCount::new(frames).unwrap_or_else(|| panic!("frame count"));
    model
        .range(&body, &valid.body, &valid.settings, frames)
        .unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// The moment and resisting group at `joint` in frame `i`.
fn moment(r: &ExerciseRange, i: usize, joint: Joint) -> (f64, ResistingGroup) {
    let m = r.frames[i]
        .moments
        .iter()
        .find(|m| m.joint == joint)
        .unwrap_or_else(|| panic!("{joint:?} reported"));
    (m.moment.0, m.resisting)
}

fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{what}: {actual} vs {expected} (tol {tol})"
    );
}

fn angle(r: &ExerciseRange, i: usize, name: &str) -> f64 {
    r.frames[i]
        .angles
        .iter()
        .find(|a| a.name == name)
        .unwrap_or_else(|| panic!("angle {name}"))
        .deg
}

// ---------------------------------------------------------------------------
// The library
// ---------------------------------------------------------------------------

#[test]
fn the_library_serves_the_curl_and_the_pushdown() {
    let curl = find("dumbbell_curl").unwrap_or_else(|| panic!("dumbbell_curl"));
    let push = find("triceps_pushdown").unwrap_or_else(|| panic!("triceps_pushdown"));
    for d in [curl.describe(), push.describe()] {
        assert_eq!(d.joints, &[Joint::Elbow, Joint::Shoulder], "{}", d.id);
        let body: Vec<&str> = d.body.iter().map(|m| m.key).collect();
        assert_eq!(body, ["upper_arm", "forearm"], "{}", d.id);
        assert_eq!(d.pairs.len(), 1, "{}", d.id);
        assert_eq!(d.pairs[0].low, "elbow_extended_deg");
        assert_eq!(d.pairs[0].high, "elbow_flexed_deg");
        assert!(
            d.in_plan_as.is_none(),
            "{}: not in a plan before SPEC-0067",
            d.id
        );
    }
    assert_eq!(curl.describe().equipment, super::Equipment::FreeWeight);
    assert_eq!(push.describe().equipment, super::Equipment::Cable);
}

/// The plan's matching names stay inside the server (66-c, owner): the
/// served description carries no `aliases`.
#[test]
fn a_served_description_carries_no_aliases() {
    for model in super::library() {
        let json = serde_json::to_value(model.describe()).unwrap_or_else(|e| panic!("{e}"));
        assert!(json.get("aliases").is_none(), "{json}");
    }
}

// ---------------------------------------------------------------------------
// Dumbbell curl
// ---------------------------------------------------------------------------

/// Upper arm vertical, forearm horizontal, 10 kg (SPEC-0066 §2.5):
/// `τ_elbow = −g·(10·L_fh + m_f·d_f + m_h·L_fh)`, negative, so the flexors
/// resist. The upper arm hangs on the shoulder's line, so the shoulder carries
/// the same moment and its flexors resist too.
#[test]
fn the_curl_with_the_forearm_horizontal_matches_the_hand_sum() {
    let a = arm();
    // 30, 60, 90, 120, 150: frame 2 is the forearm horizontal.
    let r = range(
        "dumbbell_curl",
        &[
            number("elbow_extended_deg", 30.0),
            number("elbow_flexed_deg", 150.0),
            number("dumbbell_kg", 10.0),
        ],
        5,
    );
    assert_close(angle(&r, 2, "elbow_flexion"), 90.0, 1e-12, "frame 2 is 90°");
    let want = -G * (10.0 * a.l_fh + a.m_f * a.d_f + a.m_h * a.l_fh);
    // The literal for the standard body, beside the arithmetic.
    assert_close(want, -37.29, 0.01, "the hand sum's literal");
    let (elbow, elbow_group) = moment(&r, 2, Joint::Elbow);
    let (shoulder, shoulder_group) = moment(&r, 2, Joint::Shoulder);
    assert_close(elbow, want, 1e-9, "elbow");
    assert_close(shoulder, want, 1e-9, "shoulder");
    assert_eq!(elbow_group, ResistingGroup::ElbowFlexors);
    assert_eq!(shoulder_group, ResistingGroup::ShoulderFlexors);
}

/// The forearm hanging straight down has no lever about the elbow.
#[test]
fn the_curl_with_the_forearm_hanging_has_no_elbow_moment() {
    // Upper arm −5° (behind the shoulder), elbow flexed 5°: the forearm is
    // vertical.
    let r = range(
        "dumbbell_curl",
        &[
            number("upper_arm_deg", -5.0),
            number("elbow_extended_deg", 5.0),
            number("elbow_flexed_deg", 65.0),
        ],
        2,
    );
    assert_close(moment(&r, 0, Joint::Elbow).0, 0.0, 1e-9, "elbow");
}

/// Frames run from extended to flexed, and every frame carries the arm's
/// points and angles.
#[test]
fn the_curl_runs_from_extended_to_flexed() {
    let r = range("dumbbell_curl", &[], 41);
    assert_eq!(r.frames.len(), 41);
    assert_eq!(r.end, super::End::Complete);
    assert_close(angle(&r, 0, "elbow_flexion"), 10.0, 1e-12, "first");
    assert_close(angle(&r, 40, "elbow_flexion"), 140.0, 1e-12, "last");
    assert_close(angle(&r, 20, "upper_arm"), 0.0, 1e-12, "upper arm");
    let names: Vec<&str> = r.frames[0].points.iter().map(|p| p.name).collect();
    assert_eq!(names, ["shoulder", "elbow", "wrist", "hand", "dumbbell"]);
}

/// With the default 10 kg the flexors resist the elbow through the whole
/// range past the hanging forearm, and the moment is largest near 90°.
#[test]
fn the_curl_peaks_with_the_forearm_horizontal() {
    let r = range("dumbbell_curl", &[number("elbow_flexed_deg", 150.0)], 141);
    let elbow: Vec<f64> = (0..r.frames.len())
        .map(|i| moment(&r, i, Joint::Elbow).0)
        .collect();
    let (peak, _) = elbow
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .unwrap_or_else(|| panic!("frames"));
    assert_close(angle(&r, peak, "elbow_flexion"), 90.0, 1.0, "peak");
    assert!(
        elbow.iter().all(|m| *m < 0.0),
        "the flexors resist throughout"
    );
}

// ---------------------------------------------------------------------------
// Triceps pushdown
// ---------------------------------------------------------------------------

/// Forearm horizontal, pulley straight above the hand: `τ_elbow = T·L_fh`
/// minus the segment terms, which tend to extend the elbow (SPEC-0066 §2.5).
/// Positive: the extensors resist.
#[test]
fn the_pushdown_with_the_pulley_above_the_hand_matches_the_hand_sum() {
    let a = arm();
    let stack = 20.0;
    // Frames run flexed → extended: frame 0 is 90°.
    let r = range(
        "triceps_pushdown",
        &[
            number("elbow_extended_deg", 30.0),
            number("elbow_flexed_deg", 90.0),
            number("pulley_ahead_m", a.l_fh),
            number("pulley_height_m", 2.2),
            number("stack_kg", stack),
        ],
        2,
    );
    assert_close(angle(&r, 0, "elbow_flexion"), 90.0, 1e-12, "frame 0 is 90°");
    let t = stack * G;
    let want = t * a.l_fh - G * (a.m_f * a.d_f + a.m_h * a.l_fh);
    let (elbow, group) = moment(&r, 0, Joint::Elbow);
    assert_close(elbow, want, 1e-9, "elbow");
    assert_eq!(group, ResistingGroup::ElbowExtensors);
}

/// The cable's direction (SPEC-0066 §2.5): a pulley placed so the cable makes
/// 120° with the forearm gives `τ = T·L_fh·sin 120°` plus the segment terms.
/// A cable treated as a weight would give `−T·L_fh`; one treated as a
/// vertical pull, `T·L_fh`. Both fail here.
#[test]
fn the_pushdown_follows_the_cable_s_direction() {
    let a = arm();
    let stack = 20.0;
    let phi = 120_f64.to_radians();
    let reach = 0.8;
    let elbow_y = a.shoulder_y - a.upper_arm;
    let pulley_ahead = a.l_fh + reach * phi.cos();
    let pulley_height = elbow_y + reach * phi.sin();
    let r = range(
        "triceps_pushdown",
        &[
            number("elbow_extended_deg", 30.0),
            number("elbow_flexed_deg", 90.0),
            number("pulley_ahead_m", pulley_ahead),
            number("pulley_height_m", pulley_height),
            number("stack_kg", stack),
        ],
        2,
    );
    let t = stack * G;
    let want = t * a.l_fh * phi.sin() - G * (a.m_f * a.d_f + a.m_h * a.l_fh);
    assert_close(moment(&r, 0, Joint::Elbow).0, want, 1e-9, "elbow");
}

/// Frames run from flexed to extended (the press); the pulley is drawn.
#[test]
fn the_pushdown_runs_from_flexed_to_extended() {
    let r = range("triceps_pushdown", &[], 41);
    assert_eq!(r.end, super::End::Complete);
    assert_close(angle(&r, 0, "elbow_flexion"), 100.0, 1e-12, "first");
    assert_close(angle(&r, 40, "elbow_flexion"), 5.0, 1e-12, "last");
    let names: Vec<&str> = r.frames[0].points.iter().map(|p| p.name).collect();
    assert_eq!(names, ["shoulder", "elbow", "wrist", "hand", "pulley"]);
}

/// "My body" moves the cable's angle: a measured longer upper arm lowers the
/// hand, so the same pulley pulls at a different angle and the moment changes.
#[test]
fn the_pushdown_depends_on_the_lifter_s_arm() {
    let model = find("triceps_pushdown").unwrap_or_else(|| panic!("pushdown"));
    let d = model.describe();
    let at = |upper_arm: Option<f64>| {
        let body_in: Vec<(String, f64)> =
            upper_arm.map_or_else(Vec::new, |m| vec![("upper_arm".to_owned(), m)]);
        let valid = validate(&d, &[], &body_in).unwrap_or_else(|e| panic!("{e:?}"));
        let lengths = MeasuredLengths {
            upper_arm: upper_arm.map(Metres),
            ..MeasuredLengths::default()
        };
        let body = scale(Metres(H), M, &lengths);
        let frames = FrameCount::new(2).unwrap_or_else(|| panic!("frames"));
        let r = model
            .range(&body, &valid.body, &valid.settings, frames)
            .unwrap_or_else(|e| panic!("{e}"));
        moment(&r, 0, Joint::Elbow).0
    };
    assert!((at(None) - at(Some(0.40))).abs() > 1e-3);
}

// ---------------------------------------------------------------------------
// Both
// ---------------------------------------------------------------------------

/// What both hold under (SPEC-0066 §2.5): a fixed shoulder, no balance, one
/// arm, the grip at the hand's centre of mass, the motion interpolated; and
/// the grip's spread.
#[test]
fn both_state_their_fixed_root_and_their_spread() {
    for id in ["dumbbell_curl", "triceps_pushdown"] {
        let r = range(id, &[], 3);
        for a in [
            Assumption::FixedRoot { at: Root::Shoulder },
            Assumption::BalanceNotModelled,
            Assumption::OneArm,
            Assumption::GripAtHandCom,
            Assumption::TableDerivedMasses,
            Assumption::TableDerivedLengths,
        ] {
            assert!(r.frames[1].assumptions.contains(&a), "{id}: {a:?}");
        }
        assert!(
            r.assumptions.contains(&Assumption::InterpolatedMotion),
            "{id}"
        );
        let spreads: Vec<(&str, f64)> = r.spreads.iter().map(|s| (s.name, s.metres.0)).collect();
        assert_eq!(spreads, [("grip_placement", 0.02)], "{id}");
        for m in &r.frames[1].moments {
            assert!(
                m.uncertainty.0 > 0.0,
                "{id} {:?}: a grip nudge moves it",
                m.joint
            );
        }
    }
}

/// The used body: the two arm lengths, from the table unless measured.
#[test]
fn both_restate_the_arm_they_ran_on() {
    let a = arm();
    let r = range("dumbbell_curl", &[], 2);
    let used: Vec<(&str, f64)> = r.body.iter().map(|m| (m.key, m.value)).collect();
    assert_eq!(used.len(), 2);
    assert_eq!(used[0].0, "upper_arm");
    assert_close(used[0].1, a.upper_arm, 1e-12, "upper arm");
    assert_eq!(used[1].0, "forearm");
    assert_close(used[1].1, a.forearm, 1e-12, "forearm");
}

/// The pair names its high key; a squat-only measure is not the arm's.
#[test]
fn an_arm_request_is_validated_against_its_own_description() {
    let curl = find("dumbbell_curl")
        .unwrap_or_else(|| panic!("curl"))
        .describe();
    let broken = validate(
        &curl,
        &[
            number("elbow_extended_deg", 60.0),
            number("elbow_flexed_deg", 60.0),
        ],
        &[],
    );
    assert_eq!(broken.err().map(|e| e.field), Some("elbow_flexed_deg"));
    let ankle = validate(&curl, &[], &[("dorsiflexion_deg".to_owned(), 30.0)]);
    assert_eq!(ankle.err().map(|e| e.field), Some("dorsiflexion_deg"));
    let push = find("triceps_pushdown")
        .unwrap_or_else(|| panic!("push"))
        .describe();
    let low = validate(&push, &[number("pulley_height_m", 1.4)], &[]);
    assert_eq!(low.err().map(|e| e.field), Some("pulley_height_m"));
}
