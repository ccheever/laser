        // Loan bounded prefixes even when the host queue exceeds a u32 slice.
        let mut q = [0; 258];
        loop {
            let count = self.faults.len().min(q.len() - 2);
            q[0] = through;
            for (word, &(serial, _, _)) in q[2..].iter_mut().zip(&self.faults) {
                *word = serial;
            }
            assert_eq!(bridge::gv_queue_faults(&mut q[..count + 2]).unwrap(), 0);
            let published = usize::try_from(q[1]).unwrap();
            assert!(published <= count);
            for _ in 0..published {
                let (_, id, body) = self.faults.pop_front().unwrap();
                self.reply(id, body);
            }
            if published < count || self.faults.is_empty() {
                break;
            }
        }
