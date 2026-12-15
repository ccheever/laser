use crate::scene_wire as w;
use scene_k as k;
pub(crate) type PatchedLive = Pages<(FragmentId, Vec<NodeKey>)>;
fn patches(live: &PatchedLive, above: Option<&Pages<u32>>) -> Vec<u64> {
    if live.is_empty() {
        return vec![];
    }
    let mut input: Vec<_> = live
        .nodes()
        .flat_map(|(n, (id, _))| [w::node(n), w::opt(Some(id.0)), 0])
        .collect();
    if let Some(a) = above {
        input.extend(a.nodes().flat_map(|(n, _)| [w::node(n), 0, 1]));
    }
    let mut table = vec![0; input.len() * 4];
    assert!(k::la_scene_patch_table(&input, &mut table).unwrap());
    table
}
impl<T: LayoutTree> LayoutJob<T> {
    pub fn published_child(&self, child: FragmentId) -> FragmentId {
        let table = patches(&self.state.patched_live, None);
        if table.is_empty() {
            return FragmentId(k::la_layout_job_published_child(&table, 0, 0, child.0).unwrap());
        }
        self.arena().with(child, |f| {
            FragmentId(
                k::la_layout_job_published_child(&table, w::node(f.node), f.index, child.0)
                    .unwrap(),
            )
        })
    }
}

struct Workspace {
    state: [u64; 22],
    stack: Vec<u64>,
    meta: Vec<u64>,
    pool: Vec<u64>,
    pending: Vec<u64>,
    heap: Vec<u64>,
    ops: Vec<u64>,
    consumed: Vec<u64>,
}
#[cfg(test)]
impl Workspace {
    fn len(&self) -> usize {
        self.state[5] as usize
    }
    fn directory_chunks(&self) -> usize {
        k::la_scene_directory_blocks(&self.meta).unwrap() as usize
    }
}

pub struct ReceiptDiffJob {
    arena: FragmentArena,
    unmatched: Workspace,
    rows: Vec<u64>,
    edges: Vec<u64>,
}
impl ReceiptDiffJob {
    pub fn new(arena: &FragmentArena, base: Option<FragmentId>, root: FragmentId) -> Self {
        let mut state = [0; 22];
        k::la_scene_job(&mut state, 0, base.map_or(w::NONE, |v| v.0), root.0).unwrap();
        for &id in &state[..2] {
            if id != w::NONE as u64 {
                arena.retain(FragmentId(id as u32))
            }
        }
        let (rows, edges) = w::view(arena);
        let n = 2 + edges.len() / 3;
        let unmatched = Workspace {
            state,
            stack: vec![0; n * 4],
            meta: vec![0; 81 + n * 16],
            pool: vec![0; k::la_scene_page_words(&rows).unwrap() as usize],
            pending: vec![0; n * 8],
            heap: vec![0; n * 2],
            ops: vec![0; n * 22 * 4],
            consumed: vec![0; n * 2],
        };
        Self {
            arena: arena.clone(),
            unmatched,
            rows,
            edges,
        }
    }
    pub(crate) async fn diff_with_patches(
        arena: &FragmentArena,
        base: Option<FragmentId>,
        root: FragmentId,
        live: &PatchedLive,
        above: &Pages<u32>,
        slices: &LayoutCheckpoints,
    ) -> (LayoutReceipt, Vec<NodeKey>) {
        let mut diff = Self::new(arena, base, root);
        let table = patches(live, Some(above));
        let receipt = slices.advance(|b| diff.poll(b, &table)).await;
        let m = &diff.unmatched;
        (
            receipt,
            m.consumed[..m.state[11] as usize]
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
        let done = k::la_scene_poll(
            &mut m.state,
            &self.rows,
            &self.edges,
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
        budget.remaining = m.state[12] as u32;
        budget.spent = m.state[13] as u32;
        assert_eq!(m.state[16], 0, "scene storage refused");
        if done {
            m.retire_directory(&self.arena);
        }
        done.then(|| self.receipt())
    }
    fn receipt(&self) -> LayoutReceipt {
        let m = &self.unmatched;
        LayoutReceipt {
            base_root: (m.state[0] != w::NONE as u64).then_some(FragmentId(m.state[0] as u32)),
            new_root: FragmentId(m.state[1] as u32),
            ops: m
                .ops
                .chunks_exact(22)
                .take(m.state[7] as usize)
                .map(w::decode)
                .collect(),
        }
    }
    pub(crate) fn keep(&mut self, receipt: LayoutReceipt) {
        let m = &mut self.unmatched;
        let chunks =
            k::la_scene_job(&mut m.state, 1, receipt.ops.len().try_into().unwrap(), 0).unwrap();
        let data = receipt.ops.iter().flat_map(w::operation).collect();
        retire(&self.arena, core::mem::replace(&mut m.ops, data), chunks);
    }
    pub(crate) fn kept(&mut self) -> LayoutReceipt {
        k::la_scene_job(&mut self.unmatched.state, 2, 0, 0).unwrap();
        self.receipt()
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
            self.state[18] as u32,
        );
        retire(
            arena,
            core::mem::take(&mut self.pending),
            self.state[19] as u32,
        );
        let mode = self.state[21] as u32;
        if mode != 0 {
            arena.retire_values((0..self.state[20] as usize).map(move |_| {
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
            m.state[17] as u32,
        );
        m.retire_directory(&self.arena);
        retire(&self.arena, core::mem::take(&mut m.ops), blocks);
        for &id in &m.state[..2] {
            if id != w::NONE as u64 {
                self.arena.release(FragmentId(id as u32))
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
    records.resize(n * 22, 0);
    match k::la_apply_receipt(&mut state, &mut records, &mut vec![0; n * 2], &ops).unwrap() {
        0 => {
            scene.root = w::some(state[0]).map(FragmentId);
            scene.records = records
                .chunks_exact(22)
                .take(state[3] as usize)
                .map(w::read)
                .collect();
            Ok(())
        }
        1 => Err(SnapshotRequired),
        _ => panic!("invalid scene edit"),
    }
}
pub fn fresh_walk(arena: &FragmentArena, root: FragmentId) -> SceneModel {
    let (records, _, _) = w::walk(arena, root, None);
    SceneModel {
        root: Some(root),
        records: records.chunks_exact(22).map(w::read).collect(),
    }
}
