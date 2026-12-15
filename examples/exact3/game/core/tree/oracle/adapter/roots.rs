#[derive(Default)]
struct Found {
    state: [u64; 6],
    path: Vec<u64>,
    nodes: Vec<u64>,
    roots: Vec<(Entity, Option<Entity>)>,
}

fn roots(w: &World, set: &[u32], posed: bool, f: &mut Found) {
    let mask = flags(&w.hier);
    assert!(k::gc_tree_begin(&mut f.state, mask).unwrap());
    f.roots.clear();
    for &index in set {
        let Some(e) = w.store.at(index) else { continue };
        let mut at = e;
        let mut previous = None;
        loop {
            let up = links(w, at).parent;
            let r = k::gc_tree_root(
                set,
                &mut f.state,
                &mut f.nodes,
                &mut f.path,
                bits(previous),
                bits(up),
                some(previous) | some(up) << 1,
                posed && previous.is_some() && w.store.has::<Transform>(at),
                posed,
                mask,
            )
            .unwrap();
            match r.status {
                0 => {
                    f.roots.push((e, entity(r.above)));
                    break;
                }
                1 => {
                    // A request names the present parent just observed.
                    previous = Some(unpack(r.request));
                    at = unpack(r.request);
                }
                2 => {
                    let n = k::gc_tree_grow(u32::try_from(f.nodes.len() / 6).expect("tree count exceeds u32"), 0).unwrap() as usize;
                    assert_ne!(n, 0);
                    f.nodes.resize(n * 6, 0);
                    f.path.resize(n * 2, 0);
                }
                3 => break,
                _ => unreachable!(),
            }
        }
    }
    w.hier.count(|c| {
        c.ancestors += f.state[3];
        c.memo += f.state[4];
    });
}

#[derive(Default)]
struct SortLoans(Vec<u64>, Vec<u64>);

impl SortLoans {
    fn sorted(&mut self, values: &mut Vec<u32>, fresh: bool) {
        if fresh {
            *self = Self::default();
        }
        self.0.resize(2 * values.len(), 0);
        self.1.resize(2 * values.len(), 0);
        let n = k::gc_tree_sorted(values, &mut self.0, &mut self.1).unwrap();
        assert_ne!(n, u32::MAX);
        values.truncate(n as usize);
    }
}
