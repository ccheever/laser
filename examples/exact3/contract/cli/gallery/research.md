# Gallery and preview port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

## Interface and baseline

[observed] The [assignment](../PLAN.md#dependency-order) puts the
driver before this group. Its ledger currently supplies no running
compiler. The active evidence gates are in [PORTING](../../../PORTING.md#proving-a-port).
Use u32 offsets in portable loans per LLP 0041.004, separate u64 totals
and explicit publication. The [measurement plan](README.md#measurement-plan)
covers one eager owned result. The allocator counters include Rust
packing, growth and copies. They count cumulative requested bytes,
not peak RSS. K uses caller loans without heap allocation in cells.

[observed] The lane excludes independent reviewers, agents and remote
commands. Astra 6.3, Fable and Neon seats remain open. This is an author
assessment only. Keep shipping Rust until integrated parity is resolved.

## Cells

[observed] The shipped Rust function and the adapter returned the same
ordered pairs on [30 inputs](oracle/cells.tsv). A duplicate name varies
every occurrence, even when the defaults differ. A repeated value still
produces a row. An empty input produces one empty row. A one-word short
loan is rejected before publication. A malformed row fails separately.

[observed] In [11 alternating pairs](oracle/bench.txt) of 2,000 owned
results, median adapter time was 37.61% above optimized Rust. The second
and tenth ordered differences were +24.04% and +57.02%, a descriptive
range on this shared machine. The repeat control ranged from -23.71%
to +14.87%. Rust requested 1,389 bytes and K with transport requested
1,955 bytes, both in 43 allocation calls. These timings include allocator
instrumentation and exclude loading and compiling an app.

[inferred] The adapter interns strings, grows a word loan and reconstructs
owned Rust strings. A caller already using IDs should be measured separately
during integration. The explicit cursor makes the size check visible,
though Lean retains checks on the second traversal. No syntax change
is justified by this example. Keep Rust.

The first sweep failed with `audit_cells`. It rejected 38/40 edits.
Changing the overflow guard to >= or deleting it survived. Factoring
the extent check lets a replay distinguish the last representable word
and the next without allocating a 16 GiB destination.

## Inert view and preview options

[observed] The K view pass consumes preorder rows with exclusive ends.
It skips shadowed subtrees, follows forwarded values with a deduplicated
work queue and uses separate comparisons for enums and strings. A
second walk resolves explicit arguments against list bindings. Action
names follow the Contract type roster. The [Rust transport](oracle/adapter/tree.rs)
still projects child lists, attr codecs, control kind and type shape.
The scratch bridge keeps Rust's graph and type owners alive. This is
partial. The role query uses lower's immutable spelling table, a local
word lookup and base text from snapshot 007. The type roster, payload
and support come from contract-types. K owns declaration order. Rust
still iterates the selected components and reserves names.

[observed] The first 77 property probes missed seven sink and ten
handler mutations. Added mixed uses, member access, wrong arities,
nested bindings and equalities at subtree ends. The first version of
the new fixture failed with syntax-legacy-boolean-op. It now uses ||.
The first declaration sweep missed six faults. See the equivalence
ledger and subsequent audits. Native and Wasm checks include the
actual parameter names and type IDs as well as the ordered literals.

[observed] Initial scratch integration failed to build with
`error: usage of an unsafe extern block` and `missing documentation
for a function`. The generated bindings now live in their own rlib
as in the lead's integration. Contract keeps its unsafe-code ban.
The focused adapter run passed 5 gallery units, 19 gallery integration
cases, 9 driver-only visual cases and the multifile verified preview.
The unmodified suite aborted in the stack-depth section before the
visual module. Focused runs preserve those cases. The stock CLI does
not provide a clean full-suite baseline on this machine.

## Text and layout

[observed] The literal and first-line writers matched the Rust functions
on UTF-8 including C0 and C1 controls, empty strings and CRLF. The same
seed drove one million strings and one million binary Git replies.
The Git records include missing fields, incomplete tails and negated
rules. The operation that launches Git is still in Rust.

[observed] The inspector uses child counts to compute subtree ends in
reverse preorder. A forward pass inherits visibility and scroll state.
For labels, nested text runs concatenate, while ordinary descendants
contribute trimmed parts separated by spaces. The input and output loans
stay independent. K chooses which nodes publish labels, empty-label
diagnostics and overflow rows. Rust still builds the JSON objects and
message text. The [fixture driver](oracle/inspection.rs) supplies a
StyleTree and frames to the original private inspection functions. It
does not boot a real app. The multifile suite separately tests boot.
Rounding uses the integral module from base libm.

[observed] Before connecting the layout inspector the full stock and
adapter runs each passed 1,794 Contract and 19 dependent tests. The
same 82 named tests failed and one was ignored. Both hit the stack
overflow and returned 101. No inference about unexecuted tests follows.
