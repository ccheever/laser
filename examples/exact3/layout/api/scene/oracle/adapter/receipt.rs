use crate::scene_wire as w;
use scene_k as k;
pub(crate) type PatchedLive = Pages<(FragmentId, Vec<NodeKey>)>;
// A diff's table names fragments by their local ids in the diff's rows.
fn patches(live: &PatchedLive, above: Option<(&Pages<u32>, &w::Projection)>) -> Vec<u64> {
    if live.is_empty() {
        return vec![];
    }
    let id = |v: FragmentId| above.map_or(v.0, |(_, p)| p.local(v.0));
    let mut input: Vec<_> = live
        .nodes()
        .flat_map(|(n, (v, _))| [w::node(n), w::opt(Some(id(*v))), 0])
        .collect();
    if let Some((a, _)) = above {
        input.extend(a.nodes().flat_map(|(n, _)| [w::node(n), 0, 1]));
    }
    let mut table = vec![0; w::words(input.len(), 4)];
    assert!(k::la_scene_patch_table(&input, &mut table).unwrap());
    table
}
impl<T: LayoutTree> LayoutJob<T> {
    pub fn published_child(&self, child: FragmentId) -> FragmentId {
        let table = patches(&self.state.patched_live, None);
        if table.is_empty() {
            return FragmentId(k::la_layout_job_published_child(&table, 0, 0, child.0).unwrap());
        }
        assert!(w::live(self.arena(), child.0), "unknown fragment");
        self.arena().with(child, |f| {
            FragmentId(
                k::la_layout_job_published_child(&table, w::node(f.node), f.index, child.0)
                    .unwrap(),
            )
        })
    }
}

struct Workspace {
    state: [u64; 27],
    stack: Vec<u64>,
    meta: Vec<u64>,
    pool: Vec<u64>,
    pending: Vec<u64>,
    heap: Vec<u64>,
    ops: Vec<u64>,
    // Operations K has passed out of the window, in order.
    spill: Vec<u64>,
    consumed: Vec<u64>,
}
#[cfg(test)]
impl Workspace {
    fn len(&self) -> usize {
        usize::try_from(self.state[5]).unwrap()
    }
    fn directory_chunks(&self) -> usize {
        k::la_scene_directory_blocks(&self.meta).unwrap() as usize
    }
}

pub struct ReceiptDiffJob {
    arena: FragmentArena,
    unmatched: Workspace,
    view: w::Projection,
}
// The window of operations K may fill before it passes them out.
const WINDOW: u64 = u32::MAX as u64;
impl ReceiptDiffJob {
    pub fn new(arena: &FragmentArena, base: Option<FragmentId>, root: FragmentId) -> Self {
        Self::over(arena, base, root, &[])
    }
    // The rows hold the two trees and the patch replacements below them,
    // not the rest of the arena. Every loan starts empty: K asks for more.
    fn over(arena: &FragmentArena, base: Option<FragmentId>, root: FragmentId, live: &[u32]) -> Self {
        let named: Vec<u32> = [base.map_or(w::NONE, |v| v.0), root.0].into_iter().chain(live.iter().copied()).collect();
        let view = w::project(arena, &named, false);
        let mut state = [0; 27];
        state[26] = WINDOW;
        k::la_scene_job(&mut state, 0, base.map_or(w::NONE, |v| view.local(v.0)), view.local(root.0)).unwrap();
        for (i, &word) in state[..2].iter().enumerate() {
            if i == 0 && base.is_none() && word == u64::from(w::NONE) {
                continue;
            }
            let id = u32::try_from(word).unwrap();
            assert!(k::la_scene_live(&view.rows, id).unwrap(), "unknown fragment");
            arena.retain(FragmentId(view.global(word)))
        }
        let unmatched = Workspace {
            state,
            stack: vec![],
            meta: vec![],
            pool: vec![],
            pending: vec![],
            heap: vec![],
            ops: vec![],
            spill: vec![],
            consumed: vec![],
        };
        Self {
            arena: arena.clone(),
            unmatched,
            view,
        }
    }
    fn root(&self, word: u64) -> Option<FragmentId> {
        (word != u64::from(w::NONE)).then(|| FragmentId(self.view.global(word)))
    }
    pub(crate) async fn diff_with_patches(
        arena: &FragmentArena,
        base: Option<FragmentId>,
        root: FragmentId,
        live: &PatchedLive,
        above: &Pages<u32>,
        slices: &LayoutCheckpoints,
    ) -> (LayoutReceipt, Vec<NodeKey>) {
        let ids: Vec<u32> = live.nodes().map(|(_, (id, _))| id.0).collect();
        let mut diff = Self::over(arena, base, root, &ids);
        let table = patches(live, Some((above, &diff.view)));
        let receipt = slices.advance(|b| diff.poll(b, &table)).await;
        let m = &diff.unmatched;
        (
            receipt,
            m.consumed[..usize::try_from(m.state[11]).unwrap()]
                .iter()
                .copied()
                .map(w::key)
                .collect(),
        )
    }
    pub fn step(&mut self, budget: &mut Budget) -> Option<LayoutReceipt> {
        self.poll(budget, &[])
    }
    fn poll(&mut self, budget: &mut Budget, table: &[u64]) -> Option<LayoutReceipt> {
        let m = &mut self.unmatched;
        m.state[12] = budget.remaining as u64;
        m.state[13] = budget.spent as u64;
        // A growth request suspends the current charge. K owns the cursor,
        // amount to reserve, and the original direct/chunked decision.
        let done = loop {
            let ready = k::la_scene_poll(
                &mut m.state,
                &self.view.rows,
                &self.view.edges,
                table,
                &mut m.stack,
                &mut m.meta,
                &mut m.pool,
                &mut m.pending,
                &mut m.heap,
                &mut m.ops,
                &mut m.consumed,
            )
            .unwrap();
            let request = m.state[22];
            let loan = match request >> 32 {
                0 => break ready,
                1 => &mut m.ops,
                2 => &mut m.pending,
                3 => &mut m.heap,
                4 => &mut m.stack,
                5 => &mut m.consumed,
                6 => &mut m.meta,
                7 => &mut m.pool,
                8 => {
                    let n = usize::try_from(request & u64::from(u32::MAX)).unwrap();
                    m.spill.extend_from_slice(&m.ops[..n * 22]);
                    continue;
                }
                _ => panic!("scene loan exceeds u32"),
            };
            let target = usize::try_from(request & u64::from(u32::MAX)).unwrap();
            assert!(target > loan.len());
            loan.resize(target, 0);
        };
        budget.remaining = u32::try_from(m.state[12]).unwrap();
        budget.spent = u32::try_from(m.state[13]).unwrap();
        assert_eq!(m.state[16], 0, "scene storage refused");
        if done {
            m.retire_directory(&self.arena);
        }
        done.then(|| self.receipt(self.unmatched.state[7]))
    }
    fn receipt(&self, count: u64) -> LayoutReceipt {
        let m = &self.unmatched;
        // The spill holds exactly the operations K passed out.
        LayoutReceipt {
            base_root: self.root(m.state[0]),
            new_root: self.root(m.state[1]).unwrap(),
            ops: m
                .spill
                .chunks_exact(22)
                .chain(m.ops.chunks_exact(22))
                .take(count.try_into().unwrap())
                .map(w::decode)
                .collect(),
        }
    }
    pub(crate) fn keep(&mut self, receipt: LayoutReceipt) {
        let m = &mut self.unmatched;
        let chunks =
            k::la_scene_job(&mut m.state, 1, receipt.ops.len().try_into().unwrap(), 0).unwrap();
        let data = receipt.ops.iter().flat_map(w::operation).collect();
        let mut old = core::mem::replace(&mut m.spill, data);
        old.append(&mut m.ops);
        retire(&self.arena, old, chunks);
    }
    pub(crate) fn kept(&mut self) -> LayoutReceipt {
        k::la_scene_job(&mut self.unmatched.state, 2, 0, 0).unwrap();
        self.receipt(self.unmatched.state[14])
    }
}
fn retire(arena: &FragmentArena, data: Vec<u64>, blocks: u32) {
    if blocks != 0 {
        let size = data.len() / blocks as usize;
        arena.retire_values(data.into_iter().step_by(size.max(1)).take(blocks as usize));
    }
}
impl Workspace {
    fn retire_directory(&mut self, arena: &FragmentArena) {
        if self.meta.is_empty() {
            return;
        }
        let mut meta = core::mem::take(&mut self.meta);
        k::la_scene_retire(&meta, &mut self.state).unwrap();
        retire(
            arena,
            core::mem::take(&mut self.pool),
            u32::try_from(self.state[18]).unwrap(),
        );
        retire(
            arena,
            core::mem::take(&mut self.pending),
            u32::try_from(self.state[19]).unwrap(),
        );
        let mode = u32::try_from(self.state[21]).unwrap();
        if mode != 0 {
            arena.retire_values((0..usize::try_from(self.state[20]).unwrap()).map(move |_| {
                assert_eq!(k::la_pages_release(&mut meta, &[], mode).unwrap(), 1);
            }));
        }
    }
}
impl Drop for ReceiptDiffJob {
    fn drop(&mut self) {
        let m = &mut self.unmatched;
        let blocks = k::la_scene_job(&mut m.state, 3, 0, 0).unwrap();
        retire(
            &self.arena,
            core::mem::take(&mut m.stack),
            u32::try_from(m.state[17]).unwrap(),
        );
        m.retire_directory(&self.arena);
        let mut ops = core::mem::take(&mut m.spill);
        ops.append(&mut m.ops);
        retire(&self.arena, ops, blocks);
        for word in [m.state[0], m.state[1]] {
            if let Some(id) = self.root(word) {
                self.arena.release(id)
            }
        }
    }
}

pub fn apply_receipt(
    scene: &mut SceneModel,
    receipt: &LayoutReceipt,
) -> Result<(), SnapshotRequired> {
    let mut state = [
        w::opt(scene.root.map(|v| v.0)),
        w::opt(receipt.base_root.map(|v| v.0)),
        w::opt(Some(receipt.new_root.0)),
        scene.records.len() as u64,
    ];
    let mut records: Vec<_> = scene
        .records
        .iter()
        .flat_map(|(key, r)| w::record(*key, Some(&r.geometry), r.placement, 0))
        .collect();
    let ops: Vec<_> = receipt.ops.iter().flat_map(w::operation).collect();
    let n = scene.records.len() + receipt.ops.len();
    records.resize(w::words(n, 22), 0);
    let status =
        k::la_apply_receipt(&mut state, &mut records, &mut vec![0; w::words(n, 2)], &ops).unwrap();
    if status == 1 {
        return Err(SnapshotRequired);
    }
    scene.root = w::some(state[0]).map(FragmentId);
    scene.records = records
        .chunks_exact(22)
        .take(usize::try_from(state[3]).unwrap())
        .map(w::read)
        .collect();
    if status != 0 {
        panic!("called `Option::unwrap()` on a `None` value");
    }
    Ok(())
}
pub fn fresh_walk(arena: &FragmentArena, root: FragmentId) -> SceneModel {
    let (records, _, _) = w::walk(arena, root, None);
    SceneModel {
        root: Some(root),
        records: records.chunks_exact(22).map(w::read).collect(),
    }
}
