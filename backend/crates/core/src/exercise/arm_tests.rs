//! SPEC-0066 §2.5, slice 66-c — the dumbbell curl and the triceps pushdown:
//! their oracles by hand, their signs, their validation, and what they state.
//!
//! Every expected moment re-derives the arm from [`WINTER`]'s fractions and
//! the standard body (1.75 m, 75 kg), independently of `arm.rs`: masses
//! `fraction · M`, levers `fraction · H`, the hand's centre of mass `0.506` of
//! the hand beyond the wrist, gravity 9.81. [`hand_curl`] and
//! [`hand_pushdown`] are the closed forms at any pair of angles; the named
//! oracles beside them carry their literals.

use super::{find, library, validate, End, Equipment, ExerciseRange, Group, ParameterKind, Value};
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
    /// Shoulder → the upper arm's centre of mass.
    d_u: f64,
    /// Elbow → the hand's centre of mass: `forearm + 0.506 · hand`.
    l_fh: f64,
    /// Elbow → the forearm's centre of mass.
    d_f: f64,
    m_u: f64,
    m_f: f64,
    m_h: f64,
    /// Floor → shoulder, upright: ankle height + shank + thigh + trunk.
    shoulder_y: f64,
}

fn arm() -> ByHand {
    let len = |fraction: Option<f64>| fraction.unwrap_or_else(|| panic!("a table length")) * H;
    let upper_arm = len(WINTER.upper_arm.length_fraction_of_height);
    let forearm = len(WINTER.forearm.length_fraction_of_height);
    let hand = len(WINTER.hand.length_fraction_of_height);
    ByHand {
        upper_arm,
        forearm,
        d_u: WINTER.upper_arm.com_from_proximal * upper_arm,
        l_fh: forearm + WINTER.hand.com_from_proximal * hand,
        d_f: WINTER.forearm.com_from_proximal * forearm,
        m_u: WINTER.upper_arm.mass_fraction * M,
        m_f: WINTER.forearm.mass_fraction * M,
        m_h: WINTER.hand.mass_fraction * M,
        shoulder_y: WINTER.ankle_height.fraction_of_height * H
            + len(WINTER.shank.length_fraction_of_height)
            + len(WINTER.thigh.length_fraction_of_height)
            + len(WINTER.trunk.length_fraction_of_height),
    }
}

/// The curl's (elbow, shoulder) moments by hand, upper arm `a` and elbow `e`
/// degrees: every load hangs, so each lever is a horizontal distance.
fn hand_curl(a_deg: f64, e_deg: f64, kg: f64) -> (f64, f64) {
    let h = arm();
    let (sa, sae) = (a_deg.to_radians().sin(), (a_deg + e_deg).to_radians().sin());
    let beyond_elbow = h.m_f * h.d_f + (h.m_h + kg) * h.l_fh;
    let elbow = -G * beyond_elbow * sae;
    let shoulder =
        -G * (h.m_u * h.d_u * sa + (h.m_f + h.m_h + kg) * h.upper_arm * sa + beyond_elbow * sae);
    (elbow, shoulder)
}

/// The pushdown's (elbow, shoulder) moments by hand: the cable's `T·(r × û)`
/// about each joint, `û` toward the pulley, plus the segments' hanging terms.
fn hand_pushdown(a_deg: f64, e_deg: f64, pulley: (f64, f64), stack_kg: f64) -> (f64, f64) {
    let h = arm();
    let (a, ae) = (a_deg.to_radians(), (a_deg + e_deg).to_radians());
    let elbow = (h.upper_arm * a.sin(), h.shoulder_y - h.upper_arm * a.cos());
    let hand = (elbow.0 + h.l_fh * ae.sin(), elbow.1 - h.l_fh * ae.cos());
    let (dx, dy) = (pulley.0 - hand.0, pulley.1 - hand.1);
    let n = dx.hypot(dy);
    let (ux, uy) = (dx / n, dy / n);
    let cross = |from: (f64, f64)| (hand.0 - from.0) * uy - (hand.1 - from.1) * ux;
    let t = stack_kg * G;
    let beyond_elbow = (h.m_f * h.d_f + h.m_h * h.l_fh) * ae.sin();
    (
        t * cross(elbow) - G * beyond_elbow,
        t * cross((0.0, h.shoulder_y))
            - G * (h.m_u * h.d_u * a.sin()
                + (h.m_f + h.m_h) * h.upper_arm * a.sin()
                + beyond_elbow),
    )
}

fn number(key: &str, n: f64) -> (String, Value) {
    (key.to_owned(), Value::Number(n))
}

fn choice(key: &str, option: &str) -> (String, Value) {
    (key.to_owned(), Value::Choice(option.to_owned()))
}

/// How many hands share the pushdown's stack, from the served settings.
fn hands(r: &ExerciseRange) -> f64 {
    match r.settings.choice("hands") {
        Some("one") => 1.0,
        Some("two") => 2.0,
        other => panic!("hands: {other:?}"),
    }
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

fn setting(r: &ExerciseRange, key: &str) -> f64 {
    r.settings
        .number(key)
        .unwrap_or_else(|| panic!("setting {key}"))
}

/// Every frame of `r` against the closed forms, at angles computed from the
/// settings here, not read back from the frames: the golden values of any
/// posture the settings reach.
fn assert_matches_by_hand(id: &str, r: &ExerciseRange) {
    let upper = setting(r, "upper_arm_deg");
    let (from, to) = if id == "dumbbell_curl" {
        (
            setting(r, "elbow_extended_deg"),
            setting(r, "elbow_flexed_deg"),
        )
    } else {
        (
            setting(r, "elbow_flexed_deg"),
            setting(r, "elbow_extended_deg"),
        )
    };
    let last = f64::from(u16::try_from(r.frames.len() - 1).unwrap_or_else(|e| panic!("{e}")));
    for i in 0..r.frames.len() {
        let s = f64::from(u16::try_from(i).unwrap_or_else(|e| panic!("{e}"))) / last;
        let e = from + s * (to - from);
        let (elbow, shoulder) = if id == "dumbbell_curl" {
            hand_curl(upper, e, setting(r, "dumbbell_kg"))
        } else {
            let pulley = (setting(r, "pulley_ahead_m"), setting(r, "pulley_height_m"));
            // Each arm takes its share of the stack (66-c2, owner).
            hand_pushdown(upper, e, pulley, setting(r, "stack_kg") / hands(r))
        };
        let what = |joint: &str| format!("{id} frame {i} {joint}");
        assert_close(moment(r, i, Joint::Elbow).0, elbow, 1e-9, &what("elbow"));
        assert_close(
            moment(r, i, Joint::Shoulder).0,
            shoulder,
            1e-9,
            &what("shoulder"),
        );
    }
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
        assert_eq!(d.pairs.len(), 1, "{}", d.id);
        assert_eq!(d.pairs[0].low, "elbow_extended_deg");
        assert_eq!(d.pairs[0].high, "elbow_flexed_deg");
        assert!(
            d.in_plan_as.is_none(),
            "{}: not in a plan before SPEC-0067",
            d.id
        );
    }
    let keys = |d: super::Description| d.body.iter().map(|m| m.key).collect::<Vec<_>>();
    assert_eq!(keys(curl.describe()), ["upper_arm", "forearm"]);
    // The legs and trunk place the shoulder, and so the cable's angle.
    assert_eq!(
        keys(push.describe()),
        ["thigh", "shank", "trunk", "upper_arm", "forearm"]
    );
    assert_eq!(curl.describe().equipment, Equipment::FreeWeight);
    assert_eq!(push.describe().equipment, Equipment::Cable);
}

/// The plan's matching names stay inside the server (66-c, owner): the
/// served description carries no `aliases`.
#[test]
fn a_served_description_carries_no_aliases() {
    for model in library() {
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

/// The upper arm forward 45° (its maximum), the forearm horizontal: the
/// upper arm's own weight now has a lever about the shoulder; the elbow's
/// moment is unchanged.
#[test]
fn the_curl_with_the_upper_arm_forward_carries_its_weight() {
    let a = arm();
    let r = range(
        "dumbbell_curl",
        &[
            number("upper_arm_deg", 45.0),
            number("elbow_extended_deg", 45.0),
            number("elbow_flexed_deg", 105.0),
        ],
        2,
    );
    let s45 = 45_f64.to_radians().sin();
    let shoulder = -G
        * (a.m_u * a.d_u * s45
            + (a.m_f + a.m_h + 10.0) * a.upper_arm * s45
            + a.m_f * a.d_f
            + (a.m_h + 10.0) * a.l_fh);
    assert_close(shoulder, -65.66, 0.01, "the hand sum's literal");
    assert_close(moment(&r, 0, Joint::Shoulder).0, shoulder, 1e-9, "shoulder");
    assert_close(moment(&r, 0, Joint::Elbow).0, -37.29, 0.01, "elbow");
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
    assert_eq!(r.end, End::Complete);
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
/// Positive: the extensors resist. With the upper arm vertical the cable's
/// line is the same distance from the shoulder, so the shoulder carries the
/// same moment.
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
            choice("hands", "one"),
        ],
        2,
    );
    assert_close(angle(&r, 0, "elbow_flexion"), 90.0, 1e-12, "frame 0 is 90°");
    let t = stack * G;
    let want = t * a.l_fh - G * (a.m_f * a.d_f + a.m_h * a.l_fh);
    assert_close(want, 66.05, 0.01, "the hand sum's literal");
    let (elbow, elbow_group) = moment(&r, 0, Joint::Elbow);
    let (shoulder, shoulder_group) = moment(&r, 0, Joint::Shoulder);
    assert_close(elbow, want, 1e-9, "elbow");
    assert_close(shoulder, want, 1e-9, "shoulder");
    assert_eq!(elbow_group, ResistingGroup::ElbowExtensors);
    assert_eq!(shoulder_group, ResistingGroup::ShoulderExtensors);
}

/// The cable's direction (SPEC-0066 §2.5): a pulley placed so the cable makes
/// 120° with the forearm gives `τ_elbow = T·L_fh·sin 120°` plus the segment
/// terms, and about the shoulder `T·(L_fh·sin φ + L_u·cos φ)` plus the same
/// terms: the cable's line of action about a second pivot. A cable treated as
/// a weight would give `−T·L_fh`; one treated as a vertical pull, `T·L_fh`.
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
            choice("hands", "one"),
        ],
        2,
    );
    let t = stack * G;
    let segments = G * (a.m_f * a.d_f + a.m_h * a.l_fh);
    let elbow = t * a.l_fh * phi.sin() - segments;
    let shoulder = t * (a.l_fh * phi.sin() + a.upper_arm * phi.cos()) - segments;
    assert_close(elbow, 56.82, 0.01, "the elbow's literal");
    assert_close(shoulder, 24.89, 0.01, "the shoulder's literal");
    assert_close(moment(&r, 0, Joint::Elbow).0, elbow, 1e-9, "elbow");
    let (got, group) = moment(&r, 0, Joint::Shoulder);
    assert_close(got, shoulder, 1e-9, "shoulder");
    assert_eq!(group, ResistingGroup::ShoulderExtensors);
}

/// Frames run from flexed to extended (the press); the pulley is drawn.
#[test]
fn the_pushdown_runs_from_flexed_to_extended() {
    let r = range("triceps_pushdown", &[], 41);
    assert_eq!(r.end, End::Complete);
    assert_close(angle(&r, 0, "elbow_flexion"), 100.0, 1e-12, "first");
    assert_close(angle(&r, 40, "elbow_flexion"), 5.0, 1e-12, "last");
    let names: Vec<&str> = r.frames[0].points.iter().map(|p| p.name).collect();
    assert_eq!(names, ["shoulder", "elbow", "wrist", "hand", "pulley"]);
}

/// R-0066 AC14, per kind of equipment, a setting moves the moment the way the
/// geometry predicts. Cable: at the default posture's start the cable runs up
/// and back from the hand, near perpendicular to the forearm; lowering the
/// pulley toward the hand turns it away from perpendicular, so the elbow's
/// moment falls. Free weight: a heavier dumbbell makes the elbow's moment
/// more negative.
#[test]
fn a_setting_moves_the_moment_the_predicted_way() {
    let push = |height| {
        let r = range("triceps_pushdown", &[number("pulley_height_m", height)], 2);
        moment(&r, 0, Joint::Elbow).0
    };
    assert!(push(1.5) < push(2.2), "{} vs {}", push(1.5), push(2.2));
    let curl = |kg| {
        let r = range("dumbbell_curl", &[number("dumbbell_kg", kg)], 2);
        moment(&r, 1, Joint::Elbow).0
    };
    assert!(curl(20.0) < curl(10.0), "{} vs {}", curl(20.0), curl(10.0));
}

/// "My body" moves the cable's angle: a measured longer upper arm lowers the
/// hand, so the same pulley pulls at a different angle and the moment
/// changes.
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

/// The golden values of the default postures: every frame of each default
/// range equals the closed form.
#[test]
fn the_default_ranges_match_the_closed_forms() {
    for id in ["dumbbell_curl", "triceps_pushdown"] {
        assert_matches_by_hand(id, &range(id, &[], 41));
    }
}

/// SPEC-0066 §6: every number parameter at both ends of its range, and every
/// option of a choice, is served and still equals the closed form; the largest loads (100 kg) included, so the
/// kernel's cross-check holds at the heaviest setting (R-0066 AC5).
#[test]
fn every_parameter_at_both_ends_matches_the_closed_forms() {
    for id in ["dumbbell_curl", "triceps_pushdown"] {
        let d = find(id).unwrap_or_else(|| panic!("{id}")).describe();
        for p in &d.parameters {
            let values: Vec<(String, Value)> = match &p.kind {
                ParameterKind::Number { min, max, .. } => {
                    vec![number(p.key, *min), number(p.key, *max)]
                }
                ParameterKind::Choice { options, .. } => {
                    options.iter().map(|o| choice(p.key, o)).collect()
                }
            };
            for value in values {
                assert_matches_by_hand(id, &range(id, &[value], 5));
            }
        }
    }
}

/// What both hold under (SPEC-0066 §2.5): a fixed shoulder, no balance, one
/// arm, the grip at the hand's centre of mass, the motion interpolated; the
/// grip's spread; and for the cable, a generic station (R-0066 AC3).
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
        assert_eq!(
            r.assumptions.contains(&Assumption::GenericCableStation),
            id == "triceps_pushdown",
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

/// The used body: each measure the description names, from the table unless
/// measured.
#[test]
fn both_restate_the_body_they_ran_on() {
    let a = arm();
    let r = range("dumbbell_curl", &[], 2);
    let used: Vec<(&str, f64)> = r.body.iter().map(|m| (m.key, m.value)).collect();
    assert_eq!(used.len(), 2);
    assert_eq!(used[0].0, "upper_arm");
    assert_close(used[0].1, a.upper_arm, 1e-12, "upper arm");
    assert_eq!(used[1].0, "forearm");
    assert_close(used[1].1, a.forearm, 1e-12, "forearm");
    let push = range("triceps_pushdown", &[], 2);
    let keys: Vec<&str> = push.body.iter().map(|m| m.key).collect();
    assert_eq!(keys, ["thigh", "shank", "trunk", "upper_arm", "forearm"]);
}

/// The pair names its high key; a value out of range names itself; a measure
/// the exercise does not use is named.
#[test]
fn an_arm_request_is_validated_against_its_own_description() {
    let field = |id: &str, values: &[(String, Value)], body: &[(String, f64)]| {
        let d = find(id).unwrap_or_else(|| panic!("{id}")).describe();
        validate(&d, values, body).err().map(|e| e.field)
    };
    let pair = [
        number("elbow_extended_deg", 60.0),
        number("elbow_flexed_deg", 60.0),
    ];
    assert_eq!(field("dumbbell_curl", &pair, &[]), Some("elbow_flexed_deg"));
    assert_eq!(
        field("dumbbell_curl", &[number("dumbbell_kg", 100.5)], &[]),
        Some("dumbbell_kg")
    );
    let ankle = [("dorsiflexion_deg".to_owned(), 30.0)];
    assert_eq!(
        field("dumbbell_curl", &[], &ankle),
        Some("dorsiflexion_deg")
    );
    let trunk = [("trunk".to_owned(), 0.5)];
    assert_eq!(field("dumbbell_curl", &[], &trunk), Some("trunk"));
    assert_eq!(field("triceps_pushdown", &[], &trunk), None);
    assert_eq!(
        field("triceps_pushdown", &[number("pulley_height_m", 1.4)], &[]),
        Some("pulley_height_m")
    );
    assert_eq!(
        field("triceps_pushdown", &[choice("hands", "three")], &[]),
        Some("hands")
    );
    assert_eq!(
        field("triceps_pushdown", &[number("hands", 2.0)], &[]),
        Some("hands")
    );
}

/// 66-c2 (owner): the pushdown's stack is shared by `hands`, two by default
/// (the usual bar or rope); each arm's cable pulls with `stack_kg·g / hands`.
/// So two hands on 40 kg is one hand on 20 kg, at every frame and joint.
#[test]
fn two_hands_share_the_stack() {
    let push = find("triceps_pushdown")
        .unwrap_or_else(|| panic!("pushdown"))
        .describe();
    let hands_param = push
        .parameters
        .iter()
        .find(|p| p.key == "hands")
        .unwrap_or_else(|| panic!("a hands control"));
    assert_eq!(
        hands_param.kind,
        ParameterKind::Choice {
            options: &["one", "two"],
            default: Some("two"),
        }
    );
    assert_eq!(hands_param.group, Group::Load);
    let two = range(
        "triceps_pushdown",
        &[number("stack_kg", 40.0), choice("hands", "two")],
        9,
    );
    let one = range(
        "triceps_pushdown",
        &[number("stack_kg", 20.0), choice("hands", "one")],
        9,
    );
    for i in 0..9 {
        for joint in [Joint::Elbow, Joint::Shoulder] {
            assert_close(
                moment(&two, i, joint).0,
                moment(&one, i, joint).0,
                1e-12,
                &format!("frame {i} {joint:?}"),
            );
        }
    }
    let default = range("triceps_pushdown", &[], 2);
    assert_eq!(default.settings.choice("hands"), Some("two"));
}

// ---------------------------------------------------------------------------
// R-0069 slice 69-a (SPEC-0069 §2.12) — no bar, no work
// ---------------------------------------------------------------------------

/// The arm models have no bar, so they serve no work, whatever their load:
/// the defaults, and each at its heaviest.
#[test]
fn the_arm_models_serve_no_work() {
    let cases = [
        ("dumbbell_curl", vec![]),
        ("dumbbell_curl", vec![number("dumbbell_kg", 100.0)]),
        ("triceps_pushdown", vec![]),
        ("triceps_pushdown", vec![number("stack_kg", 100.0)]),
    ];
    for (id, values) in cases {
        let r = range(id, &values, 5);
        assert_eq!(r.end, End::Complete, "{id} {values:?}: premise");
        assert_eq!(r.work_j, None, "{id} {values:?}");
    }
}

/// SPEC-0069 §2.12 — `wrist_to_grip` is where the arm models put the grip:
/// in every served frame of the curl and the pushdown, the served `hand`
/// (and the curl's `dumbbell`, at the nominal grip) lies that far from the
/// served `wrist`. Ties the served length to the drawing it feeds, not to
/// a formula.
#[test]
fn wrist_to_grip_is_where_the_arm_models_grip() {
    for (id, held) in [
        ("dumbbell_curl", vec!["hand", "dumbbell"]),
        ("triceps_pushdown", vec!["hand"]),
    ] {
        let r = range(id, &[], 9);
        let served = r
            .body_lengths
            .iter()
            .find(|m| m.key == "wrist_to_grip")
            .unwrap_or_else(|| panic!("{id}: wrist_to_grip served"))
            .value;
        for (i, f) in r.frames.iter().enumerate() {
            let at = |name: &str| {
                f.points
                    .iter()
                    .find(|p| p.name == name)
                    .unwrap_or_else(|| panic!("{id} frame {i}: {name}"))
                    .at
            };
            let wrist = at("wrist");
            for name in &held {
                let p = at(name);
                let d = (p.x.0 - wrist.x.0).hypot(p.y.0 - wrist.y.0);
                assert!(
                    (d - served).abs() <= 1e-12,
                    "{id} frame {i}: |wrist − {name}| = {d}, served {served}"
                );
            }
        }
    }
}
