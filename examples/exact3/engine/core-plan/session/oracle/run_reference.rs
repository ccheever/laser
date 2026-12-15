use exact_core_eval::{Scope,Step,Trap};
use exact_plan::{Plan,SlotsId,Value};

include!("stock_eval.rs");

struct Observer {
    count: u64,
    fail: bool,
}
impl Scope for Observer {
    fn executable(&self, _:u32) -> Option<std::rc::Rc<[Step]>> { None }
    fn cut(&self, _: Option<u32>) -> Option<u16> { None }
    fn slot(&mut self, id: SlotsId, pc: usize) -> Result<Value, Trap> {
        self.count += 1;
        if self.fail { Err(Trap::Malformed {pc}) } else { Ok(Value::Number(id.0 as f64)) }
    }
}

fn probe(_: &[Step], _: &Plan, scope: &mut dyn Scope) -> Result<Value,Trap> {
    scope.slot(SlotsId(27), 41)
}

pub fn cases(plan: &Plan) {
    for handle in [0u32, 1, 21, u32::MAX] {
        let linked = (handle!=0).then_some(probe as crate::RunLink);
        for fail in [false,true] {
            let mut observed = Observer {count:0,fail};
            let response = eval(linked, &[], plan, &mut observed);
            let status = match response {
                Err(Trap::Malformed {pc:0}) => 8,
                Err(Trap::Malformed {pc:41}) => 6,
                Ok(Value::Number(27.)) => 5,
                _ => panic!("unexpected dispatch reply {response:?}"),
            };
            let selected = observed.count * u64::from(handle);
            super::record("run_links", 128, "", &[], &[handle.into(), 5, fail.into()], 0,
                          &[selected, observed.count, status]);
        }
    }
}
