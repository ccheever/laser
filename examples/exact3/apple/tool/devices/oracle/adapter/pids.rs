impl Simulator {
    pub fn start(&mut self, product: &Product, arguments: &[&str]) -> Result<i32> {
        self.start_args(product, arguments, None)
    }

    fn start_args(
        &mut self,
        product: &Product,
        arguments: &[&str],
        tree: Option<&str>,
    ) -> Result<i32> {
        let name = tree.unwrap_or_default();
        let mut d = vec![0; self.id.len() + product.identifier.len() + name.len() + 64];
        let n = device_ffi::at_simulator_launch(
            self.id.as_bytes(),
            product.identifier.as_bytes(),
            name.as_bytes(),
            tree.is_some(),
            &mut d,
        )
        .unwrap();
        let mut args = xcrun_args(&d, n)?;
        args.extend(arguments.iter().map(|s| s.to_string()));
        let answer = run("xcrun", &args)?;
        let used = self.pids.len();
        self.pids.push(0);
        if device_ffi::at_simulator_start(
            answer.as_bytes(),
            &mut self.pids,
            used.try_into().unwrap(),
        )
        .unwrap()
            != 0
        {
            self.pids.truncate(used);
            return Err("launch returned an invalid PID".into());
        }
        Ok(self.pids[used])
    }

    pub fn adopt(&mut self, pid: i32) {
        let used = self.pids.len();
        self.pids.push(0);
        let n =
            device_ffi::at_simulator_adopt(pid, &mut self.pids, used.try_into().unwrap()).unwrap();
        self.pids.truncate(n as usize);
    }

    pub fn stop(&mut self, pid: i32) -> Result<()> {
        if !device_ffi::at_simulator_stop(pid, &mut self.pids, false).unwrap() {
            return Err("refusing to stop a PID this operation did not launch".into());
        }
        crate::terminate(pid)?;
        assert!(device_ffi::at_simulator_stop(pid, &mut self.pids, true).unwrap());
        self.pids.pop();
        Ok(())
    }
}
