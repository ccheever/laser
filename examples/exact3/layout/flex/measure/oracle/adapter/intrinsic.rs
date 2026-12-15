use crate::geometry::*;
use crate::item::{child_answer, unpack_question};
#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;
use flex_k as k;

pub(crate) struct Intrinsic {
    input: IntrinsicInput,
    children: BoxChildren,
    state: [u32; 117],
}
impl Intrinsic {
    pub fn new(
        node: NodeKey,
        input: IntrinsicInput,
        ctx: &StepContext<'_>,
        children: BoxChildren,
    ) -> Result<Self, UnitDiagnostic> {
        assert_eq!(ctx.node, node);
        let mut state = [0; 117];
        check(k::fx_intrinsic_new(&initial(ctx, &input), &mut state).unwrap())?;
        Ok(Self {
            input,
            children,
            state,
        })
    }
    pub fn step(
        &mut self,
        ctx: &StepContext<'_>,
        #[cfg(debug_assertions)] budget: &mut Budget,
    ) -> FrameStep {
        let pending = (self.state[8] != 0).then(|| NodeKey {
            index: self.state[9],
            generation: self.state[10],
        });
        let c = Container::read(
            self.state[66..99].try_into().unwrap(),
            ctx.tree.style(ctx.node).writing,
        );
        let child = if pending.is_none() {
            self.children.step(ctx.tree)
        } else {
            None
        };
        let data = event(ctx, &c, child, pending, self.state[5] != 0);
        let mut q = [0; 21];
        let result = k::fx_intrinsic_step(&data, &mut self.state, &mut q).unwrap();
        #[cfg(debug_assertions)]
        {
            budget.layout_work.flex_items += q[20];
        }
        match result {
            0 => FrameStep::Continue,
            11 => {
                let n = NodeKey {
                    index: q[18],
                    generation: q[19],
                };
                let mut request =
                    unpack_question(&q, n, ctx.tree.style(n), self.input.env, Some(ctx.tree));
                if let QuestionKind::Measure(space) = &mut request.kind {
                    if self.state[5] != 0 {
                        space.writing = self.input.writing;
                    }
                }
                FrameStep::Ask(request)
            }
            12 => FrameStep::Finish(FrameAnswer::Intrinsic(MinMaxSizes {
                min_content: u(q[0]),
                max_content: u(q[1]),
            })),
            13 => panic!("unexpected answer to intrinsic measurement"),
            code => check(code).unwrap_err().into(),
        }
    }
}
