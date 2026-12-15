pub(super) fn lo_events_compare() -> usize {
    let mut seed = 0x9aca1b537311;
    for n in 0..1_000_000 {
        let mut twin = seed;
        let (units, paths, all) = lo_event_sample(&mut seed, n % 9);
        let (_other, copy, _) = lo_event_sample(&mut twin, n % 9);
        let events = units.lo_event_ref(paths, all.clone());
        let port = lo_events(&units, copy, all);
        assert_eq!(events.events, port.events);
        assert_eq!(events.names, port.names);
    }
    1_000_000
}
