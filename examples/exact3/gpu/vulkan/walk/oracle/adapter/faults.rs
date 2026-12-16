        let mut q = vec![through, 0];
        q.extend(self.faults.iter().map(|&(serial, _, _)| serial));
        assert_eq!(bridge::gv_queue_faults(&mut q).unwrap(), 0);
        for _ in 0..q[1] {
            let (_, id, body) = self.faults.pop_front().unwrap();
            self.reply(id, body);
        }
