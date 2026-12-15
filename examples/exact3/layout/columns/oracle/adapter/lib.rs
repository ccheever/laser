// Service bridge. Only the tests at the end come from columns/src.
use exact_layout::*;
use exact_layout_block::{
    self as block, BlockMetrics,
    positioned::{PositionedBox, PositionedStep},
};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("COLUMNS_BINDINGS"));
}
use k::host::Session;
mod graph;
mod messages;
mod snapshot;
type U = LayoutUnit;
const ZERO: U = U::ZERO;
fn reason(tag: u32) -> LayoutRefusal {
    LayoutRefusal::UnsupportedFragmentation(messages::REASONS[(tag - 100) as usize])
}

fn protocol(code: u32) {
    match code {
        0 => (),
        900 => panic!("expected the content's intrinsic sizes"),
        901 => unreachable!(),
        902 | 905 => panic!("called `Option::unwrap()` on a `None` value"),
        903 => panic!("a column record dropped before the layout that reads it is finished"),
        904 => panic!("column ordinal overflow"),
        906 => panic!("attempt to add with overflow"),
        _ => unreachable!(),
    }
}
fn check_reply(c: &StepContext<'_>, action: u32, valid: bool) {
    let reply = match c.child {
        Some(Ok(FrameAnswer::Intrinsic(_))) => 1,
        Some(Ok(FrameAnswer::Layout(_))) => 2,
        Some(Err(_)) => 3,
        _ => 0,
    };
    protocol(k::lc_host_check(action, reply, valid).unwrap())
}

struct Gap(CalcExpression, U);
impl Gap {
    fn new(
        value: LengthValue,
        font: f32,
        inline: U,
        calc: &CalcTable,
    ) -> Result<Self, LayoutRefusal> {
        let mut term = CalcExpression::default();
        let kind = match value {
            LengthValue::Auto => 0,
            LengthValue::Px(px) => {
                term.px = px.into();
                1
            }
            LengthValue::Percent(v) => {
                term.fraction = v.into();
                2
            }
            LengthValue::AuthoredPercent(v) => {
                term.percent = v;
                3
            }
            LengthValue::Calc(id) => {
                term = *calc.get(id);
                4
            }
            LengthValue::Keyword(_) => 5,
        };
        match k::lc_gap_source(kind, term.fraction).unwrap() {
            0 => (),
            1 => term.px = font.into(),
            2 => {
                let LengthValue::Keyword(k) = value else {
                    unreachable!()
                };
                return Err(LayoutRefusal::UnlinkedSolver(k.name()));
            }
            3 => {
                term = CalcExpression {
                    px: resolve_length(value, Some(inline), calc)?.map_or(f64::NAN, U::to_f64),
                    ..Default::default()
                }
            }
            _ => unreachable!(),
        }
        match k::lc_gap(term.at(inline)).unwrap() {
            0 => Ok(Self(term, inline)),
            1 => Ok(Self(Default::default(), inline)),
            _ => Err(LayoutRefusal::InvalidLength(UnitDiagnostic::NanInput)),
        }
    }
    fn sum(&self, count: i64) -> i64 {
        let (whole, part) = self.0.percent.sum_against(self.1, count);
        k::lc_gap_sum(
            self.0.px,
            self.0.fraction,
            self.1.raw(),
            count,
            (whole >> 64) as i64,
            whole as u64,
            part,
        )
        .unwrap()
        .into()
    }
    fn units(&self, count: i64) -> Result<i32, LayoutRefusal> {
        i32::try_from(self.sum(count)).map_err(|_| LayoutRefusal::UnsupportedSpace)
    }
}
pub fn register_columns(r: &mut SolverRegistry) {
    match k::lc_register_columns().unwrap() {
        5 => r.columns = columns_factory,
        _ => unreachable!(),
    }
}
pub fn columns_factory(
    _: NodeKey,
    q: &QuestionKind,
) -> Result<Box<dyn SolverFrame>, LayoutRefusal> {
    factory(q, false)
}
pub fn fitted_button(_: NodeKey, q: &QuestionKind) -> Result<Box<dyn SolverFrame>, LayoutRefusal> {
    factory(q, true)
}
fn factory(q: &QuestionKind, button: bool) -> Result<Box<dyn SolverFrame>, LayoutRefusal> {
    let (tag, s) = match q {
        QuestionKind::Layout(s) => (0, s),
        QuestionKind::Measure(s) => (1, s),
        QuestionKind::Intrinsic(i) => {
            assert_eq!(k::lc_columns_factory(2).unwrap(), 2);
            return Ok(Box::new(Probe(*i, [0; 4])));
        }
    };
    let phase = if button {
        k::lc_fitted_button(
            tag,
            s.fixed[0].is_some(),
            matches!(s.available[0], Available::Definite(_)),
        )
        .unwrap()
    } else {
        k::lc_columns_factory(tag).unwrap()
    };
    let mut session = Session::new(1).unwrap();
    session.create(0).unwrap();
    session.begin(0, phase).unwrap();
    Ok(Box::new(Bridge {
        session,
        space: s.clone(),
        measure: tag == 1,
        metrics: Default::default(),
        width: ZERO,
        arena: None,
        content: FragmentId(0),
        position: None,
        boxes: 0,
        lines: 0,
    }))
}

struct Probe(IntrinsicInput, [u32; 4]);
impl SolverFrame for Probe {
    fn step(&mut self, c: &mut StepContext<'_>, b: &mut Budget) -> FrameStep {
        let nodes = c.tree.children(c.node);
        let n = match snapshot::count(nodes.len()) {
            Ok(n) => n,
            Err(e) => return FrameStep::Refuse(e),
        };
        let i = self.0;
        loop {
            let flags = k::lc_inspect(&self.1, n, b.remaining)
                .unwrap()
                .then(|| nodes[self.1[0] as usize])
                .as_ref()
                .map_or(0, |&node| {
                    let s = c.tree.style(node);
                    s.column_style().spans_all as u32
                        | ((block::positioned(s) as u32) << 1)
                        | (((s.float != FloatSide::None) as u32) << 2)
                        | (((matches!(s.display, Display::Block | Display::Flex | Display::Grid))
                            as u32)
                            << 3)
                });
            self.1[2] = b.remaining;
            self.1[3] = b.spent;
            let response = k::lc_intrinsic_step(&mut self.1, n, flags).unwrap();
            b.remaining = self.1[2];
            b.spent = self.1[3];
            match response {
                0 if b.remaining != 0 => continue,
                0 => return FrameStep::Continue,
                1 => {
                    let mask = k::lc_intrinsic_request().unwrap();
                    return FrameStep::Ask(Question {
                        node: c.node,
                        solver: Solver::Block,
                        kind: QuestionKind::Intrinsic(IntrinsicInput {
                            ignore_preferred_inline_size: mask & 1 != 0,
                            ignore_inline_bounds: mask & 2 != 0,
                            ..i
                        }),
                    });
                }
                2 => return FrameStep::Refuse(reason(138)),
                _ => break,
            }
        }
        check_reply(c, 20, true);
        match c.child.take() {
            Some(Ok(FrameAnswer::Intrinsic(answer))) => match self.finish(c, answer) {
                Ok(s) => FrameStep::Finish(FrameAnswer::Intrinsic(s)),
                Err(e) => FrameStep::Refuse(e),
            },
            Some(Err(e)) => FrameStep::Refuse(e),
            _ => unreachable!(),
        }
    }
}
impl Probe {
    fn finish(
        &self,
        c: &StepContext<'_>,
        answer: MinMaxSizes,
    ) -> Result<MinMaxSizes, LayoutRefusal> {
        let i = self.0;
        let space = ConstraintSpace {
            writing: i.writing,
            env: i.env,
            percent_basis: i.percent_basis,
            fixed: [None, i.definite_block.map(|v| (v, Definite(true)))],
            ignore_own_size: [i.ignore_preferred_inline_size, false],
            ignore_own_bounds: [i.ignore_inline_bounds, false],
            ..Default::default()
        };
        let style = c.tree.style(c.node);
        let calc = c.tree.calc_table();
        let m = BlockMetrics::new(style, &space, calc)?;
        let cols = style.column_style();
        let n = k::lc_intrinsic_count(cols.count.map_or(0, |v| u32::from(v.get()))).unwrap();
        let gaps = Gap::new(cols.gap, c.tree.text_style(c.node).font.size, ZERO, calc)?
            .units(i64::from(n) - 1)?;
        let mut d = [0; 2];
        if !k::lc_intrinsic_finish(
            answer.min_content.raw(),
            answer.max_content.raw(),
            m.edges[0].raw(),
            m.min[0].raw(),
            m.clamp(0, U::MAX).raw(),
            m.size[0].unwrap_or_default().raw(),
            m.size[0].is_some(),
            m.grows[0],
            cols.width.unwrap_or_default().raw(),
            cols.width.is_some(),
            n,
            gaps,
            &mut d,
        )
        .unwrap()
        {
            return Err(LayoutRefusal::UnsupportedSpace);
        }
        Ok(MinMaxSizes {
            min_content: U::from_raw(d[0]),
            max_content: U::from_raw(d[1]),
        })
    }
}
struct Bridge {
    session: Session,
    space: ConstraintSpace,
    measure: bool,
    metrics: BlockMetrics,
    width: U,
    arena: Option<FragmentArena>,
    content: FragmentId,
    position: Option<PositionedBox>,
    boxes: u32,
    lines: u32,
}
impl Drop for Bridge {
    fn drop(&mut self) {
        if let Some(a) = &self.arena {
            for i in 0..u32::MAX {
                let id = self.session.cancel(0, i).unwrap();
                if id == u32::MAX {
                    break;
                }
                a.release(FragmentId(id))
            }
        }
    }
}
impl SolverFrame for Bridge {
    fn step(&mut self, c: &mut StepContext<'_>, b: &mut Budget) -> FrameStep {
        let mut credit = [b.remaining, b.spent];
        if !k::lc_charge(&mut credit).unwrap() {
            return FrameStep::Continue;
        }
        [b.remaining, b.spent] = credit;
        self.advance(c, b).unwrap_or_else(FrameStep::Refuse)
    }
}
impl Bridge {
    fn ask(&self, node: NodeKey, solver: Solver, space: ConstraintSpace) -> FrameStep {
        FrameStep::Ask(Question {
            node,
            solver,
            kind: if self.measure {
                QuestionKind::Measure(space)
            } else {
                QuestionKind::Layout(space)
            },
        })
    }
    fn start(&mut self, c: &StepContext<'_>) -> Result<FrameStep, LayoutRefusal> {
        let s = c.tree.style(c.node);
        let calc = c.tree.calc_table();
        let cols = s.column_style();
        self.admit(c)?;
        let m = BlockMetrics::new(s, &self.space, calc)?;
        let w = m.inner(0);
        let tag = k::lc_content_width(w.is_some()).unwrap();
        if tag != 0 {
            return Err(reason(tag));
        }
        let w = w.unwrap();
        let gap = Gap::new(cols.gap, c.tree.text_style(c.node).font.size, w, calc)?;
        let count = k::lc_count(
            w.raw(),
            gap.units(1)?,
            cols.width.unwrap_or_default().raw(),
            cols.width.is_some(),
            cols.count.map_or(0, |c| c.get().into()),
        )
        .unwrap();
        if count == 0 {
            return Err(LayoutRefusal::UnsupportedSpace);
        }
        let mut tracks = [0; 3];
        let n = i64::from(count);
        if !k::lc_tracks(w.raw(), gap.units(n - 1)?, gap.units(n)?, count, &mut tracks).unwrap() {
            return Err(LayoutRefusal::UnsupportedSpace);
        }
        self.width =
            U::from_raw(i32::try_from(tracks[0]).map_err(|_| LayoutRefusal::UnsupportedSpace)?);
        self.metrics = m;
        self.initialize(c, tracks)?;
        let basis = self.metrics.inner(1);
        let use_basis = k::lc_content_basis(self.metrics.definite[1], basis.is_some()).unwrap();
        let space = ConstraintSpace {
            available: [Available::Definite(self.width), Available::MaxContent],
            percent_basis: [Some(self.width), basis.filter(|_| use_basis)],
            fragmentainer: Some(Fragmentainer {
                available_block: U::MAX,
                break_rules: BreakRules::COLUMN_CONTENT,
            }),
            writing: self.space.writing,
            env: self.space.env,
            ..Default::default()
        };
        Ok(self.ask(c.node, Solver::Block, space))
    }

    fn advance(&mut self, c: &StepContext<'_>, b: &mut Budget) -> Result<FrameStep, LayoutRefusal> {
        let mut reply = [0; 5];
        let action = self
            .session
            .request(0, matches!(c.child, Some(Ok(FrameAnswer::Intrinsic(_)))))
            .unwrap();
        check_reply(
            c,
            action,
            matches!(self.space.available[0], Available::Definite(_)),
        );
        match action {
            2 => {
                let Some(Ok(FrameAnswer::Intrinsic(v))) = c.child else {
                    unreachable!()
                };
                let Available::Definite(w) = self.space.available[0] else {
                    unreachable!()
                };
                self.space.fixed[0] = Some((
                    U::from_raw(
                        k::lc_fit(w.raw(), v.min_content.raw(), v.max_content.raw()).unwrap(),
                    ),
                    Definite(true),
                ));
                return Ok(FrameStep::Continue);
            }
            0 => {
                let i = IntrinsicInput {
                    writing: self.space.writing,
                    env: self.space.env,
                    epoch: c.tree.epoch(c.node),
                    percent_basis: self.space.percent_basis,
                    definite_block: self.space.fixed[1].and_then(|(v, d)| d.0.then_some(v)),
                    ..Default::default()
                };
                return Ok(FrameStep::Ask(Question {
                    solver: Solver::Columns,
                    node: c.node,
                    kind: QuestionKind::Intrinsic(i),
                }));
            }
            1 => return self.start(c),
            3 => {
                let Some(Ok(FrameAnswer::Layout(id))) = c.child else {
                    unreachable!()
                };
                self.content = id;
                self.arena = Some(c.arena.clone());
                self.snapshot(c)?;
                c.arena.retain(id);
            }
            15 => {
                let Some(Ok(FrameAnswer::Layout(id))) = c.child else {
                    unreachable!()
                };
                let f = c.arena.get(id);
                let m = block::sides(
                    c.tree.style(f.node).margin,
                    self.metrics.inner(0),
                    c.tree.calc_table(),
                )?;
                reply = [
                    self.project(c, id)?.cast_signed(),
                    m.left.raw(),
                    m.top.raw(),
                    m.right.raw(),
                    m.bottom.raw(),
                ];
            }
            17 => {
                let mut d = [0];
                if self.session.retire(0, &mut d).unwrap() {
                    return Ok(FrameStep::Finish(FrameAnswer::Layout(FragmentId(d[0]))));
                }
                c.arena.release(FragmentId(d[0]));
                return Ok(FrameStep::Continue);
            }
            _ => (),
        }
        loop {
            if let Some(position) = &mut self.position {
                match position.step(c) {
                    PositionedStep::Ask(q) => return Ok(FrameStep::Ask(q)),
                    PositionedStep::Place(id, offset) => {
                        self.position = None;
                        reply = [
                            self.project(c, id)?.cast_signed(),
                            offset.x.raw(),
                            offset.y.raw(),
                            0,
                            0,
                        ];
                    }
                }
            }
            let mut d = [0; 24];
            let code = self.session.advance(0, &reply, &mut d).unwrap();
            self.materialize(c, b, &d);
            match code {
                0 => return Ok(FrameStep::Continue),
                1 => {
                    let p = *c
                        .arena
                        .get(self.content)
                        .children
                        .get(d[12] as usize)
                        .unwrap();
                    let node = c.arena.get(p.fragment).node;
                    let s = c.tree.style(node);
                    let w = self.metrics.inner(0).unwrap();
                    return Ok(self.ask(
                        node,
                        block::solver(s),
                        ConstraintSpace {
                            available: [Available::Definite(w), Available::MaxContent],
                            percent_basis: [Some(w), None],
                            new_formatting_context: true,
                            writing: s.writing,
                            env: self.space.env,
                            ..Default::default()
                        },
                    ));
                }
                2 => {
                    self.publish(c, &d)?;
                    return Ok(FrameStep::Continue);
                }
                3 => {
                    let e = self.entry(c, d[13] as u32 - 1).0;
                    let s = c.tree.style(c.node);
                    let inset = s.padding_edge_inset();
                    let rect = LayoutRect {
                        x: inset.left,
                        y: inset.top,
                        width: self.metrics.used(0, ZERO) - inset.left - inset.right,
                        height: U::from_raw(d[10]) - inset.top - inset.bottom,
                    };
                    let cb = PositioningContainer {
                        padding_box: rect,
                        writing: s.writing,
                    };
                    let solver = block::solver(c.tree.style(e.node));
                    self.position =
                        Some(PositionedBox::new(e, solver, cb, self.space.env, c.tree)?);
                }
                900..=906 => {
                    protocol(code);
                    unreachable!()
                }
                999 => return Err(LayoutRefusal::UnsupportedSpace),
                tag => return Err(reason(tag)),
            }
        }
    }
}
