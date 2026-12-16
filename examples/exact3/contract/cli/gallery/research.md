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

## Compile retry and attribution

[observed] The [retry pass](generate.lsrk) stores the outstanding request,
whole-file attempts, isolation cursor and progress bit across completions.
The driver still writes and compiles each requested source. Shape imports
take precedence over overlapping cell lines. The caller still attaches
refusals to affected cells. A completion with no new refusal stops the
search after probing eligible cells. The maximum is two whole-file
attempts beyond the cell count.

[observed] A [scripted oracle](oracle/generate.rs) extracts the original
Rust loop and substitutes deterministic write, diagnostic and compile
completions. Ten fixed scripts and 4,096 additional seeded scripts agreed
on requested writes and terminal result. Rust and K also agreed on
successful refusal bitmaps. The standalone attribution and warning
expectations are separate small Rust expressions. They do not cover
the loader. The [trace](oracle/generate/traces.tsv) includes both checks.
All 12 replay cases passed on three K builds and Wasm. All 40 mutations
were refused. The scratch adapter with inspection and retries enabled
passed the same 34 focused cases.

## Section baselines

[observed] The [second run](oracle/baselines.txt) used 11 alternating
pairs per section, with a repeat of Rust after each pair. Columns report
median paired time change, second and tenth ordered changes, the same
range for the repeat, and bytes requested per result with calls in
parentheses. Both versions produce owned results. Rust here is the
shipping implementation called directly or extracted from the pin.
There is no separate optimized reimplementation.

| Work | Median | Paired range | Rust repeat range | Rust bytes | K with transport |
|---|---:|---:|---:|---:|---:|
| Cells | +20.81% | +13.33 to +49.18% | −34.19 to +16.42% | 1,389 (43) | 1,955 (43) |
| Inert declarations | +1,630.49% | +1,366.41 to +2,517.24% | −16.58 to +2.67% | 8,414 (93) | 126,562 (886) |
| Preview options | +367.89% | +209.33 to +1,258.26% | −11.03 to +619.56% | 9 (2) | 4 (1) |
| Layout inspection | +0.33% | −71.78 to +2.78% | −73.28 to +2.23% | 13,185 (156) | 15,147 (138) |

[inferred] The largest avoidable cost is projecting all component nodes
for each prop during signature discovery. Build the loan once per file,
reuse IDs in the whole generation, and measure the retained bytes. The
declaration benchmark uses the original name allocator on both arms.
The adapter suite uses K allocation of names. Options cross the ABI
for every attribute. A single K fold over an attribute loan could reduce
that cost. Layout timings overlap repeat noise. The ranges are descriptive,
and they do not establish parity. Integrated timing, peak retained memory,
transport-free section timings and an independent review remain open.
The current recommendation is to keep Rust for all four operations.

## Paths and failure cases

[observed] The host canonicalizes and probes ancestors before presenting
an ordered sequence of component IDs. K checks containment and restricts
cache names to the selected scope, then emits relative paths after the
common prefix. Two different Unix components can have the same lossy
display. Comparing their IDs before rendering preserves that distinction.
Only host metadata determines whether an existing file is a symlink and
whether the previous output has the gallery header. K requires ownership
and rejects links. The actual file operations remain in the scratch
adapter.

[observed] The [path oracle](oracle/placement.rs) exercises 24 fixed
paths including the Rust unit, nested checkouts, parent components
and invalid Unix bytes. For 4,096 seeded pairs it tries every possible
ancestor repository and no repository. The first mutation sweep refused
34 of 40 changes. It missed a relative first component, a repository
equal to the destination, a short separator and three malformed offset
checks. Added explicit loan-level probes.

[observed] The first layout sweep missed four mutations and timed out
on three. Replaying a short write in a nonterminal child exposed another
missing assertion. One edit repeatedly let the decoder leave its range
after a failed write. The scanner now checks its own extent. No timeout
is evidence of rejection. The Git and name sweep first missed seven
changes. After adding an empty exact fit and a short string, 36 changes
were refused and four equivalent edits remained.
