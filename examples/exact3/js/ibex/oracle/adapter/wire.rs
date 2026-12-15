fn validate_plan_list_bytes(bytes: &[u8]) -> Result<(), RuntimeFault> {
    if u32::try_from(bytes.len()).is_err() {
        return Err(RuntimeFault::BadArguments {
            detail: "plan argument bytes exceed the K slice limit".into(),
        });
    }
    let code = crate::k::ibx_list(bytes).expect("K list trap");
    let n = code >> 32;
    let detail = match code & 0xffff_ffff {
        0 => return Ok(()),
        1 => "truncated plan argument bytes".into(),
        2 => "arguments are not one plan list value".into(),
        3 => "non-finite number argument".into(),
        4 => format!("unknown argument value tag {n}"),
        5 => format!("argument collection count {n} exceeds remaining bytes"),
        6 => "invalid UTF-8 string argument".into(),
        7 => "argument nests deeper than 64".into(),
        8 => format!("trailing {n} bytes in argument list"),
        _ => unreachable!(),
    };
    Err(RuntimeFault::BadArguments { detail })
}

fn charge(&mut self, vm: &mut Vm, units: u64) -> Result<(), ReplyDecodeErr> {
    let mut state = [self.steps as u64, self.pending_fuel, 0];
    let send = crate::k::ibx_charge(&mut state, units, vm.deadline().is_some(), false).unwrap();
    self.steps = state[0] as usize;
    self.pending_fuel = state[1];
    if send {
        self.charge_vm(vm, state[2])
    } else {
        Ok(())
    }
}

fn finish(&mut self, vm: &mut Vm, units: u64) -> Result<(), ReplyDecodeErr> {
    let mut state = [self.steps as u64, self.pending_fuel, 0];
    assert!(crate::k::ibx_charge(&mut state, units, false, true).unwrap());
    self.pending_fuel = state[1];
    self.charge_vm(vm, state[2])
}

fn make_room(&mut self, additional: usize) -> Result<(), ReplyDecodeErr> {
    let cap = self.out.capacity();
    let len = self.out.len();
    let next = crate::k::ibx_room(
        len as u64,
        cap as u64,
        self.limit_bytes as u64,
        additional as u64,
    )
    .unwrap() as usize;
    let refused = || {
        ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded {
            limit_bytes: self.limit_bytes,
        })
    };
    if next == 0 && additional != 0 {
        return Err(refused());
    }
    if next > cap {
        self.out
            .try_reserve_exact(next - len)
            .map_err(|_| refused())?;
    }
    Ok(())
}

fn check_collection_budget(&self, len: usize, elem_min_bytes: usize) -> Result<(), ReplyDecodeErr> {
    if crate::k::ibx_collection(
        self.out.len() as u64,
        self.limit_bytes as u64,
        len as u64,
        elem_min_bytes as u64,
    )
    .unwrap()
    {
        Ok(())
    } else {
        Err(ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded {
            limit_bytes: self.limit_bytes,
        }))
    }
}

fn format_index(idx: usize, buf: &mut [u8; 20]) -> &str {
    let pos = crate::k::ibx_index(idx as u64, buf).unwrap();
    std::str::from_utf8(&buf[pos as usize..]).unwrap()
}
fn decode_plan_bytes_args_to_vm() {
    let mut r = PlanBytesReader(bytes);
    let count = r.read_list_len()?;
    let arity = shapes.map_or(0, |s| s.len());
    let saved = vm.roots.handles.len();
    let mut cursor = [0];
    let mut done = 0;
    let mut fault = None;
    let mut next = None;
    loop {
        done = crate::k::ibx_args(
            &mut cursor,
            count as u64,
            arity as u64,
            shapes.is_some(),
            done,
            fault.is_none(),
        )
        .unwrap();
        match done {
            1 => match r.decode_to_js(vm, shapes.and_then(|s| s.get(cursor[0] as usize)), 1) {
                Ok(v) => next = Some(v),
                Err(e) => fault = Some(e),
            },
            2 => {
                vm.push_root(next.take().unwrap());
            }
            3 => fault = r.finish().err(),
            4 => {
                let out = (0..count).map(|i| vm.root_at(saved + i)).collect();
                vm.pop_roots(saved);
                return Ok(out);
            }
            5 => {
                vm.pop_roots(saved);
                return Err(fault.unwrap());
            }
            6 => {
                return Err(RuntimeFault::BadArguments {
                    detail: format!("expected {arity} arguments, got {count}"),
                })
            }
            _ => unreachable!(),
        }
    }
}
fn min_elem_bytes() {
    let tag = match shape {
        None => 0,
        Some(Shape::Number) => 1,
        Some(Shape::Bool) => 2,
        Some(Shape::String) => 3,
        Some(Shape::List(_)) => 4,
        Some(Shape::Record(_)) => 5,
        Some(Shape::Unit) => 6,
        Some(Shape::Option(_)) => 7,
    };
    crate::k::ibx_element_width(tag).unwrap() as usize
}
