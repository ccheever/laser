// setup.py appends the exact Contract constants from the device tests.
// Exercise their event order at the publication boundary on the host.
mod wire;

use exact_android::{FixedMeasure, FlightState, Session};
use exact_engine_api::{SafeAreaInsets, Viewport};

fn journey(app: &str, actions: &[&str], target: &str) {
    let plan = contract::compile(app).unwrap().encode();
    let mut session = Session::boot(
        &plan,
        47,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    let mut scene = wire::Mirror::default();
    scene.apply(&session.take_and_acknowledge_delta().unwrap());
    for (n, name) in actions.iter().enumerate() {
        let id = scene.by_test_id(name).expect(name);
        assert!(session.press(
            scene.revision,
            id,
            scene.nodes[&id].generation,
            16 * (n as u64 + 1)
        ));
        let delta = session.take_and_acknowledge_delta().expect(name);
        scene.apply(&delta);
        assert_eq!(session.flight_state(), FlightState::Idle);
    }
    assert!(scene.by_test_id(target).is_some(), "{target}");
}

#[test]
fn assistive_publications() {
    journey(
        AX_PROBE_APP,
        &["chk-agree", "sw-mute", "disc-btn", "open-cover"],
        "cover-label",
    );
}

#[test]
fn paint_publications() {
    journey(
        PAINT_PROBE_APP,
        &["open-detail", "go-back", "switch-other"],
        "other-banner",
    );
    journey(PAINT_PROBE_APP, &["open-detail"], "detail-banner");
}
