// Appended as a child of the existing state tests in a scratch Cargo tree.
// All production functions and the original test bodies are unchanged.
use super::*;
use serde_json::json;

#[test]
fn resident_vectors() {
    let mut rows = Vec::new();
    let mut seed = 0x93ed_0051_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for site in [0, 1, 17, u32::MAX as u64].into_iter().chain((0..12).map(|_| next() >> 32)) {
        for id in [None, Some(0), Some(1), Some(u32::MAX - 1)] {
            let key = MountKey::new(site, id, vec!["row".into()]);
            let address = key.address;
            let wire = key.record();
            rows.push(json!(["mount", site, id, address, wire.site, wire.use_id]));
        }
    }
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    let (old, current) = reissue(&mut state);
    for seen in [old, current].into_iter().flatten() {
        let ticket = seen.capability.ticket;
        let entry = Entry::Deliver(ticket, None);
        for prefix in [0, 1, u64::MAX, next()] {
            rows.push(json!(["digest", prefix, format!("{entry:?}"), entry.digest(prefix)]));
        }
    }
    for entry in [Entry::Open("/".into()), Entry::Open("/items/1".into()), Entry::Edit,
                  Entry::Event(Event::Back, None)] {
        let input = match &entry {
            Entry::Event(e, _) => format!("Event({e:?})"),
            _ => format!("{entry:?}"),
        };
        for prefix in [0, 1, u64::MAX, next()] {
            rows.push(json!(["digest", prefix, input, entry.digest(prefix)]));
        }
    }
    rows.push(json!(["digest", 0, "", crate::digest(0, b"")]));
    more(&mut rows);
    checkpoints(&mut rows);
    let mut actor = State::new(make().unwrap(), Box::new(make), None, String::new());
    let (_, work) = reissue(&mut actor);
    let cap = &work[0].capability;
    for (ticket, spend) in [(0,false),(u64::MAX,false),(cap.ticket,false),(cap.ticket,true)] {
        if spend { answer(&mut actor, cap); }
        let result = actor.holds(&Until::Settled(ticket));
        rows.push(json!(["settled",ticket,actor.books.outstanding.contains(&ticket),
            actor.books.held.contains_key(&ticket),result.is_ok(),result.unwrap_or_else(|v|v)]));
    }
    std::fs::write(std::env::var_os("RESIDENT_VECTORS").unwrap(),
        rows.iter().map(|r| format!("{r}\n")).collect::<String>()).unwrap();
}

fn more(rows: &mut Vec<serde_json::Value>) {
    use exact_engine_api::{Kind, Recovery};
    let kind = |c: &CapabilityInfo| match c.kind {
        Kind::OneShot => 0, Kind::Subscription => 1,
        Kind::Durable(Recovery::Idempotent) => 2, Kind::Durable(Recovery::Unknown) => 3,
    };
    for count in [8, 64] {
        let app = requests(count, None);
        let make = move || exact_core_engine::CoreEngine::compiled(&app, 7);
        let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
        let (old, current) = reissue(&mut state);
        let c = &current[0].capability;
        let prior = &old[0].capability;
        let encode = |v: &CapabilityInfo| {
            // Generations are process-local. Rename only these opaque identities.
            let generation = if v.generation == c.generation { 1 } else if v.generation == prior.generation { 2 } else { 3 };
            json!([v.session, generation, v.owner, kind(v), v.ticket])
        };
        for claimed in [c.clone(), prior.clone(), CapabilityInfo{ticket: c.ticket+count as u64,..c.clone()},
                         CapabilityInfo{session: 8,..c.clone()}, CapabilityInfo{owner: 0,..c.clone()},
                         CapabilityInfo{kind: Kind::Subscription,..c.clone()}, CapabilityInfo{generation: u64::MAX,..c.clone()},
                         CapabilityInfo{owner: 0, ..prior.clone()}, CapabilityInfo{session: 8,..prior.clone()},
                         CapabilityInfo{session: 8, owner: 0,..c.clone()},
                         CapabilityInfo{session: 8, kind: Kind::Subscription,..c.clone()},
                         CapabilityInfo{session: 8, owner: 0, kind: Kind::Subscription,..prior.clone()},
                         CapabilityInfo{owner: 0, kind: Kind::Subscription,..prior.clone()},
                         CapabilityInfo{kind: Kind::Subscription,..prior.clone()}] {
            state.authorization_counts.set([0;4]);
            let verdict = state.authorize(&claimed).err().unwrap_or(Verdict::Accepted);
            let held = state.books.held.get(&claimed.ticket).map(|(_, w)| encode(&w.capability));
            let ram = state.abandoned.get_ram(claimed.ticket, claimed.generation).map(|a| encode(&a.capability));
            rows.push(json!(["auth",encode(&claimed),held,ram,state.authorization_counts.get(),verdict as u32]));
        }
    }
    for (taken,wanted) in [(false,None),(true,Some(1)),(false,Some(2)),(true,None)] {
        let (_app, mut s) = hostless_edit_app("resident-hold");
        if taken { s.handle(Op::TakeRevision).unwrap(); }
        let before = [s.seen.engine, s.seen.presented];
        let result = s.holds(&Until::Presented(wanted));
        let met = result.is_ok();
        rows.push(json!(["presented", before, wanted, s.seen.engine, s.seen.presented, s.between.len(),
                        met, result.unwrap_or_else(|err|err)]));
    }
    for (left,right) in [(vec![],vec![]),(vec![0,2,8],vec![1,2,9]),(vec![1,4,6],vec![]),
                         (vec![],vec![0,1,3]),(vec![0,1,2],vec![0,1,2])] {
        let collect = |v:&Vec<u64>| v.iter().map(|n| MountKey::new(*n,None,vec![])).collect();
        let (a,b,ended)=delta(&collect(&left),&collect(&right));
        let sites = |v:Vec<MountKey>|v.into_iter().map(|k|k.record().site).collect::<Vec<_>>();
        rows.push(json!(["delta", left, right, sites(a), sites(b), ended]));
    }
}

fn checkpoints(rows: &mut Vec<serde_json::Value>) {
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    state.handle(Op::Open("/".into())).unwrap();
    state.handle(Op::Resize(Viewport { width: 320., height: 568., font: 21. })).unwrap();
    state.handle(Op::TakeRevision).unwrap();
    state.between.push((1, Between::ResetPresentation));
    for cursor in 0..=state.between.len() {
        let mut bytes = String::new();
        let calls = state.between[..cursor].iter().map(|(at, entry)| {
            let start = bytes.len();
            let op = match entry.call() {
                Some(call) => {
                    bytes.push_str(&format!("{:?}", (at,call)));
                    if matches!(call,Op::Resize(_)) {18} else {17}
                }
                None => 0,
            };
            json!([at,op,start,bytes.len()-start])
        }).collect::<Vec<_>>();
        let base = state.digests[1];
        let checkpoint = state.checkpoint_parts(1, cursor);
        rows.push(json!(["parts",base,calls,bytes,checkpoint]));
    }
    for failure in [exact_engine_api::FailureKind::Network, exact_engine_api::FailureKind::Timeout,
                    exact_engine_api::FailureKind::Refused, exact_engine_api::FailureKind::Status,
                    exact_engine_api::FailureKind::Decode] {
        let mut s = State::new(make().unwrap(), Box::new(make), None, String::new());
        s.handle(Op::Open("/".into())).unwrap();
        let mut work = take_work(&mut s);
        s.handle(Op::Answer {
            capability: work.remove(0).capability,
            reply: Reply::Failed {kind: failure, message: "fixture failure".into()},
        }).unwrap();
        rows.push(json!(["advance",s.digests[1],false,false,false,format!("{:?}",s.journal[1]),s.digests[2]]));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture/routes/app.contract");
    let build = move || exact_core_engine::CoreEngine::from_app(&root, 7);
    let mut s = State::new(build().unwrap(), Box::new(build), None, String::new());
    s.handle(Op::Open("/items/1".into())).unwrap();
    for id in ["refused","increment"] {
        let Answer::Answered(Answered::Node(Some(node))) = s.handle(Op::Sync(Question::Find{test_id:id.into()})).unwrap() else { panic!() };
        let prior = *s.digests.last().unwrap();
        let event = Event::Press{node};
        let Answer::Verdict(v) = s.handle(Op::Input(event.clone())).unwrap() else {panic!()};
        rows.push(json!(["advance", prior, true, false, v==Verdict::CommitRefused,
                        format!("Event({event:?})"),s.digests.last().unwrap()]));
    }
}
