
#[test]
fn cd_path_directory() {
    use exact_plan::{builder::PlanBuilder, SlotsId};
    use exact_core::door::{CapabilityClass,OwnerKind,ScopeId};
    let mut b = PlanBuilder::new(0,0);
    let ty = b.primitive(TypeKind::String);
    let source=b.source("read",&[],ty);
    b.source("read",&[ty],ty);
    b.resource("feed","read",&[],ty,None);
    for url in ["/first","/last"] {
        b.fetch(source,"GET",url,"",&[],&[],"","","");
    }
    for id in [7,3,7] { b.mutation("save", SlotsId(id),ty); }
    let link=FetchLink{request:|_,_,_,_|unreachable!(),reply:|_,_,_,_,_|None,
                       failure:None,page:None};
    let plan=b.plan();
    let loaded=SOURCES(plan,|_|Ok(vec![]),Some(link),vec![],&[],None,None,None);
    assert!(loaded.is_ok());
    let book=loaded.unwrap();
    let data=(book.as_ref() as &dyn core::any::Any).downcast_ref::<Data<true,true,false,false>>().unwrap();
    assert_eq!(data.resources[0].fetch.as_ref().map(|r|plan.str(r.0.url)),Some("/last"));
    let writes=[7,7,8,3].map(|i|(SlotsId(i),Value::NONE));
    let result=book.mutations(plan,vec![],&writes,None,None).unwrap();
    assert!(result.is_some());
    let assigned:Vec<_>=result.unwrap().flags.into_iter().map(|(i,_,_)|i).collect();
    assert_eq!(assigned,[1,2]);
    assert!(book.mutations(plan,vec![],&writes[2..3],None,None).unwrap().is_none());
    assert!(SOURCES(plan,|_|Ok(vec![]),None,vec![],&[],None,None,None).is_err());

    let mut data:Data<true,true,true,true>=Data::default();
    data.next=10;
    assert!(data.live.try_reserve(3).is_ok());
    let cap=|ticket| Capability{ticket,record:CapabilityRecord {
        session_id:u64::MAX,ticket_slot:19,ticket_gen:7,owner_kind:OwnerKind::Durable,
        scope_id:ScopeId::Durable{session_lineage:1,op_id:u64::MAX},
        class:CapabilityClass::Subscription,expected_seq:Some(0),
    }};
    let targets=[Target::Resource(0),Target::Member{family:8,id:usize::MAX},
        Target::Mutation{index:7,source:exact_plan::StrId(8),fetch:Some(4)}];
    for (ticket,t) in [8,1,5].into_iter().zip(targets) {
        data.live.insert(ticket,(cap(ticket),t));
        assert_eq!(data.target(cap(ticket)),Some(t));
        let mut other=cap(ticket);
        other.record.expected_seq=None;
        assert_eq!(data.target(other),None);
    }
    let mut keys=terminal_reload::drain_live_tickets(&data);
    keys.sort_unstable();
    assert_eq!(keys,[1,5,8]);
    #[cfg(debug_assertions)]
    let dump=data.retained_work();
    #[cfg(debug_assertions)]
    assert!(dump.contains("ticket: 8") && dump.contains("op_id: 18446744073709551615"));
    data.resources.push(Resource {
        name:"test".into(),source:"read".into(),ty,context:0,placeholder:Value::NONE,
        baked:None,args:vec![],gate:None,mount:None,family:None,binding:0,fetch:None,
        held:Asked{active:Some(cap(8)),..Default::default()},
    });
    let mut bytes=vec![];
    let map=data.canonical_encode(true,&mut bytes);
    assert_eq!(&bytes[11..19],&0u64.to_le_bytes());
    assert_eq!(map.get(&8),Some(&0));
    assert_eq!(map.get(&5),Some(&2));
    data.spent(cap(8),Some(Failure::new("e","msg","")),Ok(()));
    assert_eq!(data.pending_failures().len(),1);
    assert_eq!(data.pending_failures()[0].0,targets[0]);
    data.live.insert(8,(cap(8),targets[0]));
    assert!(data.live.remove(&5).is_some());
    assert_eq!(data.target(cap(5)),None);
    assert!(matches!(data.state(cap(5)),TicketState::Consumed));
    data.retired.insert(5);
    assert!(matches!(data.state(cap(5)),TicketState::Cancelled));
    assert!(matches!(data.state(cap(8)),TicketState::Live));
    assert!(matches!(data.state(cap(11)),TicketState::Unknown));
    data.due=mutations::Deadlines::new(1);
    data.due.set(0,Some((0,Due::Then(1))));
    assert_eq!(Book::due(&data),Some((0.,Due::Then(1))));
    data.due.set(0,Some((u64::MAX,Due::Timer(usize::MAX))));
    assert_eq!(data.due.first(),Some((u64::MAX,Due::Timer(usize::MAX))));
    data.due.set(0,Some((0,Due::Then(1))));
    data.polls=Some(Box::new(polls::Samples{entries:vec![polls::Entry {
        resource:2,ty,period:10.,next_ms:-0.,seq:0,marker:None,value:Value::NONE,
    }]}));
    assert_eq!(Book::due(&data).map(|(t,k)|(t.to_bits(),k)),Some((1<<63,Due::Poll(0))));
}
