    #[cfg(exact_canvas_measure)]
    fn charge(&mut self, index: u32, n: usize) {
        let state = self.state.get_mut();
        if !state.charge(0,index,n as u64,false).unwrap() {
            // K left the counter untouched. Let rustc's actual overflow
            // setting decide if this call can resume with wrapping enabled.
            let _ = std::hint::black_box(usize::MAX) + 1;
            assert!(state.charge(0,index,n as u64,true).unwrap());
        }
    }
