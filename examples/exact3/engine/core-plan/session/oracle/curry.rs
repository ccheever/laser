mod curry {
    use exact_plan::{ArgsId, ArgsRange};
    use std::cell::Cell;

    struct Arm { curried: ArgsRange }
    struct State { run: () }
    struct Arg { expr: u32 }
    struct Plan { stop: u64, mode: u64, order: Cell<u64> }
    struct Caller<'a> { plan: &'a Plan }
    enum Trap { Malformed { pc: usize }, Evaluation }
    enum EventError { Argument(Trap) }
    enum ActionError { Event(EventError) }
    impl Plan {
        fn arg(&self, id: ArgsId) -> Arg { Arg { expr: id.0 } }
        fn code(&self, id: u32) -> (&Self, u64) { (self, id.into()) }
        fn visit(&self, arg:u64, mode:u64) -> bool {
            self.order.set(self.order.get()*10 + mode);
            self.stop==arg && self.mode==mode
        }
    }
    mod exact_core_eval {
        pub(super) fn lower((plan,id):(&super::Plan,u64)) -> Result<u64,()> {
            if plan.visit(id,1) { Err(()) } else { Ok(id) }
        }
    }
    fn eval(_:(), step:&u64, plan:&Plan, _: &mut ()) -> Result<u64,Trap> {
        if plan.visit(*step,2) { Err(Trap::Evaluation) } else { Ok(*step) }
    }
    impl Caller<'_> {
        fn apply(&self, widths:u64, mut args:Vec<u64>) -> Result<Vec<u64>,ActionError> {
            let state=State {run:()};
            let mut snapshot=();
            for frame in 0..3 {
                let ua=Arm {curried:ArgsRange { start:1+2*frame, len:((widths>>(frame*2))&3) as u32 }};
                include!("curry_reference.rs");
            }
            Ok(args)
        }
    }

    pub fn cases() {
        for widths in 0..64 {
            if (0..3).any(|i| (widths>>(2*i))&3==3) { continue; }
            for payload in 0..=2 {
                for fault in 0..=12 {
                    let stop=(fault+1)/2;
                    let mode=2-fault%2;
                    let plan=Plan{stop,mode,order:Cell::new(0)};
                    let reply=Caller {plan:&plan}.apply(widths,(7..7+payload).collect());
                    let (status,result)=match reply {
                        Err(ActionError::Event(EventError::Argument(Trap::Malformed {pc:0})))=>(3,0),
                        Err(ActionError::Event(EventError::Argument(Trap::Evaluation)))=>(4,0),
                        Ok(values)=>(0,values.into_iter().fold(0,|acc,v|acc*10+v)),
                        _=>panic!("unexpected pc"),
                    };
                    super::record(&format!("curry_{payload}"),159,"",&[],
                                  &[widths,payload,stop,mode],0,&[status,result,plan.order.get()]);
                }
            }
        }
    }
}
