// Wrap calls to the original bodies in a scratch copy. Each recorded prefix
// is a separate vector, so an extra read fails even for identical replies.
fn trace(w: &[u64], d: &[u64]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("LEAF_LOG").unwrap())
        .unwrap();
    let line = format!(
        "{}\t{:?}\t{:?}\n",
        std::thread::current().name().unwrap_or(""),
        w,
        d
    );
    file.write_all(line.as_bytes()).unwrap();
}
struct Capture<'a> {
    source: &'a dyn MeasureLeaf,
    calls: std::cell::RefCell<Vec<([Option<U>; 2], Result<LeafMetrics, LeafFailure>)>>,
}
impl MeasureLeaf for Capture<'_> {
    fn natural_block_is_final(&self) -> bool {
        self.source.natural_block_is_final()
    }
    fn measure(&self, k: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
        let result = self.source.measure(k);
        self.calls.borrow_mut().push((k, result));
        result
    }
}
pub(crate) fn apply_block_offer(
    tree: &dyn LayoutTree,
    node: NodeKey,
    space: &mut ConstraintSpace,
) -> Result<(), LayoutRefusal> {
    let w = offer_input(tree, node, space);
    let ans = original_offer(tree, node, space);
    let mut d = [0; 2];
    if let Err(LayoutRefusal::InvalidLength(e)) = ans {
        d[0] = diagnostic(e)
    }
    if w[3] == 0 {
        d[1] = opt(space.fixed[0].map(|v| v.0))
    }
    trace(&w[..12], &d);
    ans
}
fn answer(
    source: Option<&dyn MeasureLeaf>,
    space: &ConstraintSpace,
    intrinsic_query: bool,
    ctx: &StepContext<'_>,
    epoch: Epoch,
    mut memos: Option<&mut Pages<LeafMemo>>,
    budget: &mut Budget,
) -> Result<FrameAnswer, LayoutRefusal> {
    let (mut w, _) = frame_input(source, space, intrinsic_query, ctx, epoch, memos.as_deref());
    let capture = source.map(|source| Capture {
        source,
        calls: Default::default(),
    });
    let source = capture.as_ref().map(|s| s as &dyn MeasureLeaf);
    let before = (
        budget.layout_work.cyclic_leaf_preferred,
        budget.layout_work.cyclic_leaf_maxima,
    );
    let ans = original_answer(
        source,
        space,
        intrinsic_query,
        ctx,
        epoch,
        memos.as_deref_mut(),
        budget,
    );
    if let Some(c) = capture {
        for (k, result) in c.calls.into_inner() {
            trace(&w, &[2, 0, opt(k[0]), opt(k[1])]);
            let i = 95 + 11 * usize::try_from(w[94]).unwrap();
            w[i..i + 11].copy_from_slice(&reply(result));
            w[94] += 1;
        }
    }
    let mut d = [0; 32];
    d[7] = HeightProof::Measured as u64;
    match ans {
        Ok(FrameAnswer::Layout(id)) => {
            let f = ctx.arena.get(id);
            d[2] = raw(f.size.width);
            d[3] = raw(f.size.height);
            d[4] = opt(f.baselines.first);
            d[5] = opt(f.bfc_block_offset);
            d[6] = f.exclusions_out.map_or(0, |v| (1 << 32) | v.0 as u64);
            d[7] = f.proof as u64;
            d[8] = f.scroll.is_some() as u64;
            d[24..28].copy_from_slice(&sides(f.padding));
            d[28..32].copy_from_slice(&sides(f.border));
        }
        Ok(FrameAnswer::Intrinsic(pair)) => {
            d[0] = 1;
            d[2] = raw(pair.min_content);
            d[3] = raw(pair.max_content);
        }
        Err(LayoutRefusal::Leaf(e)) => {
            d[0] = 3;
            d[1] = e as u64;
        }
        Err(LayoutRefusal::InvalidLength(e)) => {
            d[0] = 4;
            d[1] = diagnostic(e);
        }
        Err(LayoutRefusal::UnlinkedSolver(_)) => d[0] = 5,
        _ => panic!("{ans:?}"),
    }
    d[9] = (budget.layout_work.cyclic_leaf_preferred - before.0) as u64;
    d[10] = (budget.layout_work.cyclic_leaf_maxima - before.1) as u64;
    d[11] = w[94];
    d[12..24].copy_from_slice(&slot(memos.and_then(|m| m.get(&ctx.node))));
    trace(&w, &d[..if d[0] == 0 { 32 } else { 24 }]);
    ans
}
pub fn measure_leaf_cached(
    tree: &dyn LayoutTree,
    node: NodeKey,
    src: &dyn MeasureLeaf,
    env: EnvRevision,
    known: [Option<U>; 2],
    leaf_memos: &mut Pages<LeafMemo>,
) -> Option<(U, U, U, Option<U>)> {
    let mut w = [0; 29];
    w[..5].copy_from_slice(&[7, opt(known[0]), opt(known[1]), tree.epoch(node).0, env.0]);
    w[5..17].copy_from_slice(&slot(leaf_memos.get(&node)));
    let capture = Capture {
        source: src,
        calls: Default::default(),
    };
    let result = original_cached(tree, node, &capture, env, known, leaf_memos);
    for (_, m) in capture.calls.into_inner() {
        trace(&w, &[2]);
        w[17] = 1;
        w[18..29].copy_from_slice(&reply(m));
    }
    let mut d = [0; 17];
    if let Some((lo, hi, h, b)) = result {
        d[..5].copy_from_slice(&[1, raw(lo), raw(hi), raw(h), opt(b)]);
    }
    d[5..].copy_from_slice(&slot(leaf_memos.get(&node)));
    trace(&w, &d);
    result
}
fn intrinsic_space(i: &IntrinsicInput) -> ConstraintSpace {
    let s = original_intrinsic(i);
    trace(
        &[
            9,
            i.writing.mode as u64,
            i.writing.direction as u64,
            i.env.0,
            opt(i.percent_basis[0]),
            opt(i.percent_basis[1]),
            opt(i.definite_block),
            i.ignore_preferred_inline_size as u64,
            i.ignore_inline_bounds as u64,
            i.epoch.0,
        ],
        &[
            s.writing.mode as u64,
            s.writing.direction as u64,
            s.env.0,
            opt(s.percent_basis[0]),
            opt(s.percent_basis[1]),
            opt(s.fixed[1].map(|v| v.0)),
            s.ignore_own_size[0] as u64,
            s.ignore_own_bounds[0] as u64,
            s.fixed[1].is_none_or(|v| v.1.0) as u64,
            s.ignore_own_size[1] as u64,
            s.ignore_own_bounds[1] as u64,
        ],
    );
    s
}
fn source_tag(v: Option<Option<&Source>>) -> u64 {
    match v {
        None => 0,
        Some(None) => 1,
        Some(Some(s)) => 2 + s.natural_block_is_final() as u64,
    }
}
impl SimpleTree {
    fn observed_post(
        &mut self,
        node: NodeKey,
        at: Epoch,
        source: Option<Source>,
        local: bool,
    ) -> Result<bool, LeafSuperseded> {
        // A dead node has no epoch to borrow. Let the original assertion
        // run before taking any observations from it.
        if !self.contains(node) {
            return if local {
                Ok(self.original_local(node, source))
            } else {
                self.original_post(node, at, source).map(|_| false)
            };
        }
        let old = self.leaves.as_ref().and_then(|t| t.get(node));
        let same = old
            .flatten()
            .zip(source.as_ref())
            .is_some_and(|(x, y)| Rc::ptr_eq(x, y));
        let before = self.natural_gen();
        let installed = self.has_source(node, source.as_ref());
        let w = [
            11,
            source_tag(old),
            source_tag(source.as_ref().map(Some)),
            same as u64,
            at.0,
            self.epoch(node).0,
            local as u64,
        ];
        let result = if local {
            Ok(self.original_local(node, source))
        } else {
            self.original_post(node, at, source).map(|_| false)
        };
        trace(
            &w,
            &[
                result.is_err() as u64,
                (result.is_ok() && !installed) as u64,
                result.unwrap_or(false) as u64,
                (before != self.natural_gen()) as u64,
                installed as u64,
            ],
        );
        result
    }
    pub fn set_measured_leaf(
        &mut self,
        node: NodeKey,
        measured_at: Epoch,
        source: Option<Source>,
    ) -> Result<(), LeafSuperseded> {
        self.observed_post(node, measured_at, source, false)
            .map(|_| ())
    }
    pub fn replace_measured_leaf_local(&mut self, node: NodeKey, source: Option<Source>) -> bool {
        self.observed_post(node, Epoch(0), source, true).unwrap()
    }
}
