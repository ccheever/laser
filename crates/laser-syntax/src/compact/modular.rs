//! @ref LLP 0049.014.000#revision — one description of Advanced SIMD
//! integer ADD/SUB. Each consumer further restricts the register bank
//! and available operations according to its own calling convention.
#[derive(Clone, Copy, Debug)]
pub struct ModularLanes {
    dst: usize,
    left: usize,
    right: usize,
    bits: u32,
    full: bool,
    subtract: bool,
}

impl ModularLanes {
    pub fn parse(op: &str, d: &str, a: &str, b: &str) -> Result<Self, String> {
        let bad = || format!("invalid modular vector operands for {op} {d}, {a}, {b}");
        let subtract = match op {
            "add" => false,
            "sub" => true,
            _ => return Err(bad()),
        };
        let (_, shape) = d.split_once('.').ok_or_else(bad)?;
        let (bits, full) = match shape {
            "8b" => (8, false),
            "16b" => (8, true),
            "4h" => (16, false),
            "8h" => (16, true),
            "2s" => (32, false),
            "4s" => (32, true),
            "2d" => (64, true),
            _ => return Err(bad()),
        };
        let reg = |s: &str| {
            let (id, suffix) = s.strip_prefix('v')?.split_once('.')?;
            let r = id.parse::<usize>().ok()?;
            (suffix == shape && r < 32 && id == r.to_string()).then_some(r)
        };
        Ok(Self {
            dst: reg(d).ok_or_else(bad)?,
            left: reg(a).ok_or_else(bad)?,
            right: reg(b).ok_or_else(bad)?,
            bits,
            full,
            subtract,
        })
    }

    /// Both inputs are read before writing the entire destination.
    pub fn registers(self) -> (usize, [usize; 2]) {
        (self.dst, [self.left, self.right])
    }

    pub(super) fn remap(self, bank: &[usize; 32]) -> Self {
        Self {
            dst: bank[self.dst],
            left: bank[self.left],
            right: bank[self.right],
            ..self
        }
    }

    pub fn full(self) -> bool {
        self.full
    }
    pub fn bits(self) -> u32 {
        self.bits
    }
    pub fn subtract(self) -> bool {
        self.subtract
    }

    pub fn word(self) -> u32 {
        0x0e208400
            | (self.full as u32) << 30
            | (self.subtract as u32) << 29
            | (self.bits.trailing_zeros() - 3) << 22
            | (self.right as u32) << 16
            | (self.left as u32) << 5
            | self.dst as u32
    }

    pub fn text(self) -> String {
        let op = if self.subtract { "sub" } else { "add" };
        let letter = match self.bits {
            8 => 'b',
            16 => 'h',
            32 => 's',
            64 => 'd',
            _ => unreachable!(),
        };
        let n = if self.full { 128 } else { 64 } / self.bits;
        let v = |r| format!("v{r}.{n}{letter}");
        format!("{op} {}, {}, {}", v(self.dst), v(self.left), v(self.right))
    }

    pub fn eval(self, left: u128, right: u128) -> u128 {
        let mask = (1u128 << self.bits) - 1;
        let mut result = 0;
        let width = if self.full { 128 } else { 64 };
        for shift in (0..width).step_by(self.bits as usize) {
            let a = left >> shift;
            let b = right >> shift;
            let out = if self.subtract {
                a.wrapping_sub(b)
            } else {
                a.wrapping_add(b)
            };
            result |= (out & mask) << shift;
        }
        result
    }
}
