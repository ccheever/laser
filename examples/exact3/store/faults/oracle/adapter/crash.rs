// Borrow the public snapshot. Preserve the operator order supplied by the host.
use crate::{disk::Op, Crash, Image};
use std::{collections::BTreeMap, rc::Rc};

pub struct States {
    pub exhaustive: bool,
    pub images: BTreeMap<Image, String>,
    #[cfg(debug_assertions)]
    pub histories: usize,
}

fn num(b: &mut &[u8]) -> u32 {
    let n = u32::from_le_bytes(b[..4].try_into().unwrap());
    *b = &b[4..];
    n
}
fn field<'a>(b: &mut &'a [u8]) -> &'a [u8] {
    let n = num(b) as usize;
    let (x, tail) = b.split_at(n);
    *b = tail;
    x
}
fn image(b: &mut &[u8]) -> Image {
    (0..num(b))
        .map(|_| (num(b), Rc::new(field(b).to_vec())))
        .collect()
}

impl Crash {
    fn send(&self, mode: u32, path: &str, seed: u64, bound: usize, samples: usize) -> Vec<u8> {
        let mut input = Vec::new();
        let mut record = |kind: u8, id: u32, at: usize, data: &[u8]| {
            input.push(kind);
            for x in [id, at.try_into().unwrap(), data.len().try_into().unwrap()] {
                input.extend(x.to_le_bytes())
            }
            input.extend(data);
        };
        for (&id, b) in &self.base {
            record(0, id, 0, b)
        }
        for (id, op) in &self.ops {
            match op {
                Op::Write(at, v) => record(1, *id, *at, v),
                Op::Resize(n) => record(2, *id, *n, &[]),
                Op::LoseName => record(3, *id, 0, &[]),
                Op::Remove => record(4, *id, 0, &[]),
            }
        }
        let mut output = vec![0; input.len() + 4096];
        loop {
            let size = kcuts::sf_snapshot(
                &input,
                path.as_bytes(),
                mode,
                seed,
                u32::try_from(bound).expect("bound exceeds K count"),
                samples.try_into().unwrap(),
                &mut output,
            )
            .unwrap();
            assert_ne!(size, u32::MAX);
            if size as usize <= output.len() {
                output.truncate(size as usize);
                return output;
            }
            output.resize(size as usize, 0);
        }
    }
    pub fn resolve(&self, choices: &str) -> Option<Image> {
        let data = self.send(1, choices, 0, 0, 0);
        (!data.is_empty()).then(|| image(&mut data.as_slice()))
    }
    pub fn states(&self, seed: u64, bound: usize, samples: usize) -> States {
        let v = self.send(0, "", seed, bound, samples);
        let mut b = &v[1..];
        let _histories = num(&mut b);
        let images = (0..num(&mut b))
            .map(|_| {
                (
                    image(&mut b),
                    String::from_utf8(field(&mut b).to_vec()).unwrap(),
                )
            })
            .collect();
        assert!(b.is_empty());
        States {
            images,
            exhaustive: v[0] != 0,
            #[cfg(debug_assertions)]
            histories: _histories as usize,
        }
    }

    pub fn flipped(&self, file: u32, at: u64, bit: u8) -> Option<Self> {
        let v = self.send(2, "", at, file as usize, bit as usize);
        (!v.is_empty()).then(|| Self {
            base: image(&mut v.as_slice()),
            ops: self.ops.clone(),
        })
    }
}
