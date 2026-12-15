use crate::geometry::*;
#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;
use flex_k as k;

fn result(op: u32, d: &Input) -> Reply {
    let mut q = [0; 16];
    k::fx_resume_step(op, d, &mut q).unwrap();
    q
}
pub(crate) fn column(c: &Container, s: &BoxStyle) -> bool {
    result(0, &column_request(c, s))[0] != 0
}
pub(crate) fn item(s: &BoxStyle, parent: &BoxStyle) -> bool {
    result(1, &item_request(s, parent))[0] != 0
}
pub(crate) fn contained(f: &Fragment, s: &BoxStyle, x: U, c: &Container) -> bool {
    result(2, &overflow_request(f, s, x, c))[0] != 0
}
pub(crate) trait Resuming {
    fn check(
        &mut self,
        ctx: &StepContext<'_>,
        c: &Container,
        solve: &mut crate::layout::SourceOrder,
    ) -> Option<bool>;
    fn place(&mut self, ctx: &StepContext<'_>, c: &Container, solved: &ChildList) -> Option<bool>;
    fn finish(
        self: Box<Self>,
        ctx: &StepContext<'_>,
        c: &Container,
    ) -> Option<(ChildList, U, Baselines)>;
}
pub(crate) struct Resume {
    list: ChildList,
    rows: Vec<Option<PlacedChild>>,
    state: [u32; 7],
}
impl Resume {
    pub fn new(ctx: ChildResume<'_>, space: &ConstraintSpace) -> Option<Self> {
        let p = ctx.tree.style(ctx.node);
        let c = Container::new(p, space, ctx.tree.calc_table()).ok()?;
        if !column(&c, p) {
            return None;
        }
        let r = result(3, &start_request(&ctx, &c));
        if r[0] == 0 {
            return None;
        }
        Some(Self {
            list: ctx.children,
            rows: vec![],
            state: r[1..8].try_into().unwrap(),
        })
    }
}
impl Resuming for Resume {
    fn check(
        &mut self,
        ctx: &StepContext<'_>,
        c: &Container,
        solve: &mut SourceOrder,
    ) -> Option<bool> {
        let i = k::fx_resume_index(&self.state).unwrap();
        let (d, prev) = check_request(ctx, c, &self.state, i as usize);
        let r = result(4, &d);
        self.state.copy_from_slice(&r[1..8]);
        match r[0] {
            0 => return None,
            2 => return Some(true),
            1 => (),
            _ => unreachable!(),
        }
        match r[8] {
            1 => self.rows.push(Some(PlacedChild {
                offset: LayoutPoint {
                    x: u(r[9]),
                    y: ZERO,
                },
                fragment: prev.unwrap(),
            })),
            2 => {
                solve.push_back(
                    NodeKey {
                        index: r[11],
                        generation: r[12],
                    },
                    r[10] as usize,
                );
                self.rows.push(None);
            }
            _ => unreachable!(),
        }
        assert_eq!(self.rows.len(), self.state[2] as usize);
        Some(false)
    }
    fn place(&mut self, ctx: &StepContext<'_>, c: &Container, solved: &ChildList) -> Option<bool> {
        let (d, choices) = place_request(ctx, c, &self.state, &self.list, &self.rows, solved);
        let r = result(5, &d);
        let i = self.state[3] as usize;
        self.state.copy_from_slice(&r[1..8]);
        match r[0] {
            0 => return None,
            2 => return Some(true),
            1 => (),
            _ => unreachable!(),
        }
        let fragment = choices[r[8] as usize - 1].unwrap().fragment;
        let p = PlacedChild {
            fragment,
            offset: LayoutPoint {
                x: u(r[9]),
                y: u(r[10]),
            },
        };
        match r[11] {
            0 => self.list.replace(ctx.arena, i, p),
            1 => self.list.extend([(ctx.arena, p)]),
            _ => unreachable!(),
        }
        Some(false)
    }
    fn finish(
        self: Box<Self>,
        ctx: &StepContext<'_>,
        c: &Container,
    ) -> Option<(ChildList, U, Baselines)> {
        let r = result(6, &finish_request(ctx, c, &self.list));
        if r[0] == 0 {
            return None;
        }
        Some((
            self.list,
            u(r[1]),
            Baselines {
                first: (r[4] & 1 != 0).then(|| u(r[2])),
                last: (r[4] & 2 != 0).then(|| u(r[3])),
            },
        ))
    }
}
