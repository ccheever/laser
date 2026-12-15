    // Each field has two typed Rust storage slots. K chooses which
    // slot is live during the callback and again after its return.
    #[inline(never)]
    pub(super) fn discarding<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        fn select<A>(live: &mut A, other: &mut A, from: u32, to: u32) {
            if from != to { std::mem::swap(live, other); }
        }
        let mut parked = Default::default();
        let saved = [1, 1, 1, 1, 1, 1, 1, 1, 1, self.opt_seq];
        let mut child = [0; 10];
        assert!(syntax_ffi::cs_p_side_frame(&saved, &[], &mut child).unwrap());
        macro_rules! apply_frame {
            ($from:ident, $to:ident) => {{
                let (names, ranges, free, retired, edits, options, methods, recovered, hidden) = &mut parked;
                select(&mut self.names, names, $from[0], $to[0]);
                select(&mut self.expression_ranges, ranges, $from[1], $to[1]);
                select(&mut self.free, free, $from[2], $to[2]);
                select(&mut self.retired, retired, $from[3], $to[3]);
                select(&mut self.edits, edits, $from[4], $to[4]);
                select(&mut self.canonical_option_edits, options, $from[5], $to[5]);
                select(&mut self.methods, methods, $from[6], $to[6]);
                select(&mut self.recovered, recovered, $from[7], $to[7]);
                select(&mut self.hidden, hidden, $from[8], $to[8]);
                self.opt_seq = $to[9];
            }};
        }
        apply_frame!(saved, child);
        let result = f(self);
        child[9] = self.opt_seq;
        let mut restored = [0; 10];
        assert!(syntax_ffi::cs_p_side_frame(&child, &saved, &mut restored).unwrap());
        apply_frame!(child, restored);
        result
    }
