// Compare observable sequencing before any directory has been opened.
#[test]
fn ao_samples_collection() {
    use crate::startup_tests::{clock_fixture, listing, Styled, CLOCK_FIXTURE};
    let app = clock_fixture(CLOCK_FIXTURE);
    assert!(PROJECTED.has_projected_order());
    for projected in [false, true] {
        for valid in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().canonicalize().unwrap().join("partition");
            let envelope = if valid {
                app.envelope.clone()
            } else {
                vec![0xff]
            };
            let calls = std::cell::Cell::new(0);
            let registry = || {
                calls.set(calls.get() + 1);
                let mut p = Product::for_plan(&app.plan, listing());
                p.wakes = !p.wakes;
                p
            };
            let result = if projected {
                self::projected(
                    CollectionLinks::for_admitted_plan(&app.plan),
                    envelope,
                    path.clone(),
                    1,
                    Box::new(Styled),
                    exact_engine_api::DEFAULT_VIEWPORT,
                    Duration::from_secs(2),
                    Box::new(|| {}),
                    registry,
                )
            } else {
                start(
                    envelope,
                    path.clone(),
                    1,
                    Box::new(Styled),
                    exact_engine_api::DEFAULT_VIEWPORT,
                    Duration::from_secs(2),
                    Box::new(|| {}),
                    registry,
                )
            };
            let refused = result.err().expect("refusal before lease");
            assert!(!path.exists());
            let failure = match refused.why {
                Why::Envelope(_) => 10,
                _ if refused.why == Why::product_links(&refused.name) => 11,
                why => panic!("{why:?}"),
            };
            println!("AO admission {projected} {valid} {} {failure}", calls.get());
        }
    }
}
