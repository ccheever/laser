use super::k::*;
pub const WORK_OF: [u128; 2] = [85, 100];
pub const BLOCKS: usize = 24;
pub const FRAMES: u32 = 100;
pub const EXECUTORS: [&str; 2] = ["vulkan", "wgpu"];
#[derive(Clone, Debug, PartialEq)]
pub enum Work {
    Counted { cycles: [u128; 2], core: usize },
    Unread(String),
}
pub(super) fn text(f: impl Fn(&mut [u8]) -> Result<u32, LaserError>) -> String {
    let mut v = vec![0; 256];
    loop {
        let n = f(&mut v).unwrap();
        if n == u32::MAX - 1 {
            panic!("attempt to multiply with overflow")
        }
        if n != u32::MAX {
            v.truncate(n as usize);
            return String::from_utf8(v).unwrap();
        }
        grow(&mut v);
    }
}
pub(super) fn grow(bytes: &mut Vec<u8>) {
    let next = bytes.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(next > bytes.len(), "full ABI loan");
    bytes.resize(next, 0)
}
impl Work {
    fn args(&self) -> Option<[u64; 5]> {
        match self {
            Self::Unread(_) => None,
            Self::Counted {
                cycles: [a, b],
                core,
            } => Some([
                *a as u64,
                (a >> 64) as u64,
                *b as u64,
                (b >> 64) as u64,
                *core as u64,
            ]),
        }
    }
    pub fn met(&self) -> Option<bool> {
        self.args().map(|[a, b, c, e, _]| {
            match gm_wide_met(a, b, c, e, cfg!(gm_checked)).unwrap() {
                0 => false,
                1 => true,
                _ => panic!("attempt to multiply with overflow"),
            }
        })
    }
    pub fn ratio(&self) -> Option<f64> {
        self.args()
            .map(|[a, b, c, e, _]| gm_wide_ratio(a, b, c, e).unwrap())
    }
    pub fn medians(&self) -> Option<[String; 2]> {
        self.args().map(|[a, b, c, e, _]| {
            [(a, b), (c, e)].map(|(lo, hi)| text(|d| gm_wide_half(lo, hi, d)))
        })
    }
    pub fn said(&self, of: &str, frame: &str) -> String {
        let reason = match self {
            Self::Unread(x) => x.as_bytes(),
            _ => &[],
        };
        let [a, b, c, e, core] = self.args().unwrap_or_default();
        let mut plan = [0; 5];
        let n = gm_said_plan(self.args().is_some(), &mut plan).unwrap() as usize;
        let skeleton = text(|d| {
            gm_wide_said(
                a,
                b,
                c,
                e,
                core,
                self.args().is_some(),
                cfg!(gm_checked),
                &[],
                &[],
                &[],
                d,
            )
        });
        let fields = [
            of.as_bytes(),
            &skeleton.as_bytes()[..2],
            frame.as_bytes(),
            &skeleton.as_bytes()[2..],
            reason,
        ];
        let mut bytes = Vec::new();
        for &field in &plan[..n] {
            bytes.extend_from_slice(fields[field as usize]);
        }
        String::from_utf8(bytes).unwrap()
    }
}
pub fn verdict(of: [Option<bool>; 3]) -> String {
    let s = of.map(|v| match v {
        Some(true) => 0,
        Some(false) => 1,
        None => 2,
    });
    text(|d| gm_verdict(&s, d))
}
// The binding only lends storage. K updates the typed rows and decides
// which strings must survive the call. No input log is concatenated.
pub struct Evidence {
    processes: [GmProcess; 3],
    sets: [GmSet; 6],
    bank: Vec<u64>,
    stray: [GmIssue; 1],
    loans: [Vec<u8>; 30],
}
impl Default for Evidence {
    fn default() -> Self {
        Self {
            processes: Default::default(),
            sets: Default::default(),
            bank: vec![0; 1740],
            stray: Default::default(),
            loans: Default::default(),
        }
    }
}
impl Evidence {
    pub fn row(&mut self, line: &str) -> bool {
        let bytes = super::line_bytes(line);
        self.ingest(&bytes)
    }
    pub(super) fn ingest(&mut self, bytes: &[u8]) -> bool {
        let keep = gm_ingest(
            bytes,
            &mut self.processes,
            &mut self.sets,
            &mut self.bank,
            &mut self.stray,
        )
        .unwrap();
        if keep >= 2 {
            self.loans[keep as usize] = bytes.to_vec()
        }
        keep != 0
    }
    pub(super) fn result(&self, slot: usize, words: &mut [u64]) -> String {
        let mut why = [GmIssue::default()];
        let keep = gm_decide(
            &self.loans[6 + slot / 2],
            &self.processes,
            &self.sets,
            &self.bank,
            &self.stray[0],
            u32::try_from(slot).unwrap(),
            words,
            &mut why,
        )
        .unwrap();
        let message = text(|d| gm_message(&self.loans[keep as usize], &why[0], d));
        words[0] = message.len() as u64;
        message
    }
    pub fn work(&self, p: usize, w: usize) -> Work {
        let mut words = [0; 36];
        let entry = &mut words.as_chunks_mut::<12>().0[p].as_chunks_mut::<6>().0[w];
        let message = self.result(p * 2 + w, entry);
        unpack(&words, message.as_bytes(), p, w)
    }
}
pub(super) fn unpack(words: &[u64], bytes: &[u8], p: usize, w: usize) -> Work {
    // Keep the two Rust array bounds separate when projecting the ABI.
    let [n, a, h, b, j, core] = words.as_chunks::<12>().0[p].as_chunks::<6>().0[w];
    let index = 6 * (p * 2 + w);
    let offset = words[..index].iter().step_by(6).sum::<u64>() as usize;
    if n != 0 {
        return Work::Unread(
            String::from_utf8(bytes[offset..offset + n as usize].to_vec()).unwrap(),
        );
    }
    Work::Counted {
        cycles: [(a as u128) * 2 + h as u128, (b as u128) * 2 + j as u128],
        core: core as usize,
    }
}
struct Cores(String);
fn cores(c: &[&str]) -> Result<Cores, String> {
    Ok(Cores(c.join("\t")))
}
impl Cores {
    fn ranks(&self, k: usize) -> Result<(), String> {
        let s = text(|d| gm_ranks(self.0.as_bytes(), k as u64, d));
        if s.is_empty() { Ok(()) } else { Err(s) }
    }
}
#[cfg(test)]
#[path = "frame_bar_tests.rs"]
pub mod tests;
