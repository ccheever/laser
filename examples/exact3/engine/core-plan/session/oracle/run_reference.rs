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

// Exercise the pin's exact DATA gate and call into core-data. Retain
// each pc and all nested plan bytes so K must recover the first trap.
include!("stock_sends.rs");

pub fn sends() {
    use exact_core_data::Send;
    use exact_core_plan::ActionError;
    for data in [false, true] {
        for pc in [0, 0x100000012usize, usize::MAX] {
            for number in [0.0, -0.0, f64::MAX, f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
                for count in 0..=4 {
                    let nested = Value::record(vec![
                        Value::str("café"), Value::list(vec![Value::NONE, Value::some(Value::Number(number))]),
                    ]);
                    let mut sends = vec![
                        Send {pc: 1, index: 0, source: exact_plan::StrId(1), args: vec![]},
                        Send {pc: 9, index: 0, source: exact_plan::StrId(1), args: vec![Value::Unit]},
                        Send {pc, index: 0, source: exact_plan::StrId(1), args: vec![Value::Bool(false), nested, Value::NONE]},
                        Send {pc: 48, index: 0, source: exact_plan::StrId(1), args: vec![Value::Number(f64::INFINITY)]},
                    ];
                    sends.truncate(count);
                    let mut bytes=Vec::new();
                    let mut words=Vec::new();
                    for send in &sends {
                        words.extend([send.pc as u64, send.args.len() as u64]);
                        for arg in &send.args {
                            bytes.extend(arg.to_bytes());
                            words.push(bytes.len() as u64);
                        }
                    }
                    let scope=SendProbe {sends};
                    let result=if data {validate::<true>(&scope)} else {validate::<false>(&scope)};
                    let output=match result {
                        Err(ActionError::Trap(Trap::NonFiniteSourceArgument {pc: Some(site), argument})) =>
                            [1,site as u64,argument as u64],
                        Ok(()) => [0,0,0],
                        _ => panic!("unexpected send failure"),
                    };
                    super::record_bytes("send_arguments",148,&bytes,&words,&[data.into(),count as u64],0,&output);
                }
            }
        }
    }
}

pub fn boundaries() {
    use exact_core_plan::ActionError;
    use exact_core_eval::ValueError;
    for (action, name) in [("", ""), ("café", "@客户"), ("answer", "slot"), ("😀a", "Ω\0")] {
        for site in 0..3 {
            for (status, error) in [(1, ValueError::Type), (2, ValueError::NonFinite),
                                    (3, ValueError::StringTooLong)] {
                if site == 2 && status == 3 { continue; }
                let err = if site == 0 { ActionError::argument(error, action, name) }
                    else { ActionError::write(error, name) };
                let (tag, a, n) = match err {
                    ActionError::ArgumentType{action, param} => (5, action, param),
                    ActionError::NonFiniteValue{name} => (6, String::new(), name),
                    ActionError::SlotType{slot} => (8, String::new(), slot),
                    ActionError::StringTooLong{name} => (9, String::new(), name),
                    _ => panic!("unexpected boundary variant"),
                };
                let key = [action, name, &a, &n].concat();
                super::record("value_boundary", 149, &key, &[],
                    &[status, site, action.len() as u64, name.len() as u64],
                    0, &[tag, a.len() as u64, n.len() as u64]);
            }
        }
    }
}

// An action simple enough for a scalar store must still use a product's
// private lowerer or interpreter. Force a distinct trap at each boundary.
pub fn linked_actions(plan: &Plan) {
    use exact_core_plan::{ActionError, StyleColumn};
    use exact_plan::{ActionsId, Opcode};
    const BODY: usize = usize::MAX - 15;
    const RUN: usize = usize::MAX - 7;
    fn stop(_: &mut exact_core_eval::Frame<'_>, step: &Step) -> Result<(), Trap> {
        Err(Trap::Malformed { pc: step.pc })
    }
    fn lower(code: &[u8]) -> Result<Vec<Step>, String> {
        let mut steps = exact_core_eval::lower(code)?;
        let mut reader = exact_plan::bytes::Reader::new(code);
        for step in &mut steps {
            if exact_core_eval::instruction(&mut reader).unwrap().0 == Opcode::StoreSlot {
                step.pc = BODY;
                step.run = stop;
            }
        }
        Ok(steps)
    }
    fn run(steps: &[Step], plan: &Plan, scope: &mut dyn Scope) -> Result<Value, Trap> {
        let store = exact_core_eval::handler(Opcode::StoreSlot).unwrap();
        if steps.iter().any(|s| s.pc == BODY || std::ptr::fn_addr_eq(s.run, store)) {
            return Err(Trap::Malformed { pc: RUN });
        }
        exact_core_eval::run(steps, plan, scope)
    }
    for flags in 0..4 {
        let mut links = exact_core_link::dynamic(StyleColumn::Web);
        if flags & 1 != 0 { links.body = lower; }
        if flags & 2 != 0 { links.run = Some(run); }
        let mut session = exact_core_plan::boot_selected(plan, 1, Default::default(), "/", 0., links).unwrap();
        let initial = session.slot(SlotsId(0)).cloned();
        let result = session.action(ActionsId(0), &[]);
        let failed = match result {
            Ok(()) if flags == 0 => false,
            Err(ActionError::Trap(Trap::Malformed { pc: BODY })) if flags == 1 => true,
            Err(ActionError::Trap(Trap::Malformed { pc: RUN })) if flags >= 2 => true,
            other => panic!("linked action {flags}: {other:?}"),
        };
        assert_eq!(initial.as_ref() == session.slot(SlotsId(0)), failed);
        super::record("run_custom", 181, "", &[], &[flags, 6, failed.into()], 0,
            &[failed.into(), if failed {6} else {5}]);
    }
}
