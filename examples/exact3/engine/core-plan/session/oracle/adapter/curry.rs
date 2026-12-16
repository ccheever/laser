// The evaluator loans typed Values. K requests each lowering and
// evaluation, then emits their final order after all frames resolve.
#[derive(Default)]
struct Curried {
    seq: [u64; 21],
    values: Vec<Option<Value>>,
}

impl Curried {
    fn request(&mut self, op: u32, arg: u64, result: u64) -> u32 {
        port::native::ffi::cp_session_curry(op, arg, result, &mut self.seq).unwrap()
    }

    fn bind<const DATA: bool>(&mut self, plan: &Plan, image: &mut Image<'_, DATA>,
                               start: u64, len: u64) -> Result<(), ActionError> {
        let mut op = self.request(0, start, len);
        if cfg!(debug_assertions) && op == 1 && std::env::var("CP_CURRY_FAULT").as_deref() == Ok("skip") {
            op = self.request(1, start, 0);
        }
        let mut steps = None;
        let mut failure = None;
        loop {
            let at = self.seq[1];
            let ok = match op {
                0 => return Ok(()),
                1 => {
                    let code = plan.code(plan.arg(exact_plan::ArgsId(at as u32)).expr);
                    steps = exact_core_eval::lower(code).ok();
                    steps.is_some()
                }
                2 => match eval(image.state.run, steps.take().as_ref().unwrap(), plan, image) {
                    Ok(value) => { self.values.push(Some(value)); true }
                    Err(trap) => { failure = Some(trap); false }
                },
                3 => return Err(ActionError::Event(EventError::Argument(Trap::Malformed { pc: 0 }))),
                4 => return Err(ActionError::Event(EventError::Argument(failure.unwrap()))),
                code => panic!("component argument status {code}"),
            };
            op = self.request(op, at, u64::from(ok));
        }
    }

    fn finish(mut self, args: Vec<Value>) -> Vec<Value> {
        if self.values.is_empty() { return args; }
        let payload = args.len() as u64;
        self.values.extend(args.into_iter().map(Some));
        let corrupt = cfg!(debug_assertions)
            && std::env::var("CP_CURRY_FAULT").as_deref() == Ok("reply");
        (0..self.values.len()).map(|i| {
            let i = if corrupt { self.values.len() - 1 - i } else { i };
            let loan = port::native::ffi::cp_session_curry_loan(i as u64, payload, &self.seq).unwrap();
            self.values[loan as usize - 1].take().unwrap()
        }).collect()
    }
}
