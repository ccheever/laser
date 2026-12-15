#[test]
fn loop_adapter_contract() {
    let a = Job::default();
    let mut b = a.clone();
    b.quiet = true;
    b.exclusive = vec!["simulator".into()];
    b.simulator_slots = 2;
    b.seconds = 2.0;
    assert_eq!(a.pools.simulator, 2);
    assert_eq!(a.pools.browser, 4);
    assert_eq!(a.pools.early_target, 4);
    assert_eq!(a.pools.limit("simulator"), Some(2));
    assert_eq!(b.reserved_simulator_slots(), Some(2));
    assert_eq!(b.slots("simulator"), 2);
    let jobs = [a, b];
    assert_eq!(next(&jobs, &[0, 1], &[]), Some(1));
    let mut probes = 0;
    assert_eq!(
        next_counted(&jobs, &[0, 1], &[], false, || {
            probes += 1;
            probes == 1
        }),
        None
    );
    assert_eq!(probes, 2);
    let mut producer = Unit::default();
    producer.publishes = Some("cache".into());
    let mut reader = Unit::default();
    reader.prebuilt = vec!["cache".into()];
    assert_eq!(
        publisher_dependencies([Some(&reader), Some(&producer)].into_iter()),
        [vec![1], vec![]]
    );
}
