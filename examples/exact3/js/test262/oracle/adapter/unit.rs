fn run(&mut self, unit: Unit) -> Result<(), Failure> {
    let (mut host, mut harness, mut program) = (Some(unit.host), unit.harness, Some(unit.program));
    let mut result = None;
    let mut step = 0;
    loop {
        step = crate::ffi::t262_unit(step, unit.lockdown, harness.is_some(), unit.module).unwrap();
        match step {
            0 => return Ok(()),
            1 => {
                self.run_bytes(host.take().unwrap())?;
            }
            2 => self.vm()?.lockdown_intrinsics(),
            3 => {
                self.run_bytes(harness.take().unwrap())?;
            }
            4 => result = Some(self.run_bytes(program.take().unwrap())?),
            5 => self.evaluation = Some(self.vm()?.pin_host_root(result.take().unwrap(), 0)),
            _ => unreachable!(),
        }
    }
}
