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
        assert_ne!(n, u32::MAX - 1, "invalid reading");
        if n != u32::MAX {
            v.truncate(n as usize);
            return String::from_utf8(v).unwrap();
        }
        v.resize(v.len() * 2, 0);
    }
}
impl Work {
    fn args(&self) -> Option<GmWork> {
        match self {
            Self::Unread(_) => None,
            Self::Counted {
                cycles: [a, b],
                core,
            } => Some(GmWork {
                ours: (a >> 1) as u64,
                half: (a & 1) as u32,
                theirs: (b >> 1) as u64,
                other: (b & 1) as u32,
                core: *core as u64,
            }),
        }
    }
    pub fn met(&self) -> Option<bool> {
        self.args().map(|w| gm_met(&w).unwrap())
    }
    pub fn ratio(&self) -> Option<f64> {
        self.args().map(|w| gm_ratio(&w).unwrap())
    }
    pub fn medians(&self) -> Option<[String; 2]> {
        self.args().map(|w| {
            [(w.ours, w.half), (w.theirs, w.other)].map(|(x, h)| text(|d| gm_halved(x, h, d)))
        })
    }
    pub fn said(&self, of: &str, frame: &str) -> String {
        let reason = match self {
            Self::Unread(s) => s.as_bytes(),
            _ => &[],
        };
        text(|d| {
            gm_said(
                &self.args().unwrap_or_default(),
                of.as_bytes(),
                frame.as_bytes(),
                reason,
                d,
            )
        })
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
#[derive(Default)]
pub struct Evidence(String);
impl Evidence {
    pub fn row(&mut self, line: &str) -> bool {
        let used = gm_row(line.as_bytes()).unwrap();
        if used {
            self.0.push_str(line);
            self.0.push('\n');
        }
        used
    }
    pub fn work(&self, p: usize, w: usize) -> Work {
        let mut words = [0; 36];
        let mut bytes = vec![0; 2048];
        while gm_evidence(self.0.as_bytes(), &mut words, &mut bytes).unwrap() == u32::MAX {
            bytes.resize(bytes.len() * 2, 0)
        }
        let index = 6 * (p * 2 + w);
        let offset = words[..index].iter().step_by(6).sum::<u64>() as usize;
        let [n, a, h, b, j, core] = words[index..index + 6].try_into().unwrap();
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
