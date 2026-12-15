// Native types are projected only at the two edges of the queue.
// The live representation is the numeric row and its K-addressed bytes.
#[derive(Default)]
struct CommitStorage {
    node: u64,
    words: [u64; 7],
    pool: Vec<u8>,
}

impl CommitStorage {
    fn from_motion(c: &GestureCommit, node: u64) -> Self {
        use GestureCommitKind::*;
        let mut v = [0.0; 6];
        let mut text = [""; 4];
        let mut present = false;
        match &c.kind {
            SwipeLeft | SwipeRight | DoubleTap | LongPress => {}
            DetentRelease { target, velocity }
            | HeightRelease {
                height: target,
                velocity,
            }
            | PanRelease {
                vx: target,
                vy: velocity,
            } => {
                v[0] = *target;
                v[1] = *velocity;
            }
            TransformRelease {
                x,
                y,
                scale,
                vx,
                vy,
                vscale,
            } => v = [*x, *y, *scale, *vx, *vy, *vscale],
            ReorderDrop(r) => {
                present = r.before_key.is_some();
                text = [
                    &r.item_key,
                    r.before_key.as_deref().unwrap_or(""),
                    &r.from_list_id,
                    &r.to_list_id,
                ];
            }
        }
        let wire = c.wire_id();
        let [a, b, x, y] = text.map(|s| u32::try_from(s.len()).unwrap());
        let n = apple_gesture_commit_size(wire, a, b, x, y).unwrap();
        let mut row = Self {
            node,
            words: [0; 7],
            pool: vec![0; usize::try_from(n).unwrap()],
        };
        let [i, j, k, l] = text.map(str::as_bytes);
        assert_eq!(
            apple_gesture_commit_pack(
                wire,
                &v.map(f64::to_bits),
                i,
                j,
                k,
                l,
                present,
                &mut row.words,
                &mut row.pool
            )
            .unwrap(),
            0
        );
        row
    }
    fn field(&self, id: u32) -> Option<String> {
        let at = apple_gesture_commit_range(&self.words, id, self.pool.len().try_into().unwrap())
            .unwrap();
        if at == u64::MAX {
            return None;
        }
        let start = (at >> 32) as usize;
        Some(
            std::str::from_utf8(&self.pool[start..start + at as u32 as usize])
                .unwrap()
                .into(),
        )
    }
    fn project(self) -> GestureCommit {
        use GestureCommitKind::*;
        let [_, x, y, scale, vx, vy, vscale] = self.words.map(f64::from_bits);
        let kind = match self.words[0] {
            9 => SwipeRight,
            10 => SwipeLeft,
            11 => DetentRelease {
                target: x,
                velocity: y,
            },
            12 => HeightRelease {
                height: x,
                velocity: y,
            },
            13 => TransformRelease {
                x,
                y,
                scale,
                vx,
                vy,
                vscale,
            },
            14 => DoubleTap,
            15 => LongPress,
            16 => PanRelease { vx: x, vy: y },
            17 => ReorderDrop(Box::new(exact_motion::gesture::ReorderDropCommit {
                item_key: self.field(0).unwrap(),
                before_key: self.field(1),
                from_list_id: self.field(2).unwrap(),
                to_list_id: self.field(3).unwrap(),
            })),
            _ => unreachable!(),
        };
        GestureCommit {
            node: self.node,
            kind,
        }
    }
}

// The pinned unit test observes pending_commits.iter().map(|c| c.node).
// Read the live prefix from the owner without consuming it or caching it.
#[cfg(test)]
struct PendingNode {
    node: u64,
}
#[cfg(test)]
impl host::Session {
    fn iter(&mut self) -> impl Iterator<Item = PendingNode> + '_ {
        (0..u32::MAX).map_while(|i| {
            let mut words = [0; 8];
            match self.read_commit(0, i, &mut words, &mut []).unwrap() {
                -1 => None,
                _ => Some(PendingNode { node: words[0] }),
            }
        })
    }
}
