//! @ref LLP 0050.001.008#review-of-the-linked-trial
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tagged {
    pub pc: u32,
    pub tag: u32,
}

const _: () = {
    assert!(size_of::<Tagged>() == 8 && align_of::<Tagged>() == 4);
    assert!(std::mem::offset_of!(Tagged, pc) == 0 && std::mem::offset_of!(Tagged, tag) == 4);
};

pub trait Place {
    fn pc(&mut self) -> &mut u32;
}

impl Place for u32 {
    fn pc(&mut self) -> &mut u32 {
        self
    }
}

impl Place for Tagged {
    fn pc(&mut self) -> &mut u32 {
        &mut self.pc
    }
}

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
