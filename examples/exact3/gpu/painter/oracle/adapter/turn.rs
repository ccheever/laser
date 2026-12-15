impl Painter {
    fn drive_k(
        &mut self,
        device: &mut impl Device,
        mut replay: Option<&mut Replay>,
        blocking: bool,
    ) -> Result<Progress, String> {
        let trim = replay.is_none();
        let mut phase = 0;
        let mut progress = Progress::Pending;
        let mut result = Ok(());
        let mut frame = Frame {
            commands: vec![],
            bytes: vec![],
        };
        let mut id = None;
        loop {
            let action = gp_driver::gp_turn(
                phase,
                trim,
                blocking,
                result.is_err(),
                self.fatal,
                match progress {
                    Progress::Submitted => 0,
                    Progress::Pending => 1,
                    Progress::Complete => 2,
                },
            )
            .unwrap();
            match action {
                0 => {
                    result = self.poll(device);
                    phase = 1;
                }
                1 => {
                    let r = if let Some(job) = replay.as_deref_mut() {
                        self.encode_step(device.generation(), job, &mut frame)
                    } else {
                        self.encode_trim_step(&mut frame)
                    };
                    (progress, id) = r?;
                    result = Ok(());
                    phase = 2;
                }
                2 => {
                    device.submit(id.take().unwrap(), &frame);
                    phase = 3;
                }
                3 => {
                    std::thread::yield_now();
                    frame = Frame {
                        commands: vec![],
                        bytes: vec![],
                    };
                    phase = 0;
                }
                4 => return Ok(progress),
                5 => return Err(result.unwrap_err()),
                _ => unreachable!(),
            }
        }
    }
}
