// Extra schedules over the real account fixture. The original tests run separately.
#[test]
fn jc_unconsumed_and_held_calls() {
    let (world, app) = world();
    let counts = Counts::default();
    let mut host = world.launch();
    let mut js = carrier(&app, &counts);
    settle(&mut host, &mut js);
    sign_in(&mut host, &mut js, "alice");
    // Neither login transition needs a successful build. Leave the answer
    // in its receiver and keep the second ticket outside the carrier.
    let first = released(&mut host, "peek");
    js.ask(&mut host.door, first);
    wait_answered(&counts, 1);
    assert!(!js.settled());
    assert_eq!(js.scope(), Some(Scope::of(&host.door)));
    host.post("draft", Some("local"));
    let held = released(&mut host, "add");
    assert!(other(&world).sign_out().unwrap().ok);
    js.ask(&mut host.door, held);
    assert!(js.settled());
    assert_eq!(js.scope(), None);
    js.join_retired();
    let w = counts.read();
    assert_eq!(
        (w.threads, w.joined, w.asked, w.answered, w.dropped),
        (1, 1, 1, 1, 2)
    );
    println!(
        "retired {} {} {} {} {}",
        w.threads, w.joined, w.asked, w.answered, w.dropped
    );
}
