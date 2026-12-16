#[derive(Default)]
struct CommitBank {
    st: [u32; 2],
    meta: Vec<u64>,
    bytes: Vec<u8>,
}
impl CommitBank {
    fn insert(&mut self, commit: &GestureCommit) -> u64 {
        use exact_motion::gesture::GestureCommitKind::*;
        let mut p = [0u64; 6];
        let mut data = Vec::new();
        let kind = match &commit.kind {
            SwipeRight => 0,
            SwipeLeft => 1,
            DetentRelease { target, velocity } => {
                p[..2].copy_from_slice(&[target.to_bits(), velocity.to_bits()]);
                2
            }
            HeightRelease { height, velocity } => {
                p[..2].copy_from_slice(&[height.to_bits(), velocity.to_bits()]);
                3
            }
            TransformRelease {
                x,
                y,
                scale,
                vx,
                vy,
                vscale,
            } => {
                p = [*x, *y, *scale, *vx, *vy, *vscale].map(f64::to_bits);
                4
            }
            DoubleTap => 5,
            LongPress => 6,
            PanRelease { vx, vy } => {
                p[..2].copy_from_slice(&[vx.to_bits(), vy.to_bits()]);
                7
            }
            ReorderDrop(d) => {
                let parts = [
                    d.item_key.as_str(),
                    d.before_key.as_deref().unwrap_or_default(),
                    &d.from_list_id,
                    &d.to_list_id,
                ];
                for (i, s) in parts.iter().enumerate() {
                    p[i] = s.len() as u64;
                    data.extend_from_slice(s.as_bytes())
                }
                p[4] = u64::from(d.before_key.is_some());
                8
            }
        };
        let mut key = [0];
        loop {
            let size = k::ah_commit_keep(
                &mut self.st,
                &mut self.meta,
                &mut self.bytes,
                commit.node,
                kind,
                &p,
                &data,
                &mut key,
            )
            .unwrap();
            if size == 0 {
                return key[0];
            }
            assert_ne!(size, u64::MAX);
            self.meta.resize((size >> 32) as usize, 0);
            self.bytes.resize(size as u32 as usize, 0);
        }
    }
    fn retire(&mut self, id: u64) {
        assert!(k::ah_commit_retire(&mut self.st, &mut self.meta, &mut self.bytes, id).unwrap());
    }
    fn take(&mut self, id: u64) -> GestureCommit {
        use exact_motion::gesture::{GestureCommitKind::*, ReorderDropCommit};
        let mut row = [0; 10];
        assert!(k::ah_commit_view(&self.st, &self.meta, id, &mut row).unwrap());
        let [node, tag, a, b, c, d, e, f, first, after] = row;
        let [x, y, scale, vx, vy, vscale] = [a, b, c, d, e, f].map(f64::from_bits);
        let kind = match tag {
            0 => SwipeRight,
            1 => SwipeLeft,
            2 => DetentRelease {
                target: x,
                velocity: y,
            },
            3 => HeightRelease {
                height: x,
                velocity: y,
            },
            4 => TransformRelease {
                x,
                y,
                scale,
                vx,
                vy,
                vscale,
            },
            5 => DoubleTap,
            6 => LongPress,
            7 => PanRelease { vx: x, vy: y },
            8 => {
                let mut src = &self.bytes[first as usize..after as usize];
                let [item_key, before, from_list_id, to_list_id] = [a, b, c, d].map(|n| {
                    let (field, tail) = src.split_at(n as usize);
                    src = tail;
                    std::str::from_utf8(field).unwrap().to_owned()
                });
                assert!(src.is_empty());
                ReorderDrop(Box::new(ReorderDropCommit {
                    item_key,
                    before_key: (e != 0).then_some(before),
                    from_list_id,
                    to_list_id,
                }))
            }
            _ => unreachable!(),
        };
        self.retire(id);
        GestureCommit { node, kind }
    }
}
