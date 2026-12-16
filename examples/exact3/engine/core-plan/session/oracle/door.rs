// These providers record the order in which the original settlement
// asks for loans. All branching between them comes from the pin.
mod reply_door {
    use exact_core::{CoreVerdict, door::DoorVerdict};
    use exact_core_plan::{ActionError, WorkTarget};
    use exact_plan::StrId;
    use std::cell::Cell;

    struct Trace(Cell<u64>);
    impl Trace {
        fn note(&self, n:u64) { self.0.set(self.0.get()*10+n); }
    }
    struct Book<'a> {
        trace: &'a Trace,
        target: Option<WorkTarget>,
        reserved: bool,
    }
    impl Book<'_> {
        fn target(&self, _:u32) -> Option<WorkTarget> { self.target }
        fn reply_type(&self, _: &Plan<'_>, _: WorkTarget) -> u32 {
            self.trace.note(3);
            17
        }
        fn reserve_failure(&mut self) -> Result<(),()> {
            self.trace.note(5);
            self.reserved.then_some(()).ok_or(())
        }
    }
    struct Resource { source: u32 }
    struct Plan<'a> {
        trace: &'a Trace,
        source: &'a str,
        resources: [Resource;1],
    }
    impl Plan<'_> {
        fn str(&self, _:u32) -> &str { self.trace.note(6); self.source }
    }
    #[derive(Clone,Copy)]
    struct Offered<'a>(&'a Trace, bool);
    impl Offered<'_> {
        fn conforms(&self, _: &Plan<'_>, ty:u32) -> bool {
            assert_eq!(ty,17);
            self.0.note(4);
            self.1
        }
    }
    struct Mounted<'a> { data: Option<Book<'a>> }
    struct Probe<'a> { plan:Plan<'a>, state:Option<Mounted<'a>> }
    impl<'a> Probe<'a> {
        fn reference(&mut self, select:u32, data_on:bool, reply:Option<(u32,Result<Offered<'a>,()>)>)
            -> Result<(u64,bool),ActionError>
        {
            include!("door_reference.rs")
        }
    }

    pub fn cases() {
        for select in [0,exact_core_plan::STATEFUL,!exact_core_plan::STATEFUL,u32::MAX] {
            for bits in 0..16u64 {
                let (mounted,data,typed,reserved)=(bits&1!=0,bits&2!=0,bits&4!=0,bits&8!=0);
                for offer in 0..3 {
                    for origin in 0..5 {
                        let target=match origin {
                            0|1=>None,
                            2=>Some(WorkTarget::Mutation{index:4,source:StrId(0),fetch:None}),
                            3=>Some(WorkTarget::Resource(0)),
                            _=>Some(WorkTarget::Member{family:2,id:3}),
                        };
                        for source in ["exactAccount","exactAccount!","ExactAccount","exactAccoun"] {
                            if source!="exactAccount" && !(origin==3 && offer==1 && bits==15) { continue; }
                            let trace=Trace(Cell::new(0));
                            let book=Book{trace:&trace,target,reserved};
                            let state=mounted.then_some(Mounted{data:(origin!=0).then_some(book)});
                            let plan=Plan{trace:&trace,source,resources:[Resource{source:0}]};
                            let reply=match offer {
                                0=>None, 1=>Some((42,Ok(Offered(&trace,typed)))), _=>Some((42,Err(()))),
                            };
                            let result=Probe{plan,state}.reference(select,data,reply);
                            let (out,account)=match result {
                                Ok(v)=>v,
                                Err(ActionError::MissingRouter)=>(10,false),
                                Err(ActionError::Core(CoreVerdict::Door(DoorVerdict::InvalidIdentity)))=>(11,false),
                                Err(ActionError::Core(CoreVerdict::Door(DoorVerdict::WrongClass)))=>(12,false),
                                Err(ActionError::Core(CoreVerdict::ResourceExhausted))=>(13,false),
                                _=>panic!("unexpected preflight"),
                            };
                            super::record("reply_door",153,source,&[],
                                &[select.into(),data.into(),offer,mounted.into(),origin,typed.into(),reserved.into()],
                                0,&[out,account.into(),trace.0.get()]);
                        }
                    }
                }
            }
        }
    }
}
