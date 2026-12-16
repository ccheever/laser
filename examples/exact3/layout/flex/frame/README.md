# Flex job frames and the share example

The public Rust types implement the layout API. The integration keeps
trait objects, borrowed trees and payload handles in the API. K holds
the live [frame header](../shared.lsrk) and decides which payload is
live, whether scratch or a saved placement can move, and when a call
finishes. A returned request is consumed before the next transition.
The ABI shim cannot use a saved draft twice. No pointer into a Rust
object crosses a call. On the first layout or intrinsic question,
[fx_children_open](../shared/factory.lsrk) matches the stored tag
and invokes the appropriate layout API constructor. The adapter
converts the returned walk to the API cursor for this question.

| Rust item | K in [state.lsrk](state.lsrk) | Transfer |
| --- | --- | --- |
| FlexFrame, new | FxFrame, fx_f_open | Return one question with an empty scratch slot. Registry owns the handle. |
| flex_factory, measured_flex_factory | fx_f_open 0, 1 | Allow cold dispatch. Select ordinary or measured children. |
| row_factory, measured_row_factory | fx_f_open 2, 3 | Set whole mode. The API presents the smaller Whole vtable. |
| general_flex_factory | fx_f_open 4 | Disable cold dispatch. |
| register_flex | fx_f_run 0 with selector 5 | Publish the default callback to the registry. |
| prepare_for_pool, recycle | fx_f_run 1, 2 and fx_f_commit | Move or release scratch, drop the draft and enter pool or initial state. |
| finished_children, resume | fx_f_run 3, 4 and fx_f_commit | Keep independent layout children or request the saved draft for a layout question. |
| allows_cold_inline_dispatch, try_answer_cold_inline | fx_f_run 5, [simple](../simple/README.md) | Check enablement before calling the synchronous solver. |
| init_state, check_nested_scroll_break | fx_f_run 6, 9 and fx_f_commit | Inspect a projected tree when necessary. Refuse unsupported fragmentation before transferring scratch. |
| step, step_intrinsic | fx_f_run 7, 8 | Charge initialization once. Stop on an answer, exhausted budget or 64 steps. |
| Whole | FxFrame.whole | The forwarding methods call the same K operations. It has no keep or resume callback. |
| cross_alignment, diagnose_fast_path_exit, FastPathExitReason | [geometry](../core/style.lsrk), [fast](../fast/README.md) | Re-exports only. |

[edges.lsrk](edges.lsrk) stores the original table as K bytes.
The Rust constant remains available to the unmodified tests. The
example obtains a fresh copy from fx_edges_table and checks every byte.
fx_edges_read consumes one header or child at a time. The returned
status requests another child, a factory call, normal completion or
failure. The adapter packs BoxStyle and reads the requested fragment
dimensions. fx_edges_differing selects the next factory and updates
the mismatch count. fx_edges_moved increments the first line's last
measurement. fx_edges_accept checks both counts.

The Rust example accepts a str. The ABI also rejects malformed UTF-8
within a field, including ignored suffixes. An invalid field requests
the example's panic. Its diagnostic is private. Progress uses byte
offsets within a K slice. No number of rows or children is assumed.
Only test projections have bounded buffer sizes.

Run `./frame/check.sh` from the flex directory with the same environment
as the [root check](../README.md). The check rebuilds both targets,
compares generated fields with Rust, harvests fresh observations from
scratch, compares the committed vectors, and runs all three native
arms and Wasm. The linked run covers the shipping flex suite including
the Bun Wasm example and the block dependent. `./frame/check.sh mutate`
uses the committed answers. `./frame/check.sh bench` prints paired
process times and peak resident sizes. See [the study](research.md).

The API job can reject an unsupported writing mode before any
frame is created. fx_f_unsupported calls the unchanged API predicate
there. fx_f_take_resume moves a saved draft out before a constructor
can refuse it. The [sample audit](oracle/kmutate.tsv) is separate from
the explicit faults built by the gate. See [equivalences](mutation-survivors.tsv).

Use `./frame/check.sh profile` to count generated ABI calls in an
untimed example. `./frame/check.sh tune` reruns the three workloads
with a fifth arm that forces inlining of the three busiest forwarding
functions. Neither experiment alters the linked correctness checks.
