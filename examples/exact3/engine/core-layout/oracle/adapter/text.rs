struct TextCopy {
    value: String,
    histogram: Option<Histogram>,
    state: [u64; 6],
}

enum PendingLines {
    Single(Vec<u32>),
    Windows { keys: Vec<u64>, totals: Vec<u64> },
}
struct Histogram {
    pending: PendingLines,
    lengths: Vec<(usize, usize)>,
}

fn loan<T: Default + Clone>(n: usize) -> Result<Vec<T>, CoreFault> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)?;
    v.resize(n, T::default());
    Ok(v)
}
impl TextCopy {
    fn new(len: usize, grid: bool) -> Result<Self, CoreFault> {
        let mut value = String::new();
        value.try_reserve_exact(len)?;
        let histogram = if grid {
            let pending = if len <= BYTES_PER_EDIT {
                let words = cl_abi::cl_hist_words(len as u32).unwrap() as usize;
                PendingLines::Single(loan(words)?)
            } else {
                let slots = cl_abi::cl_window_slots(len as u64).unwrap() as usize;
                PendingLines::Windows {
                    keys: loan(slots)?,
                    totals: loan(slots)?,
                }
            };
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
        let mut part = [0; BYTES_PER_EDIT];
        let grid = self.histogram.is_some();
        let pending = self.histogram.as_mut().map(|h| &mut h.pending);
        let status = if value.len() <= BYTES_PER_EDIT {
            let hist = match pending {
                Some(PendingLines::Single(v)) => v.as_mut_slice(),
                None => &mut [],
                _ => unreachable!(),
            };
            let mut state = self.state.map(|v| v as u32);
            let status = cl_abi::cl_copy_edit(value.as_bytes(), grid, &mut state, hist, &mut part);
            self.state = state.map(u64::from);
            status
        } else {
            let (keys, totals) = match pending {
                Some(PendingLines::Windows { keys, totals }) => {
                    (keys.as_mut_slice(), totals.as_mut_slice())
                }
                None => (&mut [][..], &mut [][..]),
                _ => unreachable!(),
            };
            let tail = &value.as_bytes()[self.value.len()..];
            cl_abi::cl_copy_window(
                &tail[..tail.len().min(BYTES_PER_EDIT + 1)],
                value.len() as u64,
                grid,
                &mut self.state,
                keys,
                totals,
                &mut part,
            )
        }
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
                for i in begin..end {
                    let row = match &h.pending {
                        PendingLines::Single(v) => (v[2 * i] as usize, v[2 * i + 1] as usize),
                        PendingLines::Windows { keys, totals } => {
                            (keys[i] as usize, totals[i] as usize)
                        }
                    };
                    h.lengths.push(row);
                }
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
