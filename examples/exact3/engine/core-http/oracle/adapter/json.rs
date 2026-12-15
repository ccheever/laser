use super::{k, CoreFault, Scalar, WireKind};
use alloc::{string::String, vec::Vec};
use core::iter::Peekable;
use CoreFault::{BudgetExceeded, DepthBudgetExceeded, MalformedRecord as Bad};

pub struct Tokens<I: Iterator<Item = u8>> {
    input: Peekable<I>,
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
pub fn names_blob(names: &[&str]) -> (Vec<u8>, Vec<u32>) {
    let mut blob = Vec::new();
    let ends = names
        .iter()
        .map(|n| {
            blob.extend(n.as_bytes());
            u32::try_from(blob.len()).unwrap()
        })
        .collect();
    (blob, ends)
}
impl<I: Iterator<Item = u8>> Tokens<I> {
    pub fn new(input: I, limit: usize) -> Self {
        Self {
            input: input.peekable(),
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
        self.input.peek().copied()
    }
    fn look(&mut self) -> u32 {
        self.peek().map_or(256, u32::from)
    }
    fn consume(&mut self) {
        self.input.next();
        #[cfg(debug_assertions)]
        {
            self.bytes += 1;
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
        for &b in tail {
            self.simple(5, b)?;
        }
        Ok(())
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
                self.consume()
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
    fn bounded(&mut self, max: usize, name: bool) -> Result<Option<String>, CoreFault> {
        let mut out = Some(String::new());
        let result = self.string(|s| {
            if let Some(v) = &mut out {
                match k::http_bound(v.len() as u64, s.len() as u64, max as u64, name).unwrap() {
                    0 => out = None,
                    1 => {
                        v.try_reserve(s.len())?;
                        v.push_str(s)
                    }
                    code => return Err(fault(code)),
                }
            }
            Ok(())
        });
        #[cfg(test)]
        {
            self.peak_token_capacity = self
                .peak_token_capacity
                .max(out.as_ref().map_or(0, String::capacity));
        }
        result?;
        Ok(out)
    }
    pub fn name(&mut self, names: &[&str], max: usize) -> Result<Option<usize>, CoreFault> {
        let Some(s) = self.bounded(max, true)? else {
            return Ok(None);
        };
        let (b, e) = names_blob(names);
        Ok((k::http_name(&b, &e, s.as_bytes()).unwrap() as usize).checked_sub(1))
    }
    pub fn string_bounded(&mut self, max: usize) -> Result<String, CoreFault> {
        self.bounded(max, false)?.ok_or(Bad)
    }
    fn number(&mut self, kind: u32) -> Result<u64, CoreFault> {
        #[cfg(test)]
        let mut seed = Vec::<u8>::new();
        #[cfg(test)]
        if self.seed_input_sized_token {
            seed.try_reserve_exact(self.input.size_hint().1.unwrap())?;
            self.peak_token_capacity = self.peak_token_capacity.max(seed.capacity());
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
        let mut phase = 0;
        let mut bytes = Vec::new();
        loop {
            self.space();
            let code =
                k::http_value(kind as u32, self.look(), phase, bytes.len() as u32, max).unwrap();
            match code {
                10 => return self.string_bounded(max as usize).map(Scalar::Utf8),
                11 => {
                    let x = self.number(kind as u32)?;
                    return Ok(if kind == WireKind::I64 {
                        Scalar::I64(x as i64)
                    } else {
                        Scalar::U32(x as u32)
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
                    bytes.try_reserve(1)?;
                    bytes.push(n as u8);
                    phase = 2
                }
                16 | 18 => {
                    self.consume();
                    phase = if code == 16 { 1 } else { 3 }
                }
                17 => {
                    self.consume();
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
