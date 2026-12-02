//! SPEC-0066 slice 66-b1 — the exercise library: its one list, the generic
//! validation of a request against a description, and the back squat served
//! through the library with the same numbers as `squat_range`.

use super::{
    back_squat::end_of, body::body_measures, body::Source, body::BODY_MEASURES,
    body::STANDARD_DORSIFLEXION_DEG, find, library, validate, Description, End, Equipment, Group,
    Invalid, Ordered, Parameter, ParameterKind, Reason, Value,
};
use crate::biomech::{
    scale, squat_range, Assumption, Dorsiflexion, FrameCount, Joint, MeasuredLengths, Metres,
    RangeEnd, Rejection, WINTER,
};
use crate::workout::LoadKg;

// ---------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------

#[test]
fn the_library_serves_the_back_squat_under_a_stable_id() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("back_squat is in the library"));
    let d = squat.describe();
    assert_eq!(d.id, "back_squat");
    assert_eq!(d.equipment, Equipment::FreeWeight);
    assert_eq!(
        d.joints,
        &[Joint::Hip, Joint::Knee, Joint::Ankle, Joint::Lumbar]
    );
}

#[test]
fn every_id_in_the_library_is_unique() {
    let mut ids: Vec<&str> = library().iter().map(|m| m.describe().id).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "duplicate ids");
}

#[test]
fn an_unknown_id_is_not_found() {
    assert!(find("bench_press").is_none());
}

// ---------------------------------------------------------------------------
// Generic validation (SPEC-0066 §2.3)
// ---------------------------------------------------------------------------

/// A description no real exercise has, so every rule is exercised: a
/// required number, a defaulted number, a choice and an ordered pair.
fn fixture() -> Description {
    Description {
        id: "fixture",
        name_es: "Prueba",
        name_en: "Fixture",
        aliases: &[],
        equipment: Equipment::Cable,
        joints: &[Joint::Hip],
        body: body_measures(&["thigh", "upper_arm"]),
        parameters: vec![
            Parameter {
                key: "angle_deg",
                group: Group::Motion,
                kind: ParameterKind::Number {
                    unit: "deg",
                    min: 0.0,
                    max: 90.0,
                    step: 1.0,
                    default: None,
                },
            },
            Parameter {
                key: "low_deg",
                group: Group::Motion,
                kind: ParameterKind::Number {
                    unit: "deg",
                    min: 0.0,
                    max: 60.0,
                    step: 1.0,
                    default: Some(10.0),
                },
            },
            Parameter {
                key: "high_deg",
                group: Group::Motion,
                kind: ParameterKind::Number {
                    unit: "deg",
                    min: 0.0,
                    max: 150.0,
                    step: 1.0,
                    default: Some(100.0),
                },
            },
            Parameter {
                key: "cop",
                group: Group::Machine,
                kind: ParameterKind::Choice {
                    options: &["heel", "mid", "toes"],
                    default: Some("mid"),
                },
            },
        ],
        pairs: &[Ordered {
            low: "low_deg",
            high: "high_deg",
        }],
        in_plan_as: None,
    }
}

fn number(key: &str, n: f64) -> (String, Value) {
    (key.to_owned(), Value::Number(n))
}

#[test]
fn missing_keys_take_their_defaults() {
    let v = validate(&fixture(), &[number("angle_deg", 45.0)], &[])
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    assert_eq!(v.settings.number("angle_deg"), Some(45.0));
    assert_eq!(v.settings.number("low_deg"), Some(10.0));
    assert_eq!(v.settings.number("high_deg"), Some(100.0));
    assert_eq!(v.settings.choice("cop"), Some("mid"));
}

/// A parameter with no default is required (dorsiflexion is one: SPEC-0045
/// commits no uncited population default).
#[test]
fn a_missing_required_key_is_invalid() {
    assert_eq!(
        validate(&fixture(), &[], &[]).err(),
        Some(Invalid { field: "angle_deg" })
    );
}

/// An unknown key is invalid. It is reported as `values`, never echoed: the
/// API's field is a fixed token, and a request's own text never comes back.
#[test]
fn an_unknown_key_is_invalid() {
    let err = validate(
        &fixture(),
        &[number("angle_deg", 45.0), number("tilt_deg", 3.0)],
        &[],
    )
    .err();
    assert_eq!(err, Some(Invalid { field: "values" }));
}

#[test]
fn an_unknown_length_key_is_invalid() {
    let err = validate(
        &fixture(),
        &[number("angle_deg", 45.0)],
        &[("wingspan".to_owned(), 1.8)],
    )
    .err();
    assert_eq!(err, Some(Invalid { field: "body" }));
}

#[test]
fn a_number_outside_its_range_is_invalid() {
    for bad in [-0.1, 90.1, f64::NAN] {
        assert_eq!(
            validate(&fixture(), &[number("angle_deg", bad)], &[]).err(),
            Some(Invalid { field: "angle_deg" }),
            "{bad}"
        );
    }
}

#[test]
fn a_choice_not_in_its_options_is_invalid() {
    let values = [
        number("angle_deg", 45.0),
        ("cop".to_owned(), Value::Choice("arch".to_owned())),
    ];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "cop" })
    );
}

#[test]
fn a_value_of_the_wrong_kind_is_invalid() {
    let values = [("angle_deg".to_owned(), Value::Choice("forty".to_owned()))];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "angle_deg" })
    );
}

/// `low < high`, else the `high` key is named.
#[test]
fn a_broken_pair_names_its_high_key() {
    let values = [
        number("angle_deg", 45.0),
        number("low_deg", 50.0),
        number("high_deg", 40.0),
    ];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "high_deg" })
    );
}

#[test]
fn a_length_the_exercise_uses_is_accepted_and_bounded() {
    let ok = validate(
        &fixture(),
        &[number("angle_deg", 45.0)],
        &[("upper_arm".to_owned(), 0.31)],
    )
    .unwrap_or_else(|e| panic!("valid: {e:?}"));
    assert_eq!(ok.body.lengths().upper_arm, Some(Metres(0.31)));
    for bad in [0.05, 1.6] {
        assert_eq!(
            validate(
                &fixture(),
                &[number("angle_deg", 45.0)],
                &[("thigh".to_owned(), bad)]
            )
            .err(),
            Some(Invalid { field: "thigh" }),
            "{bad}"
        );
    }
}

#[test]
fn a_length_the_exercise_does_not_use_is_invalid() {
    assert_eq!(
        validate(
            &fixture(),
            &[number("angle_deg", 45.0)],
            &[("shank".to_owned(), 0.4)]
        )
        .err(),
        Some(Invalid { field: "shank" })
    );
}

// ---------------------------------------------------------------------------
// The back squat through the library
// ---------------------------------------------------------------------------

fn frames() -> FrameCount {
    FrameCount::new(21).unwrap_or_else(|| panic!("21 is valid"))
}

fn squat_values(bar_kg: f64) -> Vec<(String, Value)> {
    vec![number("bar_kg", bar_kg)]
}

/// The squat's body measures: its dorsiflexion (SPEC-0066 §2.3.1).
fn ankle(dorsi: f64) -> Vec<(String, f64)> {
    vec![("dorsiflexion_deg".to_owned(), dorsi)]
}

/// The library's squat has `squat_range`'s moments, to 1e-9, frame by frame.
#[test]
fn the_back_squat_through_the_library_matches_squat_range() {
    let body = scale(Metres(1.78), 77.0, &MeasuredLengths::default());
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    for (dorsi, bar_kg) in [(29.0, 84.0), (38.0, 0.0), (45.0, 140.0)] {
        let values = validate(&squat.describe(), &squat_values(bar_kg), &ankle(dorsi))
            .unwrap_or_else(|e| panic!("valid: {e:?}"));
        let got = squat
            .range(&body, &values.body, &values.settings, frames())
            .unwrap_or_else(|e| panic!("kernel: {e}"));
        let bar = (bar_kg > 0.0)
            .then(|| LoadKg::try_new(bar_kg).unwrap_or_else(|e| panic!("valid bar: {e:?}")));
        let ankle = Dorsiflexion::from_degrees(dorsi).unwrap_or_else(|| panic!("valid"));
        let want =
            squat_range(&body, bar, ankle, frames()).unwrap_or_else(|e| panic!("solves: {e:?}"));
        assert_eq!(got.frames.len(), want.frames.len(), "{dorsi}° {bar_kg} kg");
        for (g, w) in got.frames.iter().zip(&want.frames) {
            assert!((g.progress - w.progress).abs() < 1e-12);
            for (gm, wm) in g.moments.iter().zip(&w.mechanics.joints) {
                assert_eq!(gm.joint, wm.joint);
                assert!((gm.moment.0 - wm.moment.0).abs() <= 1e-9);
                assert_eq!(gm.resisting, wm.resisting);
            }
        }
        assert_eq!(
            got.end,
            End::Complete,
            "{dorsi}° {bar_kg} kg reach the bottom"
        );
    }
}

/// A bar of 0 kg is the bodyweight squat (`LoadKg` is `(0, 1000]`).
#[test]
fn a_zero_bar_is_bodyweight_only() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let v = validate(&squat.describe(), &squat_values(0.0), &ankle(38.0))
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let body = scale(Metres(1.75), 80.0, &MeasuredLengths::default());
    let r = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    assert!(r
        .frames
        .iter()
        .all(|f| f.points.iter().all(|p| p.name != "bar")));
}

/// No squat parameter is required any more: dorsiflexion is a body measure,
/// and a request without one gets the standard body's cited 38.8°, stated
/// as an assumption (SPEC-0066 §2.3.1).
#[test]
fn a_squat_without_a_dorsiflexion_uses_the_standard_body_and_says_so() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let body = scale(Metres(1.75), 75.0, &MeasuredLengths::default());
    let v = validate(&squat.describe(), &squat_values(60.0), &[])
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    assert_eq!(v.body.dorsiflexion(), None);
    let got = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    assert!(got.assumptions.contains(&Assumption::StandardDorsiflexion));
    let used = |key: &str| {
        got.body
            .iter()
            .find(|m| m.key == key)
            .copied()
            .unwrap_or_else(|| panic!("{key} not restated"))
    };
    assert_eq!(used("dorsiflexion_deg").source, Source::Standard);
    assert!((used("dorsiflexion_deg").value - STANDARD_DORSIFLEXION_DEG).abs() < 1e-12);
    assert_eq!(used("thigh").source, Source::Table);

    let ankle_38_8 =
        Dorsiflexion::from_degrees(STANDARD_DORSIFLEXION_DEG).unwrap_or_else(|| panic!("in range"));
    let bar = LoadKg::try_new(60.0).unwrap_or_else(|e| panic!("{e:?}"));
    let want =
        squat_range(&body, Some(bar), ankle_38_8, frames()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(got.frames.len(), want.frames.len());
    for (g, w) in got.frames.iter().zip(&want.frames) {
        for (gm, wm) in g.moments.iter().zip(&w.mechanics.joints) {
            assert!((gm.moment.0 - wm.moment.0).abs() <= 1e-9);
        }
    }
}

#[test]
fn a_squat_with_its_own_dorsiflexion_states_no_standard_body() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let body = scale(Metres(1.75), 75.0, &MeasuredLengths::default());
    let v = validate(&squat.describe(), &squat_values(60.0), &ankle(35.0))
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let got = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    assert!(!got.assumptions.contains(&Assumption::StandardDorsiflexion));
    let dorsi = got
        .body
        .iter()
        .find(|m| m.key == "dorsiflexion_deg")
        .unwrap_or_else(|| panic!("restated"));
    assert_eq!(dorsi.source, Source::Measured);
    assert!((dorsi.value - 35.0).abs() < 1e-12);
}

#[test]
fn a_dorsiflexion_outside_its_domain_is_invalid() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    for bad in [-1.0, 90.5] {
        assert_eq!(
            validate(&squat.describe(), &[], &ankle(bad)).err(),
            Some(Invalid {
                field: "dorsiflexion_deg"
            }),
            "{bad}"
        );
    }
}

/// The squat states every parameter's default: none is required (R-0066
/// AC1/AC2, R-0067 AC1).
#[test]
fn every_library_parameter_has_a_default() {
    for model in library() {
        for p in &model.describe().parameters {
            let has = match &p.kind {
                ParameterKind::Number { default, .. } => default.is_some(),
                ParameterKind::Choice { default, .. } => default.is_some(),
            };
            assert!(has, "{}.{} has no default", model.describe().id, p.key);
        }
    }
}

/// Each frame carries its solved angles, as `squat_range` computed them, and
/// the range its spreads (SPEC-0066 §2.3.1).
#[test]
fn a_squat_frame_carries_its_angles_and_the_range_its_spreads() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let body = scale(Metres(1.78), 77.0, &MeasuredLengths::default());
    let v = validate(&squat.describe(), &squat_values(84.0), &ankle(29.0))
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let got = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    let dorsi = Dorsiflexion::from_degrees(29.0).unwrap_or_else(|| panic!("valid"));
    let bar = LoadKg::try_new(84.0).unwrap_or_else(|e| panic!("{e:?}"));
    let want = squat_range(&body, Some(bar), dorsi, frames()).unwrap_or_else(|e| panic!("{e:?}"));
    for (g, w) in got.frames.iter().zip(&want.frames) {
        let angle = |name: &str| {
            g.angles
                .iter()
                .find(|a| a.name == name)
                .map_or_else(|| panic!("{name} missing"), |a| a.deg)
        };
        assert!((angle("shank") - w.shank_deg).abs() < 1e-12, "shank");
        assert!(
            (angle("knee_flexion") - w.knee_flexion_deg).abs() < 1e-12,
            "knee_flexion"
        );
        assert!(
            (angle("hip_flexion") - w.hip_flexion_deg).abs() < 1e-12,
            "hip_flexion"
        );
        assert!(
            (angle("trunk_lean") - w.trunk_lean_deg).abs() < 1e-12,
            "trunk_lean"
        );
    }
    let spread = |name: &str| {
        got.spreads
            .iter()
            .find(|s| s.name == name)
            .map_or_else(|| panic!("{name} missing"), |s| s.metres.0)
    };
    assert!((spread("l5s1_placement") - 0.03).abs() < 1e-12);
    assert!((spread("com_placement") - 0.02).abs() < 1e-12);
    assert!(got
        .body
        .iter()
        .any(|m| m.key == "thigh" && m.source == Source::Table));
}

#[test]
fn a_lifter_who_cannot_reach_depth_is_a_rejected_end() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let v = validate(&squat.describe(), &squat_values(0.0), &ankle(0.0))
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let body = scale(Metres(1.75), 80.0, &MeasuredLengths::default());
    let r = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    assert!(r.frames.is_empty());
    assert!(matches!(
        r.end,
        End::Rejected {
            reason: Reason::Squat(Rejection::DepthNotReachable { .. })
        }
    ));
}

/// Every `RangeEnd` maps: `Stopped { bottom: None }` (the bottom balances,
/// the convention passes horizontal on the way) has a reason of its own.
#[test]
fn every_squat_range_end_maps_to_a_library_end() {
    assert_eq!(end_of(RangeEnd::Bottom), End::Complete);
    assert_eq!(
        end_of(RangeEnd::Stopped {
            reached: 0.5,
            bottom: None
        }),
        End::Stopped {
            reached: 0.5,
            reason: Reason::ConventionPassesHorizontal
        }
    );
    let r = Rejection::DoesNotBalance {
        unknown: crate::biomech::Unknown::TrunkAngle,
    };
    assert_eq!(
        end_of(RangeEnd::Stopped {
            reached: 0.7,
            bottom: Some(r)
        }),
        End::Stopped {
            reached: 0.7,
            reason: Reason::Squat(r)
        }
    );
}

// ---------------------------------------------------------------------------
// Architect review of PR #196
// ---------------------------------------------------------------------------

#[test]
fn a_repeated_key_is_invalid() {
    let values = [number("angle_deg", 45.0), number("angle_deg", 50.0)];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "values" })
    );
    let lengths = [("thigh".to_owned(), 0.4), ("thigh".to_owned(), 0.45)];
    assert_eq!(
        validate(&fixture(), &[number("angle_deg", 45.0)], &lengths).err(),
        Some(Invalid { field: "body" })
    );
}

#[test]
fn a_number_given_to_a_choice_is_invalid() {
    let values = [number("angle_deg", 45.0), number("cop", 1.0)];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "cop" })
    );
}

/// A pair broken by the request against a default still names the `high`
/// key, the control R-0067 AC8 tells the lifter to move back.
#[test]
fn a_pair_broken_against_a_default_names_its_high_key() {
    // low_deg defaults to 10; a high of 5 breaks the pair against it.
    let values = [number("angle_deg", 45.0), number("high_deg", 5.0)];
    assert_eq!(
        validate(&fixture(), &values, &[]).err(),
        Some(Invalid { field: "high_deg" })
    );
}

/// Every description in the library is well formed (SPEC-0066 §2.3): unique
/// keys, `min <= max`, defaults in bounds and among the options, pairs that
/// name number parameters and hold for the defaults, lengths the request can
/// carry. A typo in a pair key would otherwise switch its check off.
#[test]
fn every_library_description_is_well_formed() {
    for model in library() {
        let d = model.describe();
        let mut keys: Vec<&str> = d.parameters.iter().map(|p| p.key).collect();
        let n = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), n, "{}: duplicate parameter keys", d.id);
        for p in &d.parameters {
            match &p.kind {
                ParameterKind::Number {
                    min,
                    max,
                    default,
                    step,
                    ..
                } => {
                    assert!(min <= max && *step > 0.0, "{}.{}: bounds", d.id, p.key);
                    if let Some(v) = default {
                        assert!((min..=max).contains(&v), "{}.{}: default", d.id, p.key);
                    }
                }
                ParameterKind::Choice { options, default } => {
                    assert!(!options.is_empty(), "{}.{}: options", d.id, p.key);
                    if let Some(v) = default {
                        assert!(options.contains(v), "{}.{}: default", d.id, p.key);
                    }
                }
            }
        }
        let number_default =
            |key: &str| d.parameters.iter().find(|p| p.key == key).map(|p| &p.kind);
        for pair in d.pairs {
            for key in [pair.low, pair.high] {
                assert!(
                    matches!(number_default(key), Some(ParameterKind::Number { .. })),
                    "{}: pair key {key} is not a number parameter",
                    d.id
                );
            }
            if let (
                Some(ParameterKind::Number {
                    default: Some(lo), ..
                }),
                Some(ParameterKind::Number {
                    default: Some(hi), ..
                }),
            ) = (number_default(pair.low), number_default(pair.high))
            {
                assert!(lo < hi, "{}: defaults run {} backwards", d.id, pair.high);
            }
        }
        for measure in &d.body {
            assert!(
                BODY_MEASURES.contains(measure),
                "{}: body measure {} differs from the one table",
                d.id,
                measure.key
            );
        }
    }
}

/// One `reason` key per object on the wire: the library's `Reason` is
/// tagged `source`, the squat's `Rejection` keeps `reason`.
#[test]
fn a_rejected_end_serializes_without_a_repeated_key() {
    let end = End::Rejected {
        reason: Reason::Squat(Rejection::DepthNotReachable {
            limiting: Joint::Ankle,
            needed_deg: 3.0,
            available_deg: 0.0,
        }),
    };
    let json = serde_json::to_string(&end).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(json.matches("\"reason\"").count(), 2, "{json}");
    assert_eq!(json.matches("\"source\"").count(), 1, "{json}");
    let value: serde_json::Value = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(value["reason"]["source"], "squat");
    assert_eq!(value["reason"]["reason"], "depth_not_reachable");
}

/// The squat through the library states every assumption `squat_range` does,
/// frame by frame (R-0066 §1).
#[test]
fn the_squat_through_the_library_keeps_every_frame_s_assumptions() {
    let body = scale(Metres(1.78), 77.0, &MeasuredLengths::default());
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let v = validate(&squat.describe(), &squat_values(84.0), &ankle(29.0))
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let got = squat
        .range(&body, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    let ankle = Dorsiflexion::from_degrees(29.0).unwrap_or_else(|| panic!("valid"));
    let bar = LoadKg::try_new(84.0).unwrap_or_else(|e| panic!("{e:?}"));
    let want = squat_range(&body, Some(bar), ankle, frames()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(got.assumptions, want.assumptions);
    for (g, w) in got.frames.iter().zip(&want.frames) {
        assert_eq!(g.assumptions, w.mechanics.assumptions);
    }
}

/// The settings serialize as one flat object the client can read by key.
#[test]
fn the_settings_serialize_as_one_flat_object() {
    let v = validate(&fixture(), &[number("angle_deg", 45.0)], &[])
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let json: serde_json::Value =
        serde_json::to_value(&v.settings).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(json["angle_deg"], 45.0);
    assert_eq!(json["cop"], "mid");
}

/// A rejected end under the standard dorsiflexion still states it: the
/// rejection depended on that value. A body with no mass and no bar cannot
/// be placed at any ankle (SPEC-0045 §2.6.6).
#[test]
fn a_rejected_end_under_the_standard_body_still_says_so() {
    let squat = find("back_squat").unwrap_or_else(|| panic!("in the library"));
    let massless = scale(Metres(1.75), 0.0, &MeasuredLengths::default());
    let v = validate(&squat.describe(), &squat_values(0.0), &[])
        .unwrap_or_else(|e| panic!("valid: {e:?}"));
    let got = squat
        .range(&massless, &v.body, &v.settings, frames())
        .unwrap_or_else(|e| panic!("kernel: {e}"));
    assert!(matches!(got.end, End::Rejected { .. }), "{:?}", got.end);
    assert!(got.assumptions.contains(&Assumption::StandardDorsiflexion));
}

/// The squat serves its dorsiflexion control complete: unit, bounds, step
/// and the standard body's cited value (R-0067 AC3, AC5).
#[test]
fn the_squat_serves_its_dorsiflexion_control_with_the_standard_value() {
    let d = find("back_squat")
        .unwrap_or_else(|| panic!("in the library"))
        .describe();
    let dorsi = d
        .body
        .iter()
        .find(|m| m.key == "dorsiflexion_deg")
        .unwrap_or_else(|| panic!("served"));
    assert_eq!(dorsi.unit, "deg");
    assert_eq!(dorsi.standard, Some(STANDARD_DORSIFLEXION_DEG));
    assert!(d
        .body
        .iter()
        .filter(|m| m.unit == "m")
        .all(|m| m.standard.is_none()));
}

// ---------------------------------------------------------------------------
// R-0069 slice 69-a (SPEC-0069 §2.12) — `body_lengths` and `work_j`
// ---------------------------------------------------------------------------

/// Gravity for the hand computations, m·s⁻²: the library's `g` (SPEC-0045
/// §2.2), restated so the oracle does not read the crate's constant.
const HAND_G: f64 = 9.81;

/// Every length of the body a range ran on, in the served order.
const BODY_LENGTH_KEYS: [&str; 7] = [
    "thigh",
    "shank",
    "trunk",
    "upper_arm",
    "forearm",
    "ankle_height",
    "wrist_to_grip",
];

/// `key`'s length at `height_m` from Winter's table, by hand, independently
/// of `scale`: each row's fraction times height; the ankle's height its own
/// fraction; the grip the hand's centre of mass beyond the wrist
/// (`com_from_proximal · hand`, where the arm models hold the load).
fn table_length_by_hand(key: &str, height_m: f64) -> f64 {
    let row = |fraction: Option<f64>| fraction.unwrap_or_else(|| panic!("{key}: a table length"));
    let fraction = match key {
        "thigh" => row(WINTER.thigh.length_fraction_of_height),
        "shank" => row(WINTER.shank.length_fraction_of_height),
        "trunk" => row(WINTER.trunk.length_fraction_of_height),
        "upper_arm" => row(WINTER.upper_arm.length_fraction_of_height),
        "forearm" => row(WINTER.forearm.length_fraction_of_height),
        "ankle_height" => WINTER.ankle_height.fraction_of_height,
        "wrist_to_grip" => {
            WINTER.hand.com_from_proximal * row(WINTER.hand.length_fraction_of_height)
        }
        other => panic!("not a body length: {other}"),
    };
    fraction * height_m
}

/// `id`'s range for a `height_m`, `mass_kg` lifter who measured `measured`,
/// under `values`, at `n` frames: validated and scaled as the API does.
fn library_range(
    id: &str,
    height_m: f64,
    mass_kg: f64,
    measured: &[(&str, f64)],
    values: &[(String, Value)],
    n: u16,
) -> super::ExerciseRange {
    let model = find(id).unwrap_or_else(|| panic!("{id} is in the library"));
    let body_in: Vec<(String, f64)> = measured.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
    let valid =
        validate(&model.describe(), values, &body_in).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let body = scale(Metres(height_m), mass_kg, &valid.body.lengths());
    let frames = FrameCount::new(n).unwrap_or_else(|| panic!("frame count"));
    model
        .range(&body, &valid.body, &valid.settings, frames)
        .unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// `r.body_lengths` against the hand table at `height_m`, with `measured`
/// keys at their given value and `Source::Measured`, every other key the
/// table's with `Source::Table`; keys exactly [`BODY_LENGTH_KEYS`], in order.
fn assert_body_lengths(
    what: &str,
    r: &super::ExerciseRange,
    height_m: f64,
    measured: &[(&str, f64)],
) {
    let keys: Vec<&str> = r.body_lengths.iter().map(|m| m.key).collect();
    assert_eq!(keys, BODY_LENGTH_KEYS, "{what}: keys and order");
    for m in &r.body_lengths {
        let given = measured.iter().find(|(k, _)| *k == m.key).map(|&(_, v)| v);
        let (want, source) = given.map_or_else(
            || (table_length_by_hand(m.key, height_m), Source::Table),
            |v| (v, Source::Measured),
        );
        assert!(
            (m.value - want).abs() <= 1e-12,
            "{what}: {} = {} vs {want}",
            m.key,
            m.value
        );
        assert_eq!(m.source, source, "{what}: {}'s source", m.key);
    }
}

/// SPEC-0069 §2.12 — the standard body (nothing measured): every model
/// serves all seven lengths, in order, each the table's.
#[test]
fn every_model_serves_the_standard_body_s_lengths_from_the_table() {
    for model in library() {
        let id = model.describe().id;
        let r = library_range(id, 1.75, 75.0, &[], &[], 5);
        assert_body_lengths(id, &r, 1.75, &[]);
    }
}

/// SPEC-0069 §2.12 — a measured body: the lengths the request gave are
/// served as given and `measured`; the rest, and always `ankle_height` and
/// `wrist_to_grip` (no measurement path), are the table's. Each model gets
/// only lengths its description accepts; a length it does not accept is
/// still served, from the table.
#[test]
fn every_model_serves_a_measured_body_s_lengths_with_their_source() {
    let cases: [(&str, &[(&str, f64)]); 3] = [
        ("back_squat", &[("thigh", 0.45), ("shank", 0.42)]),
        ("dumbbell_curl", &[("forearm", 0.27)]),
        ("triceps_pushdown", &[("thigh", 0.45), ("forearm", 0.27)]),
    ];
    for (id, measured) in cases {
        let r = library_range(id, 1.82, 84.0, measured, &[], 5);
        assert_body_lengths(id, &r, 1.82, measured);
    }
}

/// `r`'s bar heights over its served frames, every frame carrying a bar.
fn served_bar_heights(r: &super::ExerciseRange) -> Vec<f64> {
    r.frames
        .iter()
        .map(|f| {
            f.points
                .iter()
                .find(|p| p.name == "bar")
                .unwrap_or_else(|| panic!("a loaded frame draws its bar"))
                .at
                .y
                .0
        })
        .collect()
}

/// `kg · g · (max y − min y)` over the served bar heights, by hand.
fn work_by_hand(kg: f64, heights: &[f64]) -> f64 {
    let top = heights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let bottom = heights.iter().copied().fold(f64::INFINITY, f64::min);
    kg * HAND_G * (top - bottom)
}

/// SPEC-0069 §2.12 — the loaded squat's work is `m·g·h`, `h` the bar's rise
/// between the deepest and the highest served frames, for a measured lifter
/// and a table-only one.
#[test]
fn the_loaded_squat_s_work_is_the_bar_s_weight_times_its_rise() {
    /// Height, mass, body measures, bar.
    type Lifter<'a> = (f64, f64, &'a [(&'a str, f64)], f64);
    let lifters: [Lifter; 2] = [
        (
            1.78,
            77.0,
            &[("thigh", 0.45), ("shank", 0.42), ("dorsiflexion_deg", 29.0)],
            84.0,
        ),
        // Table lengths; SPEC-0066's 45° at 140 kg reaches the bottom.
        (1.78, 77.0, &[("dorsiflexion_deg", 45.0)], 140.0),
    ];
    for (height, mass, measured, bar_kg) in lifters {
        let what = format!("{height} m, {bar_kg} kg");
        let r = library_range(
            "back_squat",
            height,
            mass,
            measured,
            &squat_values(bar_kg),
            41,
        );
        assert_eq!(r.end, End::Complete, "{what}: premise");
        let heights = served_bar_heights(&r);
        assert_eq!(heights.len(), 41, "{what}");
        let want = work_by_hand(bar_kg, &heights);
        assert!(want > 0.0, "{what}: the bar rises");
        let got = r
            .work_j
            .unwrap_or_else(|| panic!("{what}: a loaded bar has work"));
        assert!((got - want).abs() <= 1e-9, "{what}: {got} vs {want}");
    }
}

/// SPEC-0069 §2.12 — a range that stops part-way gives the work of what it
/// reached: `h` over the served frames only. SPEC-0045 R10's loaded input
/// (1.75 m, 80 kg, 100 kg, 13.6°): the bottom balances, the convention
/// passes horizontal on the way, so the range stops.
#[test]
fn a_stopped_squat_s_work_counts_only_the_served_frames() {
    let r = library_range(
        "back_squat",
        1.75,
        80.0,
        &[("dorsiflexion_deg", 13.6)],
        &squat_values(100.0),
        41,
    );
    assert!(
        matches!(
            r.end,
            End::Stopped {
                reason: Reason::ConventionPassesHorizontal,
                ..
            }
        ),
        "premise: SPEC-0045 R10's loaded case stops, got {:?}",
        r.end
    );
    let heights = served_bar_heights(&r);
    assert!(
        heights.len() > 1 && heights.len() < 41,
        "premise: a prefix of frames, got {}",
        heights.len()
    );
    let want = work_by_hand(100.0, &heights);
    assert!(want > 0.0, "the bar rises over the prefix");
    let got = r.work_j.unwrap_or_else(|| panic!("a loaded bar has work"));
    assert!((got - want).abs() <= 1e-9, "{got} vs {want}");
}

/// SPEC-0069 §2.12 — «solo la barra» has nothing to count: the squat at
/// 0 kg serves no work.
#[test]
fn the_bodyweight_squat_serves_no_work() {
    let r = library_range("back_squat", 1.75, 75.0, &[], &squat_values(0.0), 21);
    assert_eq!(r.end, End::Complete, "premise");
    assert_eq!(r.work_j, None);
}

/// SPEC-0069 §2.12 — `work_j` is on the wire as `null` when absent, not
/// skipped; `body_lengths` as `{key, value, source}` objects.
#[test]
fn the_new_fields_serialize_for_the_client() {
    let r = library_range("back_squat", 1.75, 75.0, &[], &squat_values(0.0), 3);
    let json = serde_json::to_value(&r).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(json.get("work_j"), Some(&serde_json::Value::Null), "{json}");
    assert_eq!(
        json["body_lengths"][0],
        serde_json::json!({
            "key": "thigh",
            "value": table_length_by_hand("thigh", 1.75),
            "source": "table"
        })
    );
}

/// SPEC-0069 §2.12 — a rejected range serves no frames, so no rise and no
/// work, even with a loaded bar; its body's lengths are still served, as
/// `body` is.
#[test]
fn a_rejected_squat_serves_no_work_and_still_its_lengths() {
    let r = library_range(
        "back_squat",
        1.75,
        80.0,
        &[("dorsiflexion_deg", 0.0)],
        &squat_values(100.0),
        41,
    );
    assert!(
        matches!(r.end, End::Rejected { .. }),
        "premise: no dorsiflexion cannot reach depth, got {:?}",
        r.end
    );
    assert_eq!(r.work_j, None);
    assert_body_lengths("rejected squat", &r, 1.75, &[]);
}
