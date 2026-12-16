# Gallery and preview port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

## Interface and baseline

[observed] The [assignment](../PLAN.md#dependency-order) puts the
driver before this group. At the initial comparison it supplied only a ledger.
The later driver join is described below. The active evidence gates are in [PORTING](../../../PORTING.md#proving-a-port).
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

[observed] In the final scanner sweep 37 of 40 edits were refused. Three
edits affected a defensive private check. Input validation and writer
checks already prove these ranges valid on all public paths. The guard
also prevents a second fault in a caller from running the scanner off
its input. The earlier edit that continued after a short text run kept
returning the same sentinel because every later append preserved it.
The revised sample changed with the source.

## Additional baselines

[observed] The [additional pairs](oracle/section-pairs.txt) follow the
same timing and allocation rule. The retry case compares two scripted
loops with an identical request log and terminal bitmap. It omits the
compiler and filesystem. The Git case starts with a complete in-memory
reply. Operating system process launch is outside the comparison.

| Work | Median | Paired range | Rust repeat range | Rust bytes | K with transport |
|---|---:|---:|---:|---:|---:|
| Literal | +93.56% | +61.14 to +99.18% | −6.10 to +0.28% | 57 (4) | 128 (1) |
| Git reply | −72.00% | −79.23 to −71.17% | −2.89 to +0.41% | 1,024 (5) | 0 (0) |
| Relative path | +64.98% | +51.88 to +74.03% | −4.02 to +0.39% | 1,552 (12) | 1,383 (12) |
| Retry script | +50.15% | +26.70 to +51.13% | −9.19 to +0.05% | 195 (8) | 152 (12) |

[inferred] Git field scanning benefits from not materializing the split
vector. For a stronger challenge compare against a Rust streaming scan.
The literal result uses a minimum loan of 128 bytes, even for small
strings. The relative path comparison pays for interning. The retry
bridge rebuilds a refusal vector at each completion. Reusing the loan
and updating just the changed cell would remove repeated allocation.
The data justify another implementation pass before any language
proposal. I recommend no K change on this evidence.

## What the tests reach

[observed] The focused adapter writes a trace entry after a successful
return from the K scope function. The 18 library cases use the test
thread name. The remaining case starts the CLI with a broken Git pipe
and reaches K in the child. All 19 tests reached the K boundary, with
33 completed calls. This measures actual invocation, including refusal
paths. It does not establish that the entire generation path belongs
to K. A separate negative control makes each generated binding return
a default value instead of invoking K. All 25 substitutions caused the
corresponding differential to fail. The controls would not detect an
adapter that duplicated the entire computation to return a correct
answer. The visible role and signature projections warrant review
when the syntax provider is joined.

[observed] The path sweep rejected all 40 changes on the second sample.
The event shim had one possible edit, which was rejected. The first
local role helper sweep missed both edits at the last spelling. The
pinned Rust symbol table gives ordinal 1 to the final alias, xmark.
The [join harness](oracle/joins.py) now rechecks that answer and adds
the missing case when testing the local pieces of both joined files.

[observed] The measured layout section in the table predates the
additional defensive range check. Its role is to establish the initial
cost, and no performance conclusion relies on it. Allocation requests
exclude stack and memory retained by the external compiler. Neither
standalone script timings nor debug test durations establish integrated
release performance.

[observed] The final group command passed. The joined helpers rejected
all 27 edits including the two final-spelling changes. Across 11 local
files the sweep rejected 372 of 387 changes with no timeouts and 15
entries in the [equivalence ledger](mutation-survivors.tsv). Direct
verification of nine modules approved 312 of 626 sites. Runtime checks
remain at the other 314. Each of 284 K tests passed on optimized native,
checked native, Pilot and Wasm. The [focused result](oracle/focused.json)
keeps the test names and counts observed at the scope call.

[observed] With the final range check the [layout repeat](oracle/inspection/final-pairs.txt)
had a median −6.92% change. Paired changes ranged from −47.52 to +22.94%
between the second and tenth observations. The Rust repeat median was
−12.03%, with a range of −32.02 to +8.01%. Byte and call counts were
unchanged. Parity remains unresolved.

## Visual inputs before the driver merge

[observed] A separate [observer](oracle/visual.in) ran the nine original
visual tests, keeping every assertion. The [captured calls](oracle/visual/compile.jsonl)
contain 39 compile inputs, including repeated sizes. Rust accepted 19
and refused 20. Twelve reported lower-attr-value, five type-haptic and
three lower-unknown-attr. They exercise compile and bake directly. No
visual input is counted as a K replay. In particular, successful
compilation alone does not check the style or capability assertions.

[observed] A matched stock rerun passed the 33 gallery and visual cases
but failed the separate preview timing assertion at 212 ms for a 200 ms
limit. The previous check script stopped on that failure. The suite now
retains failed case names, records any absent cases and continues to the
other arm. The timing assertion and test profiles are unchanged.

## Initial comparison and decision

[observed] The [evidence](evidence.json) combines the passing group
rerun and the Cargo comparison on the same compiler, Rust pin and host.
The nine module hashes, direct build results and 25 negative controls
matched across runs. The initial comparison reached stock but stopped
at the 212 ms preview assertion. The original stock log was retained.
The unchanged focused retry passed 34 of 34. The adapter ran the full
suite and passed its 34 focused tests, with 33 scope calls across all
19 gallery cases. The separate observer reproduced the 39 visual rows
byte for byte. The previous audit and timing failures remain recorded.

[observed] Both full Cargo commands exited 101. Each recorded 1,794
passing Contract tests, one ignored, 82 identical named failures and
a stack overflow in the integration binary. The failing targets were
compile_cost, it, llp1248_wave1, pages, ported and vnext. The dependent
exact-agent-mcp passed 19 of 19 in both configurations. No new named
failure was observed. The abort leaves later cases unmeasured.

[decision] Retain Rust. Three source files are partial. All gallery
test cases enter K but the nine visual cases need the driver. A real
ownership and end-to-end comparison requires loaded graph and checked
syntax loans, complete source and preview synthesis, a working driver
and a clean test baseline. The fast Git reply scan alone cannot justify
adoption.

## Variant and path ownership on 3214567e

[observed] The pre-edit check found 82 named failures in both suites,
with 1,794 passes, one ignored test and the same stack overflow. Each
focused invocation passed 34 cases. Each dependent passed 19. No named
failure was new. The suite gate compares the adapted run with the stock
run while reporting whether either was clean separately.

[observed] The catalog now owns spelling identity over raw bytes and
the first difference from the default cell. The original Rust interner
survives only in the oracle for the old cell transcript. The same K
record arena interns OS path components before lossy display. A short
destination can reuse the rewritten occurrence indices. In reduced
testing 512 generated variant lists and 512 generated path pairs agreed
with Rust. The catalog replay passed 32 native, sanitizer, Pilot and
Wasm cases. Linear search favors small variant groups. Measure the cost
of constructing the arena separately from owned Rust strings before
considering adoption. The new arena removes the need for a language
change for this step.

## Preview batching and float widening

[observed] One invocation initializes the options, consumes the complete
attribute sequence, stores issues in a typed arena and writes messages
in attribute order. The Rust side still creates serde_json values from
the codes, byte spans and source locations. In reduced comparisons 512
generated option lists and filters agreed, with 19 K replay cases on
each target. Another 512 frames compare x, y, width, height and viewport
and compare round1 outputs directly by bits. The first run disagreed
on input 0xffe3b294. The host returned 0xfffc765280000000 and K returned
0x7ff8000000000000. Explicit payload widening and setting the quiet bit
fixed it. The 17 inspection replays include both infinities, a subnormal
and the original failure. This is a tested arm64 result. Other targets
must repeat the comparison before adoption.

## Inert name publication

[observed] The adapter previously rebuilt a syntax tree for every
initial signature, sorted a clone of the order in Rust, and called
back into K for each stem and declaration. One collect call now borrows
the tree and one publication call stores reservations in a K arena,
chooses suffixes and assembles the complete declaration text. Both can
retry if the host publication loan is short. The collision prefix and
all first occurrences are checked against the unmodified Inert methods.
The reduced run reproduced 102 graph cases and 115 role or action
records plus 512 generated roles. Eight batch replays passed in all
four modes. Lean rejected the single large publication function at
its loop cutpoints. Splitting reservation from rendering verified.
The syntax projection still depends on the host file and its node
types. The fixed internal buffers cover the closed provider roster,
which allows at most eight explicit and six event parameters.

## Driver join and updated measurements

[observed] The local integration merge brought in the text compiler
dispatcher from the driver group. We stage it with the lead's compile
protocol and preserve the driver's Rust pass adapters. The focused run
recorded 39 calls from all nine visual tests. A separate observer
compares acceptance and rejection details with the original transcript.
This establishes a test path through real K compile dispatch. Rust
still executes syntax, analysis, lowering, bake and the runner.

[observed] The [new paired measurements](oracle/steer-pairs.txt) use the
same 11-pair method and second-to-tenth ordered ranges as the earlier
section baselines. A positive change means K took longer. The allocator
sees only host requests. K arena allocations and peak retained memory
are outside these counters.

| Work | Median | Paired range | Rust repeat range | Rust bytes (calls) | K host bytes (calls) |
|---|---:|---:|---:|---:|---:|
| cells | +92.6% | +82.2 to +106.8% | -10.8 to +0.6% | 1,389 (43) | 1,787 (48) |
| inert declarations | +420.0% | +407.2 to +425.7% | -1.7 to +0.8% | 8,414 (93) | 12,284 (93) |
| preview options | +1069.7% | +1054.4 to +1272.0% | -0.4 to +0.5% | 9 (2) | 788 (14) |
| inspect layout | +2.7% | -22.8 to +259.2% | -7.2 to +727.2% | 13,185 (156) | 15,147 (138) |
| literal | +90.1% | +85.9 to +104.4% | -5.0 to +0.6% | 57 (4) | 128 (1) |
| git reply | -71.8% | -76.5 to -71.6% | -5.7 to +0.2% | 1,024 (5) | 0 (0) |
| relative | +132.0% | +93.9 to +1229.5% | -60.2 to -0.2% | 1,552 (12) | 464 (15) |
| compile script | +52.9% | +43.3 to +53.9% | -8.0 to +0.4% | 195 (8) | 152 (12) |

[observed] Inert host traffic fell from 126,562 bytes and 886 allocations
to 12,284 bytes and 93 allocations. Reusing the syntax projection removed
most of that work. The remaining timing gap and the additional option
buffers warrant a separate profile. The direct Rust and adapter outputs
have the same ownership in these measurements. No integrated release
timing or peak-memory comparison is established. Rust stays in place.

## Fault controls on the updated join

[observed] We enumerated the adapter calls and the text dispatcher,
then checked the independent differential jobs cover that same set.
All 25 entries rejected early returns. Each also exposed a change in a
valid K response. The same comparison then failed its sensitivity check
when the instrumented boundary called K and returned the stock answer
instead. The substitution is made at the typed comparison boundary in
the negative binaries. It does not establish ownership of the retained
Rust providers.

[observed] The first bindings sample let an empty-prefix indexing
fault through. We stopped the in-progress whole check before Cargo,
added the empty prefix plus invalid type and name cases, replayed
them in all modes, and reran the sample for bindings only. Five
equivalent edits remained. All 14 receipts together account for
507 sampled faults, 488 refused and 19 explained in the ledger.
No timeout contributes a refusal. Tests and their raw transcripts,
the reachable K files, vendored sources, compiler pin and table
digests are checked on reuse. The full check compares sets of failed
test names with stock and separately retains the fatal runtime error.

## Updated coverage decision

[observed] The full check exited zero on 3214567e. Across the 12 local
replay roots, 344 tests passed on optimized native, sanitizer, Pilot
and Wasm. Direct verification including the driver join approved
451 of 866 sites, leaving 415 checks at run time. Each of the six
seeded workloads ran one million inputs. The retry script ran 4,096
random cases. The frame generator compared raw rounding bits for all
five float inputs and checked the combined layout output.

[observed] Stock and adapted Cargo each reported 1,794 passes, 82
named failures, one ignored test and a stack overflow. No named failure
changed. Each dependent run passed 19 tests. Each focused run passed
34 tests. All 19 gallery cases reached K scope checks in 33 calls.
All nine visual cases reached the K text compiler dispatcher in 39
calls. Nineteen inputs compiled and 20 were refused as in the pinned
transcript. The visual row moves from untouched at rung 0 to replayed
at rung 2. All three production files remain partial. No row claims a
clean integrated suite, complete ownership or performance parity.
