// K requests the next byte position and publishes complete records. Only
// the final Rust return value outlives a loan. Dropping a future discards
// its private result and the four by-value K records together.
pub(crate) struct Scan<'a> {
    job: engine_k::TeTextWindow,
    grapheme: engine_k::TeGraphemeState,
    state: engine_k::TeBreakState,
    work: engine_k::TeWork,
    input: &'a [u8],
}

impl<'a> Scan<'a> {
    pub(crate) fn begin(
        text: &'a str,
        mode: u32,
        seed: &[u32],
        scheduled: bool,
        steps: u8,
    ) -> Self {
        Self {
            job: engine_k::te_window_open(text.len() as u64, mode).unwrap(),
            grapheme: engine_k::te_grapheme_new().unwrap(),
            state: match seed {
                [] => engine_k::te_break_new().unwrap(),
                &[a, b, c] => engine_k::te_lb_restore(a, b, c).unwrap(),
                _ => unreachable!(),
            },
            work: engine_k::TeWork {
                steps,
                scheduled: scheduled as u8,
                releases: u32::MAX,
            },
            input: text.as_bytes(),
        }
    }

    pub(crate) fn poll<T>(
        &mut self,
        reply: bool,
        out: &mut Vec<T>,
        convert: impl Fn(&[u64]) -> T,
    ) -> i32 {
        let mut page = [0u64; 264];
        loop {
            let bytes = &self.input[self.job.at as usize..];
            let code = engine_k::te_window_step(
                &mut self.job,
                &mut self.grapheme,
                &mut self.state,
                &mut self.work,
                &bytes[..bytes.len().min(4096)],
                reply,
                &mut page,
            )
            .unwrap();
            if code < 0 {
                return code;
            }
            if self.job.room as usize > out.capacity() {
                out.reserve_exact(self.job.room as usize - out.len());
            }
            out.extend(
                page[..self.job.written as usize]
                    .chunks_exact(self.job.stride as usize)
                    .map(&convert),
            );
            if code != 3 {
                return code;
            }
        }
    }

    pub(crate) fn steps(&self) -> u8 {
        self.work.steps
    }
    pub(crate) fn request(&self) -> usize {
        self.job.at as usize
    }

    pub(crate) fn synchronous<T>(
        text: &'a str,
        mode: u32,
        seed: &[u32],
        convert: impl Fn(&[u64]) -> T,
    ) -> Vec<T> {
        let mut scan = Self::begin(text, mode, seed, false, 0);
        let mut result = Vec::new();
        assert_eq!(scan.poll(false, &mut result, convert), 0);
        result
    }
}
