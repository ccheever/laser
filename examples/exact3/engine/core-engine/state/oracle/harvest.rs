// Additional test module in the scratch copy. All production bodies and fixtures
// come from the reference. The oracle only projects values and observations.
use super::*;
use exact_core_plan::{ActionError, ReadSite, Trap};
use exact_plan::{ActionsId, SlotsId, Value};
use std::io::Write as _;

mod values;
mod fault;
fn hex(x: &[u8]) -> String {
    x.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn state_vectors() {
    let mut out = std::fs::File::create(std::env::var("CE_VECTORS").unwrap()).unwrap();
    let plan = contract::compile(crate::failure_tests::FIXTURE).unwrap();
    let mut h = crate::failure_tests::Host::new(&plan);
    h.engine.open("/").unwrap();
    let engine = &mut h.engine;
    let session = engine.session.as_ref().unwrap();
    let owners: Vec<_> = plan.slots.iter().map(|s| s.owner.is_some() as u8).collect();
    let ids: Vec<_> = plan.slots.iter().enumerate().filter(|(_,s)| s.owner.is_none()).map(|(i,_)| i).collect();
    let initial = journal::initial_writes(&plan, session);
    assert_eq!(initial.len(), ids.len());
    writeln!(out,"roots\t{}\t{:?}",hex(&owners),ids).unwrap();
    let mut write = |id: usize, v: &Value, w: Write| {
        let mut b = Vec::new();
        values::encode(v, &mut b);
        assert_eq!(w.source,None);
        writeln!(out,"write\t{}\t{}\t{}",hex(plan.str(plan.slots[id].name).as_bytes()),hex(&b),hex(format!("{}{}",w.slot,w.value).as_bytes())).unwrap();
    };
    for (&id,w) in ids.iter().zip(initial) {
        write(id,session.slot(SlotsId(id as u32)).unwrap(),w);
    }
    for v in [Value::Bool(false),Value::Unit,Value::Option(None),Value::some(Value::Bool(true)),
        Value::str("a\nß𐀀\t\0\r\u{7}\"\\"),Value::Number(f64::NAN),Value::Number(-0.0),
        Value::Number(0.125),Value::Number(7.),Value::Number(19.),Value::Number(1e15),
        Value::record(vec![Value::list(vec![]),Value::some(Value::Number(-3.5))])] {
        write(0,&v,journal::write(&plan,SlotsId(0),&v));
    }
    for (i,v) in Verdict::ALL.iter().copied().enumerate() {
        let mut turns=Vec::new();
        let mut a=Arrival::try_from(i as f64).unwrap();
        if i%2==1 { a=a.with_observation(38.).unwrap(); }
        let a=(i!=0).then_some(a);
        let effects=exact_core_plan::WorkEvents{released:vec![8,9],cancelled:vec![2]};
        journal::record_with_arrival(&mut turns,i as u64+7,"/é",Cause::Deliver(123),v,vec![],effects,a);
        let t=&turns[0];
        let Cause::Deliver(c)=t.cause else {panic!()};
        assert!(t.reads.is_empty() && t.writes.is_empty());
        assert_eq!(t.released,[8,9]);
        assert_eq!(t.cancelled,[2]);
        let bits=|a:Option<Arrival>| [a.map_or(0,|a| !a.ms().to_bits()), a.and_then(|a|a.observed_ms()).map_or(0,|x| !x.to_bits())];
        writeln!(out,"turn\t{i}\t{:?}\t{}\t{c}\t{}\t{}\t{:?}",bits(a),t.index,t.verdict as u32,hex(t.url.as_bytes()),bits(t.arrival)).unwrap();
    }
    use ActionError as A;
    use refusal::Reason as ReasonRow;
    let refused = CoreVerdict::Refused(RefusalCause::Fault(CoreFault::LayoutRefused(LayoutRefusalKey::GridTrackLimit)));
    let cases = vec![
        A::UnknownAction(ActionsId(42)),
        A::Event(exact_core_regions::mounted::EventError::ControlPayload("type".into())),
        A::Trap(Trap::NoResult),
        A::Trap(Trap::NonFiniteSourceArgument{pc:Some(3),argument:2}),
        A::Trap(Trap::UnwrapNone{pc:4}.at(ReadSite::Binding(exact_plan::BindingsId(5)))),
        A::Trap(Trap::Constraint("layout.limit. fix it").at(ReadSite::Region(3))),
        A::Core(CoreVerdict::ResourceExhausted),
        A::Core(CoreVerdict::Door(exact_core::door::DoorVerdict::Busy)),
        A::Core(CoreVerdict::InvalidPlan(CoreFault::TypeMismatch)),
        A::Core(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::InvalidPlan))),
        A::Core(refused),
        A::Arity{action:"act".into(),expected:2,actual:42},
        A::ArgumentType{action:"name".into(),param:"入力".into()},
        A::NonFiniteValue{name:"a\"b\n".into()}, A::NonFiniteDerive{name:"d".into()},
        A::SlotType{slot:"t".into()}, A::StringTooLong{name:"x".into()},
        A::NonFiniteClock,A::ClockOutOfRange,A::MissingRouter,A::RouterRefused,
        A::Core(CoreVerdict::ResourceExhausted),
    ];
    for (i,error) in cases.into_iter().enumerate() {
        let f=fault::project(&error,Some(&plan));
        let id=(i!=21).then_some(ActionsId(0));
        let (reason,v)=ReasonRow::delivery(id,error);
        let key=reason.key::<0>();
        let windows=reason.key::<65536>();
        let name=id.map_or("",|id| plan.str(plan.action(id).name));
        let (tag,retry,msg)=match &reason {
            ReasonRow::Named(_)=>(0,false,String::new()),
            ReasonRow::Action(a)=>(2,a.retry,a.message(&plan)),
            _=>unreachable!(),
        };
        let input=serde_json::json!([f.kind,f.core,f.layout,f.field,f.names,f.chain,f.x,f.y,name,id.is_some()]);
        let result=serde_json::json!([tag,v as u32,retry,key,windows,msg]);
        writeln!(out,"fault\t{input}\t{result}").unwrap();
    }
    for (site,outer) in [(ReadSite::Derive(exact_plan::DerivesId(0)),1),(ReadSite::Resource(0),3)] {
        let reason=ReasonRow::Action(ActionRefusal::new(None,A::Trap(Trap::NoResult.at(site)),false));
        writeln!(out,"reader\t{outer}\t{}",reason.key::<0>()).unwrap();
    }
    for i in 0..=17 {
        let q=engine.take_posted().unwrap();
        let count=q.len();
        engine.restore_posted(q).unwrap();
        let at=i as f64*10.;
        let verdict=engine.post_at(Event::Back,at);
        writeln!(out,"post\t{i}\t{count}\t{}\t{}\t{}",at.to_bits(),verdict as u32,engine.posted_len()).unwrap();
    }
    let batch=engine.take_posted().unwrap();
    assert!(!batch.is_empty());
    assert_eq!(engine.post_at(Event::Back,1.),Verdict::Queued);
    assert_eq!(engine.restore_posted(batch),Err(Verdict::OutOfOrder));
    engine.take_posted().unwrap();
    for i in 0..=8 {
        let mut log=TurnLog::default();
        log.forgotten=3;
        for j in 0..i {
            let at=log.next_index();
            journal::record_with_arrival(&mut log.turns,at,"/",Cause::Deliver(3),Verdict::CommitRefused,vec![],Default::default(),None);
            if j%2==0 {log.refused.push((at,ReasonRow::Named("test")));}
        }
        for before in [0,3,4,6,u64::MAX] {
            let old=log.forgotten;
            let len=log.turns.len();
            let kept=log.since(before).len();
            let next=log.next_index();
            let result=log.forget(before);
            writeln!(out,"forget\t{old}\t{len}\t{before}\t{kept}\t{next}\t{result}").unwrap();
        }
    }
    for width in [0,1,63,64,65,-1,320*64,i32::MAX,i32::MIN] {
        let mut w=WindowState::new(Constraints::new(width,41000),BodyFont::default(),None);
        w.insets=[width,0,-9,81];
        let env=w.layout_env();
        writeln!(out,"env\t{width}\t{}\t{}\t{}",env.viewport[0].to_bits(),env.safe_area[0].to_bits(),w.font_points().to_bits()).unwrap();
    }
}
