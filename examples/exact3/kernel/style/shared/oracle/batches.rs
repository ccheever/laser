// Exercise the CLI transaction boundary using the stock tree for each trial.
// Rust retains a prefix on error, so replay the last published operations
// into a fresh Rust tree before applying the next candidate batch.
include!("tree_reference.inc");
use laser_style as k;

#[derive(Default, Clone, Debug, PartialEq)]
struct Snapshot {
    head: k::KsTreeBatch,
    nodes: [u64; 16],
    roots: [u32; 8],
    edges: [u32; 32],
}

impl Snapshot {
    fn apply(&self, rows: &[u32], kids: &[u32], actions: &mut [u64]) -> Self {
        let mut next = Self::default();
        let mut index = [u64::MAX; 16];
        next.head = k::ks_style_tree_apply(
            &self.head,
            &self.nodes,
            &self.edges,
            &self.roots,
            rows,
            kids,
            &mut next.nodes,
            &mut index,
            &mut next.edges,
            &mut next.roots,
            actions,
        )
        .unwrap();
        next
    }

    fn check(&self, tree: &StyleTree, slots: &[u32]) {
        assert_eq!(self.head.nodes as usize, slots.len());
        assert_eq!(&self.roots[..self.head.roots as usize], tree.roots());
        let mut used = 0;
        for (i, &id) in slots.iter().enumerate() {
            let view = tree.node(id).unwrap();
            let node = self.nodes[2 * i];
            let links = self.nodes[2 * i + 1];
            let parent = (links as u32).checked_sub(1).map(|p| slots[p as usize]);
            assert_eq!(
                (node as u32, (node >> 32) as u32, parent),
                (view.id, view.node_type as u32, view.parent)
            );
            let at = (links >> 32) as usize;
            let count = if at == 0 {
                0
            } else {
                self.edges[at - 1] as usize
            };
            assert_eq!(&self.edges[at..at + count], view.children());
            if at != 0 {
                used += count + 1;
            }
        }
        assert_eq!(self.head.edges as usize, used);
    }
}

fn main() {
    let mut rng = 0x7d08_b335_5512_a7c9;
    let mut counts = [0u32; 4];
    for _ in 0..100_000 {
        let ids = [
            0,
            u32::MAX,
            1,
            17,
            33,
            49,
            65,
            (next(&mut rng) & 0x7fff_ffff) | 0x100,
        ];
        let mut live = Snapshot::default();
        let mut committed = Vec::new();
        let mut slots = Vec::new();
        for _ in 0..10 {
            let mut rust = StyleTree::new();
            rust.apply(&committed).unwrap();
            live.check(&rust, &slots);
            let mut trial = slots.clone();
            let mut ops = Vec::new();
            let mut rows = Vec::new();
            let mut kids = Vec::new();
            let mut want = Vec::new();
            let mut failure = None;
            let n = next(&mut rng) % 7;
            for i in 0..n {
                let at = next(&mut rng) as usize % ids.len();
                let id = ids[at];
                let kind = next(&mut rng) % 8;
                let tag = (next(&mut rng) % 9).saturating_sub(4);
                let first = kids.len();
                if tag == 3 && at < 7 {
                    for _ in 0..next(&mut rng) % 4 {
                        kids.push(ids[at + 1 + next(&mut rng) as usize % (7 - at)]);
                    }
                }
                let list = &kids[first..];
                rows.extend([tag, id, kind, 0, 0, 0, first as u32, list.len() as u32]);
                ops.push(operation(tag, id, kind, list));
                let found = trial.iter().position(|&v| v == id);
                let (action, slot) = match (tag, found) {
                    (0, None) => {
                        trial.push(id);
                        (1, trial.len() - 1)
                    }
                    (_, Some(pos)) => ([2, 3, 4, 5, 5][tag as usize], pos),
                    (_, None) => {
                        failure.get_or_insert((if tag == 4 { 7 } else { 6 }, i, id));
                        continue;
                    }
                };
                want.push((action << 32) | slot as u64);
            }
            let before = live.clone();
            let mut actions = vec![u64::MAX; n as usize];
            let stage = live.apply(&rows, &kids, &mut actions);
            assert_eq!(before, live);
            let h = stage.head;
            match rust.apply(&ops) {
                Ok(()) => {
                    assert_eq!(failure, None);
                    assert_eq!((h.status, h.operation), (0, n));
                    assert_eq!(actions, want);
                    stage.check(&rust, &trial);
                    live = stage;
                    committed.extend(ops);
                    slots = trial;
                    counts[0] += 1;
                }
                Err(error) => {
                    assert_eq!((h.status, h.operation, h.id), failure.unwrap());
                    assert_eq!((h.nodes, h.edges, h.roots), (0, 0, 0));
                    let mut buf = [0; 64];
                    let len = k::ks_tree_error(h.status, h.id, &mut buf).unwrap();
                    assert_eq!(&buf[..len as usize], error.as_bytes());
                    counts[(h.status - 5) as usize] += 1;
                    counts[3] += u32::from(h.operation > 0);
                }
            }
        }
    }
    assert_eq!(counts[..3].iter().sum::<u32>(), 1_000_000);
    assert!(counts.iter().all(|&n| n > 0));
    println!("{counts:?}");
}
