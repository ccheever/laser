            let mut counts=[self.calls.ticket_visits.get() as u64,self.calls.settled.get() as u64];
            let overflow=ce_bindings::ce_data_call_visits(&mut counts,self.calls.keep_finished.get(),usize::BITS==64).unwrap();
            // Trigger the host's actual overflow policy only at the two
            // overflow points identified by K. Preserve the first store
            // if only the second increment panics.
            if overflow&1!=0 {let _=core::hint::black_box(usize::MAX)+1;}
            self.calls.ticket_visits.set(counts[0] as usize);
            if overflow&2!=0 {let _=core::hint::black_box(usize::MAX)+1;}
            self.calls.settled.set(counts[1] as usize);
