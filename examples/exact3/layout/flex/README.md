# Experimental Exact3 flex layout

The [plan](PLAN.md) fixes the interfaces and sole writer of each source file.
[Coverage](coverage.csv) records implemented behavior. The table below specifies
the target API, including unfinished calls. Paths are relative to layout/flex.

| Public Rust surface | K counterpart | Owner |
|---|---|---|
| geometry::cross_alignment re-export | fx_cross_alignment(LaBoxStyle, LaBoxStyle, u32) → FxAlignment {alignment, stretch} | Geometry borrows both styles. Caller owns the answer. |
| FastPathExitReason {node, property}, Copy, Clone, Debug, PartialEq, Eq | FxExit {node, property, diagnostic}, field copy/equality, fx_property_text | Fast returns node generation and static property ID. Text belongs to K constant storage. |
| diagnose_fast_path_exit(tree, node, space) | fx_diagnose_fast_path_exit → FxExit | Fast owns admission and bases. It borrows the tree and returns diagnostic or optional reason. |
| FlexFrame | FxFrame | Job owns a generation-checked frame slot. The frame owns its state, scratch and optional resume draft. |
| flex_factory(node, kind) | fx_flex_factory → FxFrame | Frame initializes fast dispatch and ordinary children. |
| measured_flex_factory | fx_measured_flex_factory | Frame uses measured text children. |
| row_factory | fx_row_factory | Frame disables saved children and resume. |
| measured_row_factory | fx_measured_row_factory | Frame combines measured text and whole layout. |
| general_flex_factory | fx_general_flex_factory | Frame disables fast dispatch. |
| register_flex | fx_register_flex(edit registry) | Registry owns the default flex selector. |
| SolverFrame::prepare_for_pool, recycle | fx_prepare_for_pool, fx_recycle | Frame retires drafts and retains bounded empty scratch. |
| SolverFrame::finished_children, resume | fx_finished_children, fx_resume | API owns saved children. Frame owns its private placement draft. |
| SolverFrame::allows_cold_inline_dispatch, try_answer_cold_inline | fx_allows_cold_inline_dispatch, fx_try_answer_cold_inline | Simple owns speculative child holds and restores observations on decline. |
| SolverFrame::step | fx_step(edit frame, edit ctx, edit budget) → LaStepResult | Active driver charges the job and transfers one completed answer. |
| examples/share_edges.rs TABLE, differing, moved | fx_edges_table, fx_edges_differing, fx_edges_moved | Example owns input bytes and edited row. |

The private no_std prelude re-exports alloc conveniences inside Rust only.
The solver exports no other public module. Job and graph publication stay
with layout/api. See PLAN.md for retirement, cancellation and trap rules.
No shipping Rust replacement is authorized by these experiments.

## Running the lead checks

After sourcing the lane environment, run `./check.sh` and `./check.sh bench`
from this directory. Build and observation copies go to scratch. K owns all packing decisions, including logical reflection, direction-sensitive
rounding, baseline fallback, overflow alignment and static positioning.
The adapter translates Rust enum tags and checks indices. Other files remain
in Rust. The oracle and measurement scaffolding contains 610 lines plus
75 adapter lines. Generated bindings are build output.
