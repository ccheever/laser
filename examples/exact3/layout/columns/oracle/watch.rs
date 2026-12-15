// Wrap either linked factory at the question boundary. This observer is
// independent of the K implementation and never provides solver answers.
use exact_layout::*;
use exact_layout_block::{self as block, BlockMetrics};
use exact_layout_columns as source;
use std::io::Write;
#[path = "adapter/messages.rs"]
mod messages;
#[path = "adapter/snapshot.rs"]
mod snapshot;
type U = LayoutUnit;
const ZERO: U = U::ZERO;
fn reason(tag: u32) -> LayoutRefusal {
    LayoutRefusal::UnsupportedFragmentation(messages::REASONS[(tag - 100) as usize])
}

#[derive(Default)]
struct Stream(Vec<i32>);
impl Stream {
    fn event(&mut self, tag: i32, d: &[i32]) {
        self.0.push(tag);
        self.0.push(i32::try_from(d.len()).unwrap());
        self.0.extend_from_slice(d);
    }
    fn style(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(1, d);
        Some(true)
    }
    fn admit(&mut self, _: u32, fragmented: bool) -> Option<u32> {
        self.event(2, &[fragmented as i32]);
        Some(0)
    }
    fn init(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(3, d);
        Some(true)
    }
    fn fragment(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(4, d);
        Some(true)
    }
    fn line(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(5, d);
        Some(true)
    }
    fn flow(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(6, d);
        Some(true)
    }
    fn anchor(&mut self, _: u32, d: &[i32]) -> Option<bool> {
        self.event(7, d);
        Some(true)
    }
    fn prior(&mut self, _: u32, id: u32, w: u32, h: u32) -> Option<bool> {
        self.event(8, &[id as i32, w as i32, h as i32]);
        Some(true)
    }
    fn recorded(
        &mut self,
        _: u32,
        y: u32,
        end: u32,
        first: u32,
        n: u32,
        more: bool,
        b: &[u8],
    ) -> Option<bool> {
        let mut d = vec![y as i32, end as i32, first as i32, n as i32, more as i32];
        d.extend(b.iter().map(|&v| i32::from(v)));
        self.event(9, &d);
        Some(true)
    }
}
#[derive(Default)]
struct Bridge {
    session: Stream,
    boxes: u32,
    lines: u32,
    metrics: BlockMetrics,
    content: FragmentId,
    space: ConstraintSpace,
}
struct Watch {
    inner: Box<dyn SolverFrame>,
    data: Bridge,
    spanner: bool,
    positioned: bool,
    requested: bool,
    intrinsic: bool,
    name: String,
}
pub fn register_columns(r: &mut SolverRegistry) {
    r.columns = columns_factory;
}
pub fn columns_factory(
    n: NodeKey,
    q: &QuestionKind,
) -> Result<Box<dyn SolverFrame>, LayoutRefusal> {
    let inner = source::columns_factory(n, q)?;
    let mut data = Bridge::default();
    let intrinsic = matches!(q, QuestionKind::Intrinsic(_));
    if let QuestionKind::Layout(s) | QuestionKind::Measure(s) = q {
        data.space = s.clone();
    }
    let name = std::thread::current()
        .name()
        .unwrap_or("worker")
        .to_string();
    data.session.event(
        10,
        &[
            n.index as i32,
            n.generation as i32,
            intrinsic as i32,
            matches!(q, QuestionKind::Measure(_)) as i32,
        ],
    );
    Ok(Box::new(Watch {
        inner,
        data,
        spanner: false,
        positioned: false,
        requested: false,
        intrinsic,
        name,
    }))
}
impl Drop for Watch {
    fn drop(&mut self) {
        let dir = std::env::var("LC_VECTORS").unwrap();
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(format!("{dir}/{}", self.name))
            .unwrap();
        let mut bytes = Vec::with_capacity((self.data.session.0.len() + 1) * 4);
        bytes.extend_from_slice(&(u32::try_from(self.data.session.0.len()).unwrap()).to_le_bytes());
        for v in &self.data.session.0 {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        file.write_all(&bytes).unwrap();
    }
}

fn answer(c: &StepContext<'_>, id: FragmentId, log: &mut Stream) {
    let a = c.arena;
    let f = a.get(id);
    let mut pending = vec![(id, LayoutPoint::default())];
    while let Some((id, p)) = pending.pop() {
        let g = a.get(id);
        let b = g.baselines;
        let r = g.overflow;
        log.event(
            13,
            &[
                g.node.index as i32,
                g.node.generation as i32,
                g.index as i32,
                p.x.raw(),
                p.y.raw(),
                g.size.width.raw(),
                g.size.height.raw(),
                i32::try_from(g.children.len()).unwrap(),
                r.x.raw(),
                r.y.raw(),
                r.width.raw(),
                r.height.raw(),
                b.first.is_some() as i32,
                b.first.unwrap_or_default().raw(),
                b.last.is_some() as i32,
                b.last.unwrap_or_default().raw(),
                g.padding.top.raw(),
                g.padding.bottom.raw(),
                g.border.top.raw(),
                g.border.bottom.raw(),
            ],
        );
        for i in (0..g.children.len()).rev() {
            let p = g.children.get(i).unwrap();
            pending.push((p.fragment, p.offset))
        }
    }
    if let Some(record) = a.column_record(f.node) {
        log.event(
            14,
            &[
                record.column_width.raw(),
                record.block_size.raw(),
                i32::try_from(record.columns.len()).unwrap(),
            ],
        );
        for r in &record.columns {
            let mut d = vec![
                r.start.raw(),
                r.reach.raw(),
                i32::try_from(r.pieces.len()).unwrap(),
            ];
            d.extend(
                r.next
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(|&v| v as i32),
            );
            log.event(15, &d)
        }
    }
}

impl SolverFrame for Watch {
    fn step(&mut self, c: &mut StepContext<'_>, b: &mut Budget) -> FrameStep {
        if self.positioned {
            let Some(Ok(FrameAnswer::Layout(id))) = c.child else {
                panic!("expected positioned layout reply")
            };
            let node = c.arena.get(id).node;
            let inset = c.tree.style(node).inset;
            // Keep the host loan independent of the final placement. These
            // fixtures use either static coordinates or two fixed insets.
            let (x, y, auto) = match (inset[3], inset[0]) {
                (LengthValue::Auto, LengthValue::Auto) => (0, 0, 1),
                (LengthValue::Px(_), LengthValue::Px(_)) => {
                    let sides = block::sides(inset, None, c.tree.calc_table()).unwrap();
                    (sides.left.raw(), sides.top.raw(), 0)
                }
                _ => panic!("unrecorded positioned inset pair"),
            };
            let index = self.data.project(c, id).unwrap();
            self.data.session.event(20, &[index.cast_signed(), x, y, auto]);
            self.positioned = false;
        }
        if self.spanner {
            let Some(Ok(FrameAnswer::Layout(id))) = c.child else {
                panic!()
            };
            let f = c.arena.get(id);
            let m = block::sides(
                c.tree.style(f.node).margin,
                self.data.metrics.inner(0),
                c.tree.calc_table(),
            )
            .unwrap();
            let index = self.data.project(c, id).unwrap();
            self.data.session.event(
                19,
                &[
                    index as i32,
                    m.left.raw(),
                    m.top.raw(),
                    m.right.raw(),
                    m.bottom.raw(),
                ],
            );
            self.spanner = false;
        }
        if self.requested {
            if let Some(Ok(FrameAnswer::Layout(id))) = c.child {
                self.data.content = id;
                self.data.snapshot(c).unwrap();
                self.requested = false;
            }
        }
        let before = *b;
        let reply = c.child;
        let step = self.inner.step(c, b);
        let mut code = 0;
        match &step {
            FrameStep::Continue => (),
            FrameStep::Ask(q) => {
                code = 1;
                if let QuestionKind::Layout(space) | QuestionKind::Measure(space) = &q.kind {
                    self.spanner =
                        q.node != c.node && c.tree.style(q.node).column_style().spans_all;
                    self.positioned = q.node != c.node && !self.spanner
                        && block::positioned(c.tree.style(q.node));
                    if space.fragmentainer.is_some()
                        && q.node == c.node
                        && q.solver == Solver::Block
                    {
                        self.requested = true;
                        self.data.admit(c).unwrap();
                        let s = c.tree.style(c.node);
                        let table = c.tree.calc_table();
                        let m = BlockMetrics::new(s, &self.data.space, table).unwrap();
                        let w = m.inner(0).unwrap();
                        let cols = s.column_style();
                        let n = cols.count.unwrap().get() as i64;
                        let Available::Definite(assigned) = space.available[0] else {
                            panic!()
                        };
                        // The integration fixtures use pixel, normal and pure
                        // authored percentage gaps. Record both unrounded terms.
                        let term = match cols.gap {
                            LengthValue::Auto => CalcExpression {
                                px: c.tree.text_style(c.node).font.size.into(),
                                ..Default::default()
                            },
                            LengthValue::Px(px) => CalcExpression {
                                px: px.into(),
                                ..Default::default()
                            },
                            LengthValue::AuthoredPercent(p) => CalcExpression {
                                percent: p,
                                ..Default::default()
                            },
                            LengthValue::Calc(id) => *table.get(id),
                            _ => unreachable!(),
                        };
                        let mut gaps = Vec::new();
                        for count in [1, n - 1, n] {
                            let (whole, part) = term.percent.sum_against(w, count);
                            let amount = whole as i64 + (term.px * 64.0 * count as f64) as i64;
                            gaps.push(amount);
                            self.data.session.event(
                                16,
                                &[
                                    w.raw(),
                                    i32::try_from(count).unwrap(),
                                    term.px.to_bits() as i32,
                                    (term.px.to_bits() >> 32) as i32,
                                    whole as i32,
                                    part.to_bits() as i32,
                                    (part.to_bits() >> 32) as i32,
                                    amount as i32,
                                ],
                            );
                        }
                        self.data.metrics = m;
                        self.data
                            .initialize(
                                c,
                                [
                                    assigned.raw() as u64,
                                    u64::try_from(n).unwrap(),
                                    ((i64::from(w.raw()) - gaps[1]).max(0) + gaps[2]) as u64,
                                ],
                            )
                            .unwrap();
                    }
                }
                self.data.session.event(
                    17,
                    &[
                        q.node.index as i32,
                        q.node.generation as i32,
                        q.solver as i32,
                        matches!(q.kind, QuestionKind::Intrinsic(_)) as i32,
                    ],
                );
            }
            FrameStep::Finish(FrameAnswer::Layout(_)) => code = 2,
            FrameStep::Finish(FrameAnswer::Intrinsic(v)) => {
                code = 3;
                let Some(Ok(FrameAnswer::Intrinsic(input))) = reply else {
                    panic!()
                };
                self.data.session.event(
                    18,
                    &[
                        input.min_content.raw(),
                        input.max_content.raw(),
                        v.min_content.raw(),
                        v.max_content.raw(),
                        c.tree.style(c.node).column_style().count.unwrap().get() as i32,
                    ],
                );
            }
            FrameStep::Refuse(LayoutRefusal::UnsupportedFragmentation(s)) => {
                code = 100 + messages::REASONS.iter().position(|v| v == s).unwrap() as i32
            }
            _ => panic!("unexpected frame response"),
        }
        let x = b.layout_work;
        let y = before.layout_work;
        self.data.session.event(
            11,
            &[
                code,
                before.remaining as i32,
                b.remaining as i32,
                before.spent as i32,
                b.spent as i32,
                (x.column_answers - y.column_answers) as i32,
                (x.column_placements - y.column_placements) as i32,
                (x.column_retained - y.column_retained) as i32,
                (x.column_overflow_tracks - y.column_overflow_tracks) as i32,
                (x.column_static_probes - y.column_static_probes) as i32,
                (x.column_static_anchors - y.column_static_anchors) as i32,
                (x.column_position_probes - y.column_position_probes) as i32,
                (x.column_position_pieces - y.column_position_pieces) as i32,
                self.intrinsic as i32,
            ],
        );
        if let FrameStep::Finish(FrameAnswer::Layout(id)) = step {
            answer(c, id, &mut self.data.session)
        }
        step
    }
}
