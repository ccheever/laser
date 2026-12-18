//! @ref LLP 0049.019.005#flags-and-stopping-rules — compare physical
//! effects with every enclosing invocation, including a shared last word.
use super::{Mode, Result};
const NZCV: u128 = 1 << 64;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Flags {
    Preserve,
    Clobber,
    Set,
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    inputs: u128,
    required: u128,
    edits: u128,
    outputs: u128,
    stores: u128,
    flags: Flags,
}
impl Frame {
    pub(super) fn new(flags: Flags) -> Self {
        Self {
            inputs: 0,
            required: 0,
            edits: 0,
            outputs: 0,
            stores: 0,
            flags,
        }
    }
    pub(super) fn bind(&mut self, slot: u128, mode: Mode, connected: bool) -> Result<()> {
        if ((mode != Mode::Read || connected) && self.inputs & slot != 0)
            || (self.edits | self.stores | self.required) & slot != 0
        {
            return Err("overlapping inline register".into());
        }
        if connected {
            if mode == Mode::Out {
                return Err("inline output cannot consume a result".into());
            }
            self.required |= slot;
        }
        self.inputs |= slot;
        match mode {
            Mode::Read => (),
            Mode::Edit => self.edits |= slot,
            Mode::Out => {
                self.edits |= slot;
                self.outputs |= slot;
            }
            Mode::Store => self.stores |= slot,
        }
        Ok(())
    }
}

pub struct Site<'a> {
    pub name: &'a str,
    pub connections: Vec<super::Connection<'a>>,
    pub call: usize,
    pub definition: usize,
    pub(super) first: bool,
    pub(super) last: bool,
    pub(super) frame: Frame,
}

impl Site<'_> {
    pub fn entering(&self) -> bool {
        self.first && self.frame.flags != Flags::Preserve
    }
    pub fn kills(&self, escape: bool) -> bool {
        (self.last || escape) && self.frame.flags == Flags::Clobber
    }
    pub fn exports(&self, escape: bool) -> bool {
        (self.last || escape) && self.frame.flags == Flags::Set
    }
    pub fn error(&self, why: &str) -> String {
        format!(
            "inline {} (call {}, definition {}): {why}",
            self.name, self.call, self.definition
        )
    }
}

#[derive(Default)]
pub struct Use {
    pub reads: u128,
    pub writes: u128,
    pub stores: u128,
}

// The public path supplies the typed scalar operands. Inspection supplies
// the effects of decoded words after control-flow analysis converges.
// In both, bit n means Xn/Wn, bit 32+n means Vn, and bit 64 means NZCV.
#[derive(Default)]
pub struct FrameCheck(Vec<(usize, Use)>);
impl FrameCheck {
    pub fn finish(&self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err("unterminated inline call".into())
        }
    }
    pub fn step(&mut self, sites: &[Site], escape: bool, now: Use) -> Result<()> {
        for site in sites.iter().rev().filter(|s| s.first) {
            self.0.push((site.call, Use::default()));
        }
        if self.0.len() != sites.len() {
            return Err("inconsistent inline depth".into());
        }
        for (site, (call, seen)) in sites.iter().rev().zip(&mut self.0) {
            if site.call != *call {
                return Err(site.error("unpaired inline call"));
            }
            let frame = site.frame;
            let flags = if frame.flags == Flags::Preserve {
                0
            } else {
                NZCV
            };
            // An output starts unavailable, even if its caller has live
            // data in the same register. Read-modify-write consumes it.
            if now.reads & frame.outputs & !seen.writes != 0 {
                return Err(site.error("read of inline output before definition"));
            }
            if now.reads & !(frame.inputs | flags) != 0 {
                return Err(site.error("undeclared register or flag read"));
            }
            if now.writes & !(frame.edits | flags) != 0 {
                return Err(site.error("undeclared register or flag write"));
            }
            if now.stores & !frame.stores != 0 {
                return Err(site.error("undeclared store base"));
            }
            seen.reads |= now.reads & !seen.writes;
            seen.writes |= now.writes;
            seen.stores |= now.stores;
            // @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
            // Every path within a helper is a prefix. Check a taken
            // edge without popping the frames used on fallthrough.
            if escape {
                if frame.outputs & !seen.writes != 0 {
                    return Err(site.error("undefined output on inline exit"));
                }
                if frame.required & !seen.reads != 0 {
                    return Err(site.error("inline exit before reading connected input"));
                }
            }
        }
        for site in sites.iter().filter(|s| s.last) {
            let Some((call, seen)) = self.0.pop() else {
                return Err(site.error("missing inline entry"));
            };
            if call != site.call {
                return Err(site.error("unpaired inline exit"));
            }
            let f = site.frame;
            if f.required & !seen.reads != 0 {
                return Err(site.error("inline result requires an incoming read before any write"));
            }
            if seen.writes & !NZCV != f.edits
                || seen.stores != f.stores
                || (seen.writes & NZCV != 0) != (f.flags != Flags::Preserve)
            {
                return Err(site.error("unused edit, store or flag declaration"));
            }
        }
        Ok(())
    }
}
