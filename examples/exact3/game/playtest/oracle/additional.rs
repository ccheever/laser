#[test]
fn supplemental_wire_cases() {
    let mut s = new_session();
    let invalid = s.pointer(Player(0), ViewId(0), PointerPhase::Down, 1., 1., [2, 2], -0.);
    assert!(matches!(invalid, Err(PlaytestError::InvalidScale(msg)) if msg == "scale -0 must be finite and > 0"));
    for line in [
        r#"{"op":"checkpoint","name":"\uDBFF\uDFFF"}"#,
        r#"{"op":"checkpoint","name":"\uDBFF\uE000"}"#,
        r#"{"op":"checkpoint","name":"\ud800\nDC00"}"#,
        r#"{"op":"checkpoint","name":"\ud800\uDC00"}"#,
        r#"{"op":"checkpoint","name":"\ud800\n"}"#,
        r#"{"op":"checkpoint","name":"\ud800\\u0041"}"#,
        r#"{"op":"input","kind":"message","topic":"event","payload_hex":"20ff"}"#,
        r#"{"op":"input","kind":"message","topic":"event","payload_hex":"é"}"#,
        r#"{"op":"input","kind":"flick","from":[0,0]}"#,
        r#"{"op":"input","kind":"flick","from":[0,0],"tick_hz":0}"#,
        r#"{"op":"input","kind":"click_owner","entity":[0,1],"hold_ticks":0}"#,
        r#"{"op":"input","kind":"press","player":256}"#,
        r#"{"op":"batch","steps":[{"op":"batch","steps":[{"op":"step","ticks":1},{"op":"bad"}]},{"op":"observe"}],"stop_on_error":false}"#,
        r#"{"op":"batch","steps":[{"op":"step","ticks":10},false]}"#,
        r#"{"op":"batch","steps":[{"op":"observe"},{"op":"batch","steps":[{"op":"unknown"}]}]}"#,
        r#"{"op":"batch","steps":[],"observe":["events"]}"#,
        r#"{"op":"batch","steps":[{}],"stop_on_error":"no"}"#,
    ] {
        let reply = handle_json_line(&mut s, line);
        assert!(reply.contains("\"ok\""));
    }
    for id in ["g".repeat(127), "g".repeat(128), "g".repeat(129),
               "é".repeat(64), "é".repeat(65), String::new()] {
        let line = format!(r#"{{"op":"input","kind":"press","player":0,"action":"right","gesture_id":"{id}"}}"#);
        let reply = handle_json_line(&mut new_session(), &line);
        if (1..=128).contains(&id.len()) {
            assert_eq!(reply, r#"{"ok":true,"tick":"0","data":{"accepted":true}}"#);
        } else {
            assert!(reply.contains("invalid_gesture_id"), "{reply}");
        }
    }
    let mask = ObserveMask::FACTS.union(ObserveMask::EVENTS);
    assert!(mask.contains(ObserveMask::FACTS) && mask.is_destructive());
    let _ = s.set_args(&TestArgs::default());
    #[derive(Clone)]
    struct LongNames;
    impl PlaytestAdapter<TestGame> for LongNames {
        fn tick_events(&mut self, _: &Read<'_>, _: Tick, _: &[Outbound], out: &mut Vec<String>) {
            for n in [65535,65536,65537] { out.push("L".repeat(n)); }
            out.push("hit".into());
            out.push("hit".into());
        }
    }
    let mut long = PlaytestSession::<TestGame,_>::new(
        TestArgs::default(),42,Identity{logic:7,content:1},LongNames).unwrap();
    let stop = exact_game_playtest::StopOn::Event("L".repeat(65537));
    assert_eq!(long.run_until(&stop, 2).unwrap().ticks_run,1);
    let observed = long.observe(ObserveMask::EVENTS,&LookFilter::default(),ViewId(0));
    let events = observed.events.unwrap();
    assert_eq!(events.iter().map(|(_,x)|x.len()).collect::<Vec<_>>(),[65535,65536,65537,3,3]);
    assert_eq!(events[2].1,"L".repeat(65537));
    let mut q = new_session();
    q.save_checkpoint("empty").unwrap();
    q.step(1031).unwrap();
    let pending = q.observe(ObserveMask::STATE, &LookFilter::default(), ViewId(0));
    assert!(pending.events.is_none());
    assert_eq!(pending.dropped_events, 519);
    let full = q.observe(ObserveMask::EVENTS, &LookFilter::default(), ViewId(0));
    assert_eq!(full.dropped_events, 519);
    let events = full.events.unwrap();
    assert_eq!(events.len(), 512);
    for (i,(tick,name)) in events.into_iter().enumerate() {
        assert_eq!((tick.0,name.as_str()), (520+i as u64, "ping"));
    }
    q.step(3).unwrap();
    q.restore_checkpoint("empty").unwrap();
    let empty = q.observe(ObserveMask::EVENTS, &LookFilter::default(), ViewId(0));
    assert_eq!(empty.dropped_events, 0);
    assert!(empty.events.unwrap().is_empty());
}

#[test]
fn provider_reset_and_sync() {
    struct Calls(Rc<std::cell::RefCell<Vec<u8>>>);
    impl LookProvider for Calls {
        fn on_reset(&mut self, _: &mut Sim, _: &Settings) { self.0.borrow_mut().push(1); }
        fn on_sync(&mut self, _: &mut Sim, _: &Settings) { self.0.borrow_mut().push(2); }
        fn snapshot(&self, _: &Sim, _: ViewId) -> Option<LookSnapshot> { None }
    }
    let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut s = new_session().with_look_provider(Box::new(Calls(calls.clone())));
    s.observe(ObserveMask::LOOKS, &LookFilter::default(), ViewId(0));
    s.observe(ObserveMask::LOOKS, &LookFilter::default(), ViewId(0));
    s.step(1).unwrap();
    s.observe(ObserveMask::LOOKS, &LookFilter::default(), ViewId(0));
    assert_eq!(calls.borrow().as_slice(), [1,2]);
}
