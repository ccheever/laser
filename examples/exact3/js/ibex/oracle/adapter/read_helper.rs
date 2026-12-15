fn ibx_bad_argument(fault: u32, value: u64) -> RuntimeFault {
    let mut buf = [0; 80];
    let n = crate::k::ibx_read_error(fault, value, &mut buf).expect("K reader diagnostic");
    assert!(n > 0);
    RuntimeFault::BadArguments {
        detail: std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned(),
    }
}

impl PlanBytesReader<'_> {
    fn ibx_step(&mut self, op: u32, depth: usize) -> Result<crate::k::IbxRead, RuntimeFault> {
        // A single token consumes at most MAX_COUNT + 4, even on a larger stream.
        let window = self.0.get(..u32::MAX as usize).unwrap_or(self.0);
        let step = crate::k::ibx_read(window, op, depth as u64).expect("K token trap");
        self.0 = &self.0[step.used as usize..];
        if step.fault != 0 {
            return Err(ibx_bad_argument(step.fault, step.value));
        }
        Ok(step)
    }
}
