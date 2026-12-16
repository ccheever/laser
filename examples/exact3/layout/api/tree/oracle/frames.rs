// Start both private cursors at the same ordinal. A small tree exercises
// the missing-child read at high positions without a multi-GiB fixture.
#![allow(dead_code)]
use exact_layout::*;
mod tree_k;
mod original {
    include!("stock.rs");
    pub fn from(
        tree: &SimpleTree,
        k: NodeKey,
        mode: u32,
        at: usize,
    ) -> Vec<Option<Option<NodeKey>>> {
        let mut c = match mode {
            0 => BoxChildren::measured(k),
            1 => BoxChildren(Cursor::MeasuredNested(Box::new(vec![(k, at)]))),
            _ => BoxChildren::new(k),
        };
        match &mut c.0 {
            Cursor::Measured { index, .. } => *index = u32::try_from(at).unwrap(),
            Cursor::Raw(raw) => raw.walk[0].1 = at,
            _ => (),
        }
        (0..5).map(|_| c.step(tree)).collect()
    }
}
mod projected {
    include!("projected.rs");
    pub fn from(
        tree: &SimpleTree,
        k: NodeKey,
        mode: u32,
        at: usize,
    ) -> Vec<Option<Option<NodeKey>>> {
        let mut c = if mode == 2 {
            BoxChildren::new(k)
        } else {
            BoxChildren::measured(k)
        };
        match &mut c.0 {
            Cursor::Measured { walk } if mode == 1 => {
                c.0 = Cursor::MeasuredNested(Box::new(Walk {
                    header: *walk,
                    frames: vec![[key(walk), at as u64]],
                }))
            }
            Cursor::Measured { walk } => walk[4] = u32::try_from(at).unwrap(),
            Cursor::Raw(raw) => raw.walk.frames[0][1] = at as u64,
            _ => unreachable!(),
        }
        (0..5).map(|_| c.step(tree)).collect()
    }
}
fn main() {
    let mut t = SimpleTree::default();
    let r = t.insert(None, BoxStyle::default());
    let a = t.insert(
        Some(r),
        BoxStyle {
            display: Display::Contents,
            ..BoxStyle::default()
        },
    );
    t.insert(Some(a), BoxStyle::default());
    t.set_text(a, "x".into());
    t.set_text(r, "y".into());
    let mut n = 0;
    for mode in 0..3 {
        for at in [
            0,
            1,
            0xffff_fffe,
            0xffff_ffff,
            0x1_0000_0000,
            0x1_0000_0001,
            usize::MAX - 1,
            usize::MAX,
        ] {
            if mode == 0 && at > u32::MAX as usize || mode == 1 && at == usize::MAX {
                continue;
            }
            let want = original::from(&t, r, mode, at);
            let got = projected::from(&t, r, mode, at);
            assert_eq!(got, want, "mode {mode} at {at}");
            n += 1;
        }
    }
    println!("{n} traces, {} steps", n * 5);
}
