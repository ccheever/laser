fn call(words: &[u64]) -> [u64; 33] {
    let mut w = [0; 128];
    w[..words.len()].copy_from_slice(words);
    let mut d = [0; 33];
    assert!(leaf_k::la_leaf_call(&w, &mut d).unwrap() > 0);
    d
}
fn unit(v: u64) -> U {
    U::from_raw(v as i32)
}
fn optional(v: u64) -> Option<U> {
    (v != 0).then(|| unit(v))
}
fn failure(v: u64) -> LeafFailure {
    match v {
        0 => LeafFailure::Unavailable,
        1 => LeafFailure::InvalidReply,
        2 => LeafFailure::HasChildren,
        _ => unreachable!(),
    }
}
fn error(v: u64) -> UnitDiagnostic {
    match v {
        1 => UnitDiagnostic::NanInput,
        2 => UnitDiagnostic::Saturated,
        3 => UnitDiagnostic::ZeroDenominator,
        4 => UnitDiagnostic::FactorClamped,
        7 => UnitDiagnostic::NeedsIntrinsicSize,
        _ => unreachable!(),
    }
}
fn decode(d: &[u64]) -> Result<LeafMetrics, LeafFailure> {
    if d[0] != 0 {
        return Err(failure(d[0] - 1));
    }
    let pair = |i: usize| MinMaxSizes {
        min_content: unit(d[i]),
        max_content: unit(d[i + 1]),
    };
    Ok(LeafMetrics {
        size: [unit(d[1]), unit(d[2])],
        has_natural_size: d[3] != 0,
        contributions: [pair(4), pair(6)],
        ratio: (d[8] != 0).then(|| f64::from_bits(d[9])),
        baseline: optional(d[10]),
    })
}
fn metric_call(op: u64, m: LeafMetrics, known: [Option<U>; 2]) -> [u64; 33] {
    let mut w = [0; 14];
    w[..3].copy_from_slice(&[op, opt(known[0]), opt(known[1])]);
    w[3..].copy_from_slice(&metrics(m));
    call(&w)
}
impl MeasureLeaf for LeafMetrics {
    fn measure(&self, known: [Option<U>; 2]) -> Result<Self, LeafFailure> {
        decode(&metric_call(1, *self, known))
    }
}
fn store(memos: &mut Pages<LeafMemo>, node: NodeKey, d: &[u64]) {
    if d[0] != 0 {
        memos.insert(
            node,
            LeafMemo {
                epoch: Epoch(d[1]),
                env: EnvRevision(d[2]),
                min_w: d[3] as i32,
                max_w: d[4] as i32,
                nat_h: d[5] as i32,
                nat_baseline: d[6] as i32,
                nat_block_cap: d[7] as i32,
                last_w: d[8] as i32,
                last_h: d[9] as i32,
                last_baseline: d[10] as i32,
                last_block_cap: d[11] as i32,
            },
        );
    }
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
    let mut d = call(&w);
    if d[0] == 2 {
        w[17] = 1;
        w[18..].copy_from_slice(&reply(src.measure(known)));
        d = call(&w);
    }
    if d[32] != 0 {
        store(leaf_memos, node, &d[5..]);
    }
    (d[0] == 1).then(|| (unit(d[1]), unit(d[2]), unit(d[3]), optional(d[4])))
}
pub(crate) fn apply_block_offer(
    tree: &dyn LayoutTree,
    node: NodeKey,
    space: &mut ConstraintSpace,
) -> Result<(), LayoutRefusal> {
    let d = call(&offer_input(tree, node, space));
    if d[0] != 0 {
        return Err(error(d[0]).into());
    }
    if let Some(v) = optional(d[1]) {
        space.fixed[0] = Some((v, Definite(true)))
    }
    Ok(())
}
fn intrinsic_space(i: &IntrinsicInput) -> ConstraintSpace {
    let d = call(&[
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
    ]);
    let modes = [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
        WritingMode::SidewaysRl,
        WritingMode::SidewaysLr,
    ];
    ConstraintSpace {
        writing: Writing {
            mode: modes[d[0] as usize],
            direction: [Direction::Ltr, Direction::Rtl][d[1] as usize],
        },
        env: EnvRevision(d[2]),
        percent_basis: [optional(d[3]), optional(d[4])],
        fixed: [None, optional(d[5]).map(|v| (v, Definite(d[8] != 0)))],
        ignore_own_size: [d[6] != 0, d[9] != 0],
        ignore_own_bounds: [d[7] != 0, d[10] != 0],
        ..Default::default()
    }
}
fn question(kind: &QuestionKind) -> (ConstraintSpace, bool) {
    let (space, tag) = match kind {
        QuestionKind::Layout(s) => (*s, 0),
        QuestionKind::Measure(s) => (*s, 1),
        QuestionKind::Intrinsic(i) => (intrinsic_space(i), 2),
    };
    (space, leaf_k::la_leaf_frame_intrinsic(tag).unwrap())
}
struct LeafFrame {
    question: (ConstraintSpace, bool),
    source: Option<Source>,
}
pub(crate) fn frame(kind: &QuestionKind, source: Option<Source>) -> Box<dyn SolverFrame> {
    Box::new(LeafFrame {
        question: question(kind),
        source,
    })
}
impl SolverFrame for LeafFrame {
    fn step(&mut self, ctx: &mut StepContext<'_>, budget: &mut Budget) -> FrameStep {
        match drive(
            self.question,
            self.source.as_deref(),
            ctx,
            Epoch(0),
            None,
            budget,
        ) {
            Ok(a) => FrameStep::Finish(a),
            Err(e) => FrameStep::Refuse(e),
        }
    }
}
pub(crate) fn answer_inline(
    kind: &QuestionKind,
    source: Option<&dyn MeasureLeaf>,
    ctx: &StepContext<'_>,
    epoch: Epoch,
    memos: &mut Pages<LeafMemo>,
    budget: &mut Budget,
) -> Result<FrameAnswer, LayoutRefusal> {
    drive(question(kind), source, ctx, epoch, Some(memos), budget)
}
fn drive(
    (space, intrinsic): (ConstraintSpace, bool),
    source: Option<&dyn MeasureLeaf>,
    ctx: &StepContext<'_>,
    epoch: Epoch,
    memos: Option<&mut Pages<LeafMemo>>,
    _budget: &mut Budget,
) -> Result<FrameAnswer, LayoutRefusal> {
    let (mut w, name) = frame_input(source, &space, intrinsic, ctx, epoch, memos.as_deref());
    let d = loop {
        let d = call(&w);
        if d[0] != 2 {
            break d;
        }
        let at = 95 + usize::try_from(w[94]).unwrap() * 11;
        let known = [optional(d[2]), optional(d[3])];
        w[at..at + 11].copy_from_slice(&reply(source.unwrap().measure(known)));
        w[94] += 1;
    };
    if let Some(m) = memos {
        if d[32] != 0 {
            store(m, ctx.node, &d[12..]);
        }
    }
    #[cfg(debug_assertions)]
    {
        _budget.layout_work.cyclic_leaf_preferred += u32::try_from(d[9]).unwrap();
        _budget.layout_work.cyclic_leaf_maxima += u32::try_from(d[10]).unwrap();
    }
    match d[0] {
        1 => {
            return Ok(FrameAnswer::Intrinsic(MinMaxSizes {
                min_content: unit(d[2]),
                max_content: unit(d[3]),
            }));
        }
        3 => return Err(LayoutRefusal::Leaf(failure(d[1]))),
        4 => return Err(error(d[1]).into()),
        5 => return Err(LayoutRefusal::UnlinkedSolver(name.unwrap())),
        6 => panic!("called `Option::unwrap()` on a `None` value"),
        0 => (),
        _ => unreachable!(),
    }
    let size = LayoutSize {
        width: unit(d[2]),
        height: unit(d[3]),
    };
    let sides_at = |i: usize| LayoutSides {
        top: unit(d[i]),
        right: unit(d[i + 1]),
        bottom: unit(d[i + 2]),
        left: unit(d[i + 3]),
    };
    let scroll = if d[8] != 0 {
        ScrollContent::default().finish(
            ctx.tree.style(ctx.node),
            size,
            space.writing.reversed_physical_axes(),
        )
    } else {
        None
    };
    Ok(FrameAnswer::Layout(ctx.arena.insert(Fragment {
        node: ctx.node,
        key: ctx.key.expect("K accepted a missing fragment key"),
        size,
        overflow: LayoutRect {
            width: size.width,
            height: size.height,
            ..Default::default()
        },
        scroll,
        baselines: Baselines {
            first: optional(d[4]),
            last: optional(d[4]),
        },
        bfc_block_offset: optional(d[5]),
        exclusions_out: (d[6] != 0).then(|| ExclusionSpaceId(d[6] as u32)),
        proof: [HeightProof::Definite, HeightProof::Measured][d[7] as usize],
        padding: sides_at(24),
        border: sides_at(28),
        ..Default::default()
    })))
}
