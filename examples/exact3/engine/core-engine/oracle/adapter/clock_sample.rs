    fn state_sample(&mut self, purpose: u32, stamped: bool, order: u32) -> Option<f64> {
        let epoch = self.view.scene.session();
        let floor = self.session.as_ref().map_or(0., Session::now);
        let reader = &mut self.timing.arm.request;
        match ce_bindings::ce_reader_begin(
            reader, epoch, self.timing.clock.is_some() as u32, purpose, stamped, order, floor,
        ).unwrap() {
            0 => None,
            3 => {
                let request = reader.pending;
                assert_eq!(request.handle, 1);
                let sample = self.timing.clock.as_mut().unwrap()();
                let answer = ce_bindings::CeCompletion {
                    serial: request.serial, epoch: request.epoch, handle: request.handle,
                    status: 0, count: 1, bytes: sample.to_bits(), payload: 0,
                };
                assert_eq!(ce_bindings::ce_reader_complete(reader, &answer).unwrap(), 0);
                Some(f64::from_bits(reader.reading))
            }
            _ => panic!("invalid clock request"),
        }
    }
