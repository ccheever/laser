// A sibling of the original tests, added only after the unfiltered runs.
use super::*;

#[test]
fn consume_drain() {
    let (_app, mut state) = hostless_edit_app("resident-control-drain");
    let before = state.between.len();
    let _ = state.holds(&Until::Presented(None));
    assert_eq!(state.between.len()-before, 2, "drain result must select the branch");
}

#[test]
fn consume_lookup() {
    let mut index = ResidentIndex::default();
    assert!(index.insert(19));
    assert!(index.contains(&19), "lookup result must select membership");
    assert!(!index.contains(&20));
}

#[test]
fn resize_and_read() {
    let (_app, mut state) = hostless_edit_app("resident-control-viewport");
    state.handle(Op::Resize(Viewport{width:320.,height:568.,font:21.})).unwrap();
    let _ = state.style("x","row_gap").unwrap();
}

#[test]
fn payload_ticket() {
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    let (_, work) = reissue(&mut state);
    let seen = work[0].clone();
    let key = seen.capability.ticket;
    let mut map = ResidentPayloads::default();
    let corrupt = std::env::var_os("RESIDENT_BAD_KEY").is_some();
    map.insert(if corrupt { key^1 } else { key }, ((),seen));
    assert_eq!(map.iter().next().unwrap().0, &key);
}

#[test]
fn wrong_session_precedes_owner() {
    let app = requests(8, None);
    let make = move || exact_core_engine::CoreEngine::compiled(&app, 7);
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    let (_, work) = reissue(&mut state);
    let held = &work[0].capability;
    let other = CapabilityInfo{session:8,owner:0,..held.clone()};
    assert_eq!(state.authorize(&other).err(),Some(Verdict::WrongSession));
}

#[test]
fn registry_lifecycle() {
    let fail = std::cell::Cell::new(true);
    let factory = move || if fail.replace(false) { Err("factory unavailable".to_owned()) } else { make() };
    let mut state = State::new(make().unwrap(), Box::new(factory), None, String::new());
    let start = state.checkpoint();
    assert!(state.handle(Op::Reopen(start.clone())).is_err());
    assert_eq!(state.engines.registry.next, 2);
    assert_eq!(state.checkpoint(), start);
    assert!(matches!(state.handle(Op::Open("/".into())), Ok(Answer::Opened(Ok(_)))));
    let point = state.checkpoint();
    for slot in [2, 1] {
        assert!(matches!(state.handle(Op::Reopen(point.clone())), Ok(Answer::Url(_))));
        let r = state.engines.registry;
        assert_eq!((r.live, r.retired, r.candidate, r.borrow), (slot, 0, 0, 0));
        assert_eq!(state.checkpoint(), point);
    }
    assert!(matches!(state.handle(Op::Post(Event::Back)), Ok(Answer::Verdict(_))));
    let r = state.engines.registry;
    assert_eq!((r.generation, r.next, r.last_post, r.post, r.verdict), (3, 6, 1, 0, 0));
}
