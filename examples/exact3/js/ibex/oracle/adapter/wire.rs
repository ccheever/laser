fn validate_plan_list_bytes(bytes: &[u8]) -> Result<(), RuntimeFault> {
    let code = crate::k::ibx_list(bytes).expect("K list trap");
    let n = code >> 32;
    let detail = match code as u32 {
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
