# Resumable intrinsic sizing

Run `./check.sh` here for differential and linked checks. Use
`./check.sh mutate` to sample both K files and `./check.sh bench` for
the [paired measurements](research.md).

| Rust in src/intrinsic.rs | K implementation |
|---|---|
| Intrinsic::new | fx_intrinsic_new builds the initial space, resolves the container and initializes the sums. |
| accumulate | fx_intrinsic_accumulate and fx_intrinsic_outer compute both contributions, retaining each original basis before resolving keywords. |
| step | fx_intrinsic_step consumes one event. fx_intrinsic_visit skips or asks about a child. fx_intrinsic_end decides whether a column needs measurement. fx_intrinsic_bounds resolves the final pair. |

The caller owns a 117-word frame. It is the packed projection of
FxIntrinsic with its item, metrics and input stored inline. K owns every
edit. Words 0 through 3 hold the two wide sums, 4 through 7 hold the count
and flags, 8 through 65 hold the pending child, 66 through 98 hold the
container and the rest hold the original question. On a failed new, throw
away the unpublished frame. On cancellation release the caller's API
cursor and the frame. The frame has no outstanding loans or child holds.

The outer driver charges one credit per call. The API lends the next
BoxChildren result, retaining its choice of ordinary or measured text
children. When K has a pending item the driver supplies the answer for
that node in place of advancing the cursor. The adapter projects raw
styles and the borrowed fragment dimensions. K returns the visit charge
for the debug counter and either continue (0), ask (11), finish (12), a
length diagnostic or an invalid resume (13). The generated question
borrows the environment and writing context. The API owns child answers.

We observe the original calls and separately submit layout-only trees to
the stock intrinsic solver with controlled child answers. These extra
requests never reach a job. Each row records one transition, including
input state and pending generation, request or answer, charge and new
state. Duplicate calls share one row. Both release and debug observers
run so the fixed-container visit test contributes inputs. The linked
tests retain their original jobs, scheduling and answers.

The observer emits integer tags and units. Any floating inputs (including
signed zeros and NaN payloads) retain their exact bits. No arithmetic
NaN result is part of the frame projection. Compare such results by
class if the API adds them. The group adds 142 lines of Rust adapter,
486 of observer and timing Rust and 234 of Python and K replay support.
Shared helpers and generated bindings are excluded.
