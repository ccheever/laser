use super::{k, CoreFault, Scalar, WireKind};
use alloc::{string::String, vec::Vec};
use CoreFault::{BudgetExceeded, DepthBudgetExceeded, MalformedRecord as Bad};

pub struct Tokens<I: Iterator<Item = u8>> {
    input: I,
    cursor: [u64; 2],
    limit: u64,
    #[cfg(debug_assertions)]
    pub bytes: u64,
    #[cfg(test)]
    pub peak_token_capacity: usize,
    #[cfg(test)]
    pub seed_input_sized_token: bool,
}
fn fault(code: u32) -> CoreFault {
    match code {
        3 => BudgetExceeded,
        4 => DepthBudgetExceeded,
        _ => Bad,
    }
}
#[path = "width.rs"]
mod size;
pub use size::width;
pub fn names_blob(names: &[&str]) -> Result<(Vec<u8>, Vec<u32>), CoreFault> {
    width(names.len())?;
    let mut blob = Vec::new();
    let mut ends = Vec::new();
    ends.try_reserve_exact(names.len())?;
    for name in names {
        let end = width(blob.len() + name.len())?;
        blob.try_reserve(name.len())?;
        blob.extend_from_slice(name.as_bytes());
        ends.push(end);
    }
    Ok((blob, ends))
}
impl<I: Iterator<Item = u8>> Tokens<I> {
    pub fn new(input: I, limit: usize) -> Self {
        Self {
            input,
            cursor: [0; 2],
            limit: limit as u64,
            #[cfg(debug_assertions)]
            bytes: 0,
            #[cfg(test)]
            peak_token_capacity: 0,
            #[cfg(test)]
            seed_input_sized_token: false,
        }
    }
    pub fn peek(&mut self) -> Option<u8> {
        u8::try_from(self.look()).ok()
    }
    fn look(&mut self) -> u32 {
        match k::http_cursor(0, 0, &mut self.cursor).unwrap() {
            257 => k::http_cursor(
                1,
                self.input.next().map_or(256, u32::from),
                &mut self.cursor,
            )
            .unwrap(),
            c => c,
        }
    }
    fn consume(&mut self) {
        k::http_cursor(2, 0, &mut self.cursor).unwrap();
        #[cfg(debug_assertions)]
        {
            self.bytes = self.cursor[1];
        }
    }
    fn simple(&mut self, op: u32, wanted: u8) -> Result<bool, CoreFault> {
        loop {
            let step = k::http_token(op, self.look(), wanted.into()).unwrap();
            if step & 8 != 0 {
                self.consume()
            }
            match step & 7 {
                0 => (),
                1 => return Ok(true),
                5 => return Ok(false),
                _ => return Err(Bad),
            }
        }
    }
    pub fn next(&mut self) -> Result<u8, CoreFault> {
        let v = self.peek();
        self.simple(1, 0)?;
        v.ok_or(Bad)
    }
    pub fn space(&mut self) {
        self.simple(2, 0).unwrap();
    }
    pub fn take(&mut self, b: u8) -> bool {
        self.simple(3, b).unwrap()
    }
    pub fn expect(&mut self, b: u8) -> Result<(), CoreFault> {
        self.simple(4, b).map(drop)
    }
    pub fn literal(&mut self, tail: &[u8]) -> Result<(), CoreFault> {
        width(tail.len())?;
        let mut at = [0];
        let mut c = 257;
        loop {
            let step = k::http_word(tail, c, &mut at).unwrap();
            if step & 8 != 0 {
                self.consume();
            }
            match step & 7 {
                0 => c = self.look(),
                1 => return Ok(()),
                _ => return Err(Bad),
            }
        }
    }
    fn word(&mut self, code: u32) -> Result<(), CoreFault> {
        let mut buf = [0; 5];
        let n = k::http_literal(code, &mut buf).unwrap();
        self.literal(&buf[..n as usize])
    }
    pub fn string(
        &mut self,
        mut emit: impl FnMut(&str) -> Result<(), CoreFault>,
    ) -> Result<(), CoreFault> {
        let (mut state, mut raw, mut chunk) = ([0; 5], [0; 12], [0; 64]);
        loop {
            let c = if !k::http_string_poll(state[0], self.limit).unwrap() {
                256
            } else {
                self.look()
            };
            let code = k::http_string(c, self.limit, &mut state, &mut raw, &mut chunk).unwrap();
            if state[3] != 0 {
                self.consume();
                debug_assert!(state[3] != 2, "attempt to subtract with overflow");
            }
            if state[4] != 0 {
                emit(core::str::from_utf8(&chunk[..state[4] as usize]).map_err(|_| Bad)?)?;
            }
            match code {
                0 => (),
                1 => return Ok(()),
                _ => return Err(fault(code)),
            }
        }
    }
    fn bounded(
        &mut self,
        max: usize,
        name: bool,
        short: &mut [u8; 32],
        heap: &mut Vec<u8>,
    ) -> Result<Option<usize>, CoreFault> {
        let inline = k::http_inline(name, max as u64).unwrap();
        let mut state = [0; 2];
        let result = self.string(|s| loop {
            let buf = if inline {
                &mut short[..]
            } else {
                &mut heap[..]
            };
            match k::http_append(s.as_bytes(), max as u64, name, buf, &mut state).unwrap() {
                6 => {
                    heap.try_reserve(s.len())?;
                    width(heap.capacity())?;
                    heap.resize(heap.capacity(), 0);
                }
                0 | 1 => return Ok(()),
                code => return Err(fault(code)),
            }
        });
        #[cfg(test)]
        {
            self.peak_token_capacity =
                k::http_peak(self.peak_token_capacity as u64, heap.capacity() as u64).unwrap()
                    as usize;
        }
        result?;
        if state[1] != 0 {
            return Ok(None);
        }
        Ok(Some(state[0] as usize))
    }
    pub fn name(&mut self, names: &[&str], max: usize) -> Result<Option<usize>, CoreFault> {
        let mut short = [0; 32];
        let mut heap = Vec::new();
        let Some(n) = self.bounded(max, true, &mut short, &mut heap)? else {
            return Ok(None);
        };
        let s = if k::http_inline(true, max as u64).unwrap() {
            &short[..n]
        } else {
            &heap[..n]
        };
        let (b, e) = names_blob(names)?;
        Ok((k::http_name(&b, &e, s).unwrap() as usize).checked_sub(1))
    }
    pub fn string_bounded(&mut self, max: usize) -> Result<String, CoreFault> {
        let mut heap = Vec::new();
        let n = self
            .bounded(max, false, &mut [0; 32], &mut heap)?
            .ok_or(Bad)?;
        heap.truncate(n);
        String::from_utf8(heap).map_err(|_| Bad)
    }
    fn number(&mut self, kind: u32) -> Result<u64, CoreFault> {
        #[cfg(test)]
        let mut seed = Vec::<u8>::new();
        #[cfg(test)]
        {
            let size = k::http_seed(
                self.seed_input_sized_token,
                self.input.size_hint().1.unwrap_or_default() as u64,
                &self.cursor,
            )
            .unwrap();
            seed.try_reserve_exact(size as usize)?;
            self.peak_token_capacity =
                k::http_peak(self.peak_token_capacity as u64, seed.capacity() as u64).unwrap()
                    as usize;
        }
        let mut st = [0; 10];
        loop {
            let code = k::http_number(self.look(), kind, self.limit, &mut st).unwrap();
            if st[8] != 0 {
                self.consume()
            }
            match code {
                0 => (),
                1 => return Ok(st[9]),
                _ => return Err(fault(code)),
            }
        }
    }
    pub fn value(&mut self, kind: WireKind, max: u32) -> Result<Scalar, CoreFault> {
        let mut array = [0; 2];
        let mut bytes = Vec::new();
        loop {
            self.space();
            let code = k::http_value(kind as u32, self.look(), max, &mut array).unwrap();
            match code {
                10 => return self.string_bounded(max as usize).map(Scalar::Utf8),
                11 => {
                    let x = self.number(kind as u32)?;
                    return Ok(if kind == WireKind::I64 {
                        Scalar::I64(x as i64)
                    } else {
                        Scalar::U32(u32::try_from(x).map_err(|_| Bad)?)
                    });
                }
                12..=14 => {
                    self.word(code)?;
                    return Ok(if code == 14 {
                        Scalar::Null
                    } else {
                        Scalar::Bool(code == 12)
                    });
                }
                15 => {
                    let n = self.number(4)?;
                    loop {
                        match k::http_byte(n, &mut array, &mut bytes).unwrap() {
                            6 => {
                                bytes.try_reserve(1)?;
                                width(bytes.capacity())?;
                                bytes.resize(bytes.capacity(), 0);
                            }
                            1 => break,
                            code => return Err(fault(code)),
                        }
                    }
                }
                16 | 18 => self.consume(),
                17 => {
                    self.consume();
                    bytes.truncate(array[1] as usize);
                    return Ok(Scalar::Bytes(bytes));
                }
                _ => return Err(fault(code)),
            }
        }
    }
    pub fn skip(&mut self, depth: u8) -> Result<(), CoreFault> {
        let mut stack = [0; 66];
        loop {
            match k::http_skip_gate(depth.into(), &stack).unwrap() {
                0 => self.space(),
                1 => return Ok(()),
                code => return Err(fault(code)),
            }
            let code = k::http_skip(self.look(), depth.into(), &mut stack).unwrap();
            match code {
                0 => (),
                1 => return Ok(()),
                10 => self.string(|_| Ok(()))?,
                11 => {
                    self.number(0)?;
                }
                12..=14 => self.word(code)?,
                16 => self.consume(),
                _ => return Err(fault(code)),
            }
        }
    }
}
