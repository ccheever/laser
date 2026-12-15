struct TextCopy {
    value: String,
    histogram: Option<Histogram>,
    state: [u32; 6],
}

struct Histogram {
    pending: Vec<u32>,
    lengths: Vec<(usize, usize)>,
}

impl TextCopy {
    fn new(len: usize, grid: bool) -> Result<Self, CoreFault> {
        if len > u32::MAX as usize || (grid && len == u32::MAX as usize) {
            return Err(CoreFault::IntegerOverflow);
        }
        let mut value = String::new();
        value.try_reserve_exact(len)?;
        let histogram = if grid {
            let size = u32::try_from(len).map_err(|_| CoreFault::IntegerOverflow)?;
            let words = cl_abi::cl_hist_words(size).unwrap() as usize;
            let mut pending = Vec::new();
            pending.try_reserve_exact(words)?;
            pending.resize(words, 0);
            Some(Histogram {
                pending,
                lengths: Vec::new(),
            })
        } else {
            None
        };
        Ok(Self {
            value,
            histogram,
            state: [0; 6],
        })
    }

    fn advance(&mut self, value: &str) -> Result<bool, CoreFault> {
        let mut part = [0; 4096];
        let grid = self.histogram.is_some();
        let hist = self
            .histogram
            .as_mut()
            .map_or(&mut [][..], |h| h.pending.as_mut_slice());
        let status = cl_abi::cl_copy_edit(value.as_bytes(), grid, &mut self.state, hist, &mut part)
            .map_err(|_| CoreFault::IntegerOverflow)?;
        if status >= 2 {
            return Err(CoreFault::IntegerOverflow);
        }
        let n = self.state[0] as usize - self.value.len();
        self.value
            .push_str(core::str::from_utf8(&part[..n]).unwrap());
        if let Some(h) = self.histogram.as_mut() {
            let begin = h.lengths.len();
            let end = self.state[5] as usize;
            if begin != end {
                if begin == 0 {
                    h.lengths.try_reserve_exact(self.state[4] as usize)?;
                }
                h.lengths.extend(
                    h.pending[2 * begin..2 * end]
                        .chunks_exact(2)
                        .map(|e| (e[0] as usize, e[1] as usize)),
                );
            }
        }
        Ok(status == 1)
    }

    fn finish(self) -> DriverText {
        let lengths = self.histogram.map_or_else(Default::default, |h| h.lengths);
        DriverText(Some(Rc::new(TextData {
            value: self.value,
            lengths: lengths.into_boxed_slice(),
            collapsed: self.state[2] as usize,
        })))
    }
}
