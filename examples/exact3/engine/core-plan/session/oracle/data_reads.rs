mod data_reads {
    use exact_core_eval::{ResourcePart,Trap};
    use exact_plan::SlotsId;
    use std::{cell::Cell,collections::BTreeMap};

    #[derive(Clone, Copy)]
    enum Value { Bool(bool), Option(Option<()>), Aggregate, Slot }
    struct Trace { flags:u64, calls:Cell<u64> }
    impl Trace {
        fn note(&self, n:u64) {
            self.calls.set(self.calls.get()*10+n);
        }
        fn address(&self) -> usize {
            if self.flags&8!=0 { (u32::MAX as u64+1) as usize } else { u32::MAX as usize }
        }
        fn failure_cell(&self, i:usize) -> Option<usize> {
            assert_eq!(i,45);
            self.note(3);
            (self.flags&4!=0).then_some(self.address())
        }
        fn read(&self, cell:usize, _:(), _: &mut ()) -> Option<&Value> {
            self.note(5);
            assert_eq!(cell,self.address());
            if self.flags&32==0 { return None; }
            if self.flags&64!=0 { Some(&Value::Option(Some(()))) } else { Some(&Value::Option(None)) }
        }
        fn cell(&self, i:usize, _:ResourcePart) -> usize {
            self.note(4);
            assert_eq!(i,45);
            self.address()
        }
        fn aggregate(&self, i:usize, question:Option<&u32>) -> Option<&Value> {
            self.note(7);
            assert_eq!(i,45);
            assert_eq!(question.copied(),(self.flags&128!=0).then_some(77));
            (self.flags&16!=0).then_some(&Value::Aggregate)
        }
    }
    mod data {
        pub(super) fn mutation_cell(t:&super::Trace,i:usize,failed:bool)->usize {
            t.note(if failed {2} else {1});
            assert_eq!(i,45);
            t.address()
        }
    }
    struct State<'a> {
        mutation_start:&'a Trace, graph:&'a Trace, data:Option<&'a Trace>,
    }
    impl State<'_> {
        fn failure_cell(&self,i:usize)->Option<usize> { self.graph.failure_cell(i) }
    }
    struct Reader<'a, const DATA:bool> {
        state:State<'a>, reads:(), changes:(), questions:Option<&'a BTreeMap<usize,u32>>,
    }
    impl<const DATA:bool> Reader<'_, DATA> {
        fn slot(&self, slot:SlotsId, pc:usize) -> Result<Value,Trap> {
            self.state.graph.note(6);
            assert_eq!(slot.0,u32::MAX);
            if self.state.graph.flags&32==0 { return Err(Trap::BadScope {pc,depth:3}); }
            Ok(Value::Slot)
        }
    }
    include!("data_callbacks.rs");

    fn query<const DATA:bool>(kind:u64,flags:u64,part:ResourcePart) {
        let t=Trace{flags,calls:Cell::new(0)};
        let q=BTreeMap::from([(45,77)]);
        let state=State{mutation_start:&t,graph:&t,data:(flags&2!=0).then_some(&t)};
        let mut reader=Reader::<DATA>{state,reads:(),changes:(),questions:(flags&128!=0).then_some(&q)};
        let reply=match kind {
            0|1=>reader.mutation(45,kind==1,91),
            2=>reader.mutation_failure(45,91),
            3=>reader.resource_failure(45,91),
            _=>reader.resource(45,part,91),
        };
        let status=match reply {
            Ok(Value::Bool(b))=>11+u64::from(b),
            Ok(Value::Aggregate)=>13,
            Ok(Value::Option(_)|Value::Slot)=>10,
            Err(Trap::Malformed{pc:91})=>8,
            Err(Trap::BadScope{pc:91,depth:3})=>9,
            _=>panic!("unexpected scope result"),
        };
        super::record(&format!("data_query_{kind}"),158,"",&[],
                      &[kind,flags,t.address() as u64],0,&[status,t.calls.get()]);
    }
    pub fn cases() {
        use ResourcePart::*;
        let parts=[Value,Pending,Failed,Current,HasMore,Capped,PendingMore,FailedMore,FailureMore];
        for kind in 0..13u64 {
            for flags in 0..256 {
                let part=parts[kind.saturating_sub(4) as usize];
                if flags&1!=0 { query::<true>(kind,flags,part); }
                else { query::<false>(kind,flags,part); }
            }
        }
    }
}
