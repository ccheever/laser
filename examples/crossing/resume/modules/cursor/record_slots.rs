//! @ref LLP 0050.001.008#review-of-the-linked-trial
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tagged {
    pub pc: u32,
    pub tag: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Triple {
    pub pc: u32,
    pub tag: u32,
    pub origin: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Middle {
    pub tag: u32,
    pub pc: u32,
    pub origin: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Last {
    pub tag: u32,
    pub origin: u32,
    pub pc: u32,
}

// Assertions generated from the inspected placement, shared by the
// host and the separately compiled Rust implementation.
include!("layouts.rs");

pub trait Place {
    fn pc(&mut self) -> &mut u32;
}

impl Place for u32 {
    fn pc(&mut self) -> &mut u32 {
        self
    }
}

macro_rules! column {
    ($row:ty) => {
        impl Place for $row {
            fn pc(&mut self) -> &mut u32 {
                &mut self.pc
            }
        }
    };
}
column!(Tagged);
column!(Triple);
column!(Middle);
column!(Last);

// Native signature, specialized table, direct record edits and no forced ABI.
#[inline(always)]
pub fn scan<T: Place>(code: &[u8], rows: &mut [T], widths: &[u8]) -> u64 {
    let mut pc = 0;
    for row in rows {
        let Some(&byte) = code.get(pc) else { break };
        let size = widths[byte as usize] as usize;
        if size == 0 || size > code.len() - pc {
            break;
        }
        *row.pc() = pc as u32;
        pc += size;
        if pc == code.len() {
            return (pc - size) as u64;
        }
    }
    1 << 32
}

// The native Rust alternative can also retire two records per loop.
// Keep the slice operations safe and the table visible to LLVM.
#[inline(always)]
pub fn twice<T: Place>(code: &[u8], rows: &mut [T], widths: &[u8]) -> u64 {
    let limit = rows.len().min(code.len());
    let mut next = rows[..limit].iter_mut();
    let mut pc = 0;
    loop {
        for _ in 0..2 {
            let (Some(row), Some(&op)) = (next.next(), code.get(pc)) else {
                return 1 << 32;
            };
            let size = widths[op as usize] as usize;
            if size == 0 || size > code.len() - pc {
                return 1 << 32;
            }
            *row.pc() = pc as u32;
            pc += size;
            if pc == code.len() {
                return (pc - size) as u64;
            }
        }
    }
}
