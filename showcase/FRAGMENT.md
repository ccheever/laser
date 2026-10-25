# S2 fragment: revised design and implementation plan

**Status:** Draft; implemented scalar S2 semantics/IR, freeze review pending.
**Author:** Codex, lane sc-fragdesign. **Date:** 2026-10-24, round 2.
**Scope:** [LLP 0002.003 §3 and S2](../llp/0002.003-validated-native-backend.rfc.md#3-the-showcase-design).

[inferred] (orchestrator) The brief's nine round-2 decisions supersede round 1;
they are not ccheever's ratification. Additional design-lane choices are marked
below. S2 completion pins actual source, executable semantics, refinement
relation and reviewed IR by revision/content hashes; this design is not S2.

## 1. Boundary and evidence

[observed] [LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
starts the theorem at reviewed fragment IR; the front end stays trusted until
S6. Its §4 puts semantics, rewriting and the frozen specification in S2;
lowering, allocation checking, encoding, image writing and the word theorem
belong to S3. [NOT-DOING](../rules/NOT-DOING.md) still fences the owned backend;
the covering scope change must land before S3 begins.

[observed] Relevant existing components, inspected in round 1 at
`8a4eab5ad7f6e517f953af3f3e6c8bda1a6030be`:

| Component | Established boundary |
|---|---|
| `showcase/lexer/arm-c/laser/{lexer,scan,number}.lsr` | Complete span/refusal algorithm, borrowed buffers, scalar records, integer refusal and explicit template frames; test setup allocates outside lexing. |
| `crates/laser-{syntax,sema}/src/` | Ordinary syntax and checked integer kinds, views, records, direct calls, index places and loop clauses; parsing alone does not imply native support. |
| `crates/laser-native/src/{ir.rs,lower/}` | Existing lowering loses source sites, makes ownership decisions and emits runtime loop checks; it is unsuitable as the frozen specification. |
| `validator/Validator/Showcase/Fragment.lean` | S1 register-level embedding: 24 scalar/vector registers, memory, structured control; no source locals or calls. |
| `validator/Validator/Lower/{Loops,Theorem}.lean` | S1's particular image theorem; loop simulation requires a loop-free body. Whole-lexer composition is new work. |

[observed] Lane C's completed scalar source is on `sc-fraglex`, inspected
read-only at `~/projects/laser-lanes/sc-fraglex/showcase/lexer/fragment/`.
Its `NOTES.md` reports Pilot/C 33/33 (28 ports plus five directed tests),
32/32 projected and raw goldens, and 310/310 dev-file raw identity. These are
Lane C's recorded results, not IR execution or checks rerun by this design lane.
Its current C adapter still supplies stack scratch; §2 supersedes that adapter
choice. Its template loops already use the corrected overshoot-safe ranks.

## 2. Surface: ordinary v0 Laser, with a closed execution boundary

[inferred] `lex_spans` and every reachable helper must check and run as ordinary
v0 Laser under Pilot and the existing C path. Keep arm (c) unchanged as the
comparison. Tests, drivers, allocation-bearing setup and `project` stay outside
the static call closure. No new grammar, pointer type, effect or SIMD syntax.

[inferred] The initial allowlist is closed:

| In | Restriction |
|---|---|
| `bool`, `()`, `i8/i16/i32/i64`, `u8/u16/u32/u64`, `i53`, `size` | Source kinds retained as metadata; IR operations have machine widths (§3). No i128/u128, float or pointer-as-integer surface. |
| Literals, locals, initialized `let`/`let mut`, assignment/compound assignment | Admitted value types only; strict left-to-right evaluation, each compound place evaluated once. |
| Integer arithmetic, bitwise operations, shifts, comparisons, `! && \|\|`, integer `as` | Preserve ordinary checked outcomes via explicit facts/guards; `as` retains the checker's safe-conversion restriction. |
| Integer `T.try_from`, `wrapping_add/sub/mul`, `ctz/clz` | Scalar Option conversion; wrapping respects the source range. Counts use Pilot's 64-bit two's-complement form, return u32 and give 64 for zero, including narrow kinds (`laser-pilot/src/numbers.rs`). |
| Flat scalar `value type` records/tuples | Field access/construction/copies become scalar bundles; no handles, recursive fields or stored buffers/views. `Lane128` is the sole lane representation. |
| `[]u8`; parameter-only `List<T>` borrows and `inout List<T>` | Scalar/flat-record elements, indexing and `.len()` only; descriptors cannot be rebound, stored, returned, resized or copied to locals. |
| Scalar `Option<T>`, `Some/None`, `.is_some/is_none/unwrap` | Explicit tag/payload; no heap or general payload enums/Result. |
| `if/else`, expression blocks, scalar literal `match` with `_` | Ordered arms; no guards or general destructuring. Matches stay structured (§4's one explicit data-pool elaboration). |
| `while`, half-open integer `for a..b`, nearest `break/continue`, `return` | Explicit bounds/ranks; no `loop`, inclusive ranges, collection iteration, labels or value-carrying breaks. |
| Direct monomorphic synchronous functions; scalar/record values and root `inout` places | Acyclic call graph, borrowed buffers, no indirect dispatch; entry effect at most `! {trap}`. |
| `assert`, pure `invariant/decreases`, `#[id]`, flat-record derives | Asserts retain sites/codes; loop clauses are annotations (§3). Testing derives admit no allocation-bearing trait calls in the core; no contracts/`old`. |

[inferred] Refuse everything else: owned list/bytes/string construction,
growth/copy/slice/get APIs, mutable views, fixed-array values, general
enums/generics/traits/methods, closures, recursion, objects/resources/regions,
refinements, capabilities, I/O, async, exceptions, unsafe/extern, holes and
unlisted host/library calls. Lexing templates is included; Laser template
expressions and float conversion overloads are outside the closure.

### Calls and loop annotations

[inferred] Expand only the checked declarations `letter`, `digit`, `word`,
`space`, `hex`: pure scalar boolean predicate helpers. Evaluate **every**
argument once, left to right, into fresh temporaries before entering the
expanded body; print those temporaries and the full comparisons/branches at
the call site, with inline source frames. Recursively expanded predicate calls
obey the same rule. Short-circuiting applies inside the body after eager
argument evaluation. Other helpers, including boolean buffer scanners, retain
direct calls in the frozen IR; no whole-program inlining is required.

[inferred] (design lane, implementing the alias restriction) At every call,
statically reject repeated/overlapping `inout` roots,
including distinct fields of the same record, and shared buffer borrows that
overlap a mutable root. Check argument preparation in source order: a scalar
snapshot before that root's `inout` argument is allowed; a later argument reading
an already reserved mutable root is rejected. Thus `emit(..., s.base, ..., s)`
remains admissible. Evaluate values/places once; forward an `inout` as the same
caller cell/region, never a copy. Track scalar roots by checked binding identity
through forwarding and require entry disjointness for distinct buffer roots.
These static restrictions avoid importing Pilot's dynamic reservation machinery.

[inferred] Each `while` has a written nonnegative rank and an invariant bounding
it by input length, capacity or a literal. Use `end-i` only when `i <= end`;
both template escape loops use `limit + 1 - i` under `i <= limit + 1`, since
skipping a final backslash can overshoot by one. Other ranks include `count`
and `309-significant`. Evaluate `for` endpoints once. S2's interpreter checks
clauses and reports annotation failure separately; the refinement semantics
does not turn them into traps. S3 proves invariant preservation, decreasing
back edges, normal termination and sufficient fuel, including nested loops.
[inferred] (orchestrator, fix round 1) Match Pilot's annotation timing:
check while invariants on entry and after the body, including break/continue;
check rank safety/nonnegativity/decrease only after a true condition, including
condition preparation. A final false test does not measure the rank (Pilot
`crates/laser-pilot/src/eval/expr.rs:422–448`, P63). Range-for checks written
invariants on admitted element entry and before increment at body exits
(`expr.rs:869–900`); explicit source ranks remain independent of generated ranks.


### Buffers, padding and caller scratch

[inferred] Keep Lane C's ordinary source signature:
`lex_spans(b: []u8, n: size, inout toks: List<Token>, tok_cap: size,
inout refs: List<Refusal>, inout levels: List<Level>,
inout saved: List<Level>) -> LexOut ! {trap}`.
`b.len() = n + 64`; bytes `[0,n)` are valid UTF-8, and `[n,n+64)` are LF.
`n` remains the logical end; no padding byte contributes to spans, line/refusal
counts or consumed. This deliberately exposes readable sentinel lookahead.
[LLP 0002.003 §11.4 decision 2](../llp/0002.003-validated-native-backend.rfc.md#114-decided-without-asking)
chooses LF to end in-line runs; it is not accidental equivalence to zero.

[inferred] The artifact's entry contract adds **caller-supplied scratch** to
[`CONTRACT.md`](lexer/CONTRACT.md)'s public five-argument
`lex(src,n,toks,tok_cap,refs) -> (ntok,nref,consumed)`. Bind `levels` and `saved`
to disjoint 5793-entry partitions of one writable scratch region, also disjoint
from source, tokens, refusals and image/constants. This is an explicit entry
adaptation; the source's two scratch borrows are not implicit stack allocation.
Each `Level` has stride 16, indent u64 at offset 0, boolean byte at offset 8,
alignment 8, with padding hidden. The two partitions total **185,376 bytes**,
fixed by `n <= 16_777_214`; callers need not initialize them. Reads require
initialized prefixes; root initialization and recovery copies remain timed.

[inferred] (design lane, reconciling calls with constant SP) S3 declares a fixed
frame/spill partition in the caller scratch
arena, disjoint from those two partitions. Each function has fixed slots;
the acyclic call graph bounds simultaneous frames. S3 publishes the exact
constant additional footprint/alignment in the artifact entry manifest. S2
records the frame-area parameter; S3 instantiates its bound without changing
observable IR semantics. Address frames/spills through a private base/cursor
register; **SP stays constant at every image step**. Save/restore x30 in those
slots around `BL`/`RET`, preserving the entry
return address. Prove each function once and compose by a call rule with the
fixed internal argument/result/clobber convention, not a public ABI. There is
no large image stack frame or page probing; the entry requires mapped scratch.

[inferred] The C comparison adapter must pass a preallocated **static** scratch
buffer instead of Lane C's current local arrays. Its public wrapper can retain
CONTRACT.md's five arguments; the artifact contract exposes the extra resource.
Both are allocation-free calls over already supplied storage: reserving the
buffer happens before timing, while initialization, all scratch accesses and
copies remain inside the timed lexing call. No lexing work is moved outside
timing. Give concurrent callers separate scratch; do not share a mutable static
between simultaneous calls. Leave historical arm-(c) measurements unchanged.

[inferred] Token/refusal layout remains CONTRACT.md's LE u32 fields, stride
16/12 and alignment 4. Indexed record assignment checks the target first,
evaluates RHS fields once in source order, then stores fields in that order;
reads snapshot fields, local copies move scalars. No clone/drop or descriptor
mutation. Paired/vector stores need a later equivalence proof. The C adapter
asserts layouts; the word theorem establishes its own layouts independently.

### 128-bit lanes without another surface language

[inferred] Ordinary self-contained fallbacks in `fragment/lanes.lsr` use
`Lane128 {lo: u64, hi: u64}`, low input byte in low byte of `lo`. Include
load/store16, splat/dup, byte eq/unsigned gt/ge (00/FF), and/or/bic/not, byte
table lookup (out-of-range zero), literal extraction/per-byte shifts, `ext`,
and S1's `shrn4`. Literal shift/extraction ranges follow `Fragment.lean`.
Load/store fallbacks check the full range and address nonwrap before any
access; stores cannot partially succeed. Their C execution claims no SIMD.

[inferred] Fold only by checked declaration identity (`#[id]`) **and**
definitional equality of the exact unfused extracted IR constant to the term
quoted by its bridge lemma (`rfl`); include types, modes, layouts, guards and
literal dependencies. Fallback bodies must be self-contained, without calls
to changeable helpers or external constants. No semantic body normalizer or
name-only match. E proves fallback/primitive equivalence for all operands and
admissible addresses; B checks identity and prints the bridge use. Where the
padding contract proves all 16 bytes in range, IR carries that fact rather
than a runtime guard. Otherwise preserve the whole-range guard and its site.
Without the lemma, retain scalar extraction, mark lanes unpinned and do not
claim all of LLP §3.2 pinned; scalar lexer coverage remains mandatory.

## 3. Frozen IR, refinement relation and readable form

[inferred] A first delivers `FragmentV1.Program` in
`validator/Validator/Showcase/FragmentV1*.lean`: typed named virtual locals,
functions, layouts, region bindings, constants and structured statements.
Reuse `Validator.Mem`, byte order and lane definitions; leave S1 constructors
and theorems unchanged. A's concrete constructor schema, interpreter interface
and one elaborating source→term example precede B's printer and runner.

[inferred] Operations use `BitVec 8/16/32/64` with explicit signedness; bool,
tags and scalar bundles are explicit. `size` and `i53` use 64-bit operations
with source-range predicates (`size: 0..2^53-1`, `i53: ±(2^53-1)`). Checked
overflow, division, shifts, conversion, bounds and unwrap conditions appear
as **range/access facts or guards**, with source sites. Source-range wrapping
for size/i53 prints the required range-adjustment operations; it is not silently
modulo 2^64. Machine arithmetic never licenses source overflow. Descriptors
carry permissions/extents; effective addresses and field offsets cannot wrap.

[inferred] A fact names its exact proposition and source/entry/invariant origin;
unproved invariant text is an obligation, not an assumption established by
successful tests. Every guard retains its source site/code. S3 discharges each
condition from the entry and proved path facts; an always-passing guard is
omitted from the words and its discharge remains in the theorem. A retained
guard may branch to an unreachable failure path, but no trap convention is
needed: for **every contract-valid input the theorem requires normal completion
without any failing guard**, including source asserts. A lexical refusal is
normal output, not a failing guard. Goldens and assertions are not discharges.

[inferred] Statements include scalar operations/moves, guards, scalar/lane
loads/stores, sequencing, conditional/ordered match, annotated while/range,
direct call, return and nearest-loop exits. Conditions have explicit preparation
blocks run on each test; skipped short-circuit operands are not prepared.
A call has a fixed semantic local frame and explicit borrowed caller places.
The total fuel-indexed interpreter distinguishes normal/return/break/continue,
failing guard, malformed IR, annotation failure and exhaustion; none of the
last four counts as a successful lexer result. Access events are inspectable.

### Relation to pin before freezing the evaluator

[inferred] (orchestrator, fix round 1) ProgramContract contains program
validation, EntryShape, layouts and fixed entry constants. Completion evidence
positively proves it for LaserFragment.program in generated ZContract.lean by
kernel decide; Refines includes it as a conjunct, never an input antecedent.
Only InputContract describes caller bytes, capacities and placement.
MachineEntry fixes memory to m on every entry region, entry initialization,
and x0=source, x1=n, x2=tokens, x3=tokenCapacity, x4=refusals, x5=scratch,
x6=private frames. The machine adapter proves coverage for every valid input.
Its observation uses shared observe over actual memory and x0/x1/x2 result
counts, rejecting uninitialized selected output bytes on both sides.

[inferred] For these fixed entry states and every contract-valid input, S3 must
exhibit finite, possibly different IR and machine budgets and normally completed
runs of the **exact frozen root and encoded image**. Their observations agree:
`ntok`, `nref`, `consumed`, plus `toks[0..ntok]` when `nref=0`, otherwise
`refs[0..nref]` in order (token contents unobserved on refusal). Counts agree
in either case; unfilled output tails, scratch, spill/link slots, locals and
private registers are hidden. Input and code/constants remain unchanged.

[inferred] Prove access safety separately for every intermediate access: reads
only permitted initialized source/output/scratch prefixes or declared constants;
writes only permitted token/refusal/scratch regions. Temporary template frames
in the token tail are allowed and hidden outside the observed prefix. Regions
are aligned as required, disjoint and nonwrapping. No equality of access traces,
whole memories or step counts is required: wide loads and spills change traces.
The machine run additionally has valid fetched PCs, reaches the external return
only at completion, and preserves SP throughout and x30 at return. Extending
S1's allowed regions for scratch/constants requires a new proof, not changing S1.

[inferred] A supplies reusable sequencing, call/frame, nested-loop and
IR fuel-monotonicity lemmas (larger budgets preserve completed results), with
explicit exits and static encoded block lengths. This relation and these
interfaces must be pinned before evaluator freeze; an executable interpreter
alone does not establish compositional refinement or universal termination.

[inferred] Check canonical constructor terms into
`showcase/lexer/fragment/ir/*.lean`, split at function and statement-subterm
boundaries under the cap. Dependency-ordered statement modules preserve the
constructor tree and Lean record-field layout; never collapse whitespace.
This is the only authoritative textual IR; print the unfolded constructor view,
local names/widths, regions, offsets, facts/guards/sites, loop clauses, call
targets and every named elaboration below. No opaque host/Lean callback may
implement an operation. The root records format/source revisions, semantic and
relation hashes, primitive identities, entry bindings and layouts. Regeneration
is deterministic and reviewed; hashes are provenance, not proof. S3 quotes this
exact root and entry contract, with its published frame footprint.

## 4. Producer: visible elaborations, no executable-code backend

[inferred] B owns `laser fragment <pkg> --entry lex_spans --contract lexer-v1
-o <new-dir>` and `--check <snapshot-dir>` (temporary regeneration/diff), plus
`laser verify <pkg> --fragment`. Emit Lean terms/diagnostics; no registers,
instructions, object/executable, system compiler or loader. Use checked syntax
and `laser-sema::Tables` before existing native lowering. Source→IR remains
trusted until S6: printing a transformation makes it reviewable, not proved.

[inferred] The named, printed elaborations are:

| Name | Exact visible change |
|---|---|
| Eager predicate expansion | Only §2's five identities; argument temporaries precede the expanded comparisons/branches. |
| Record scalarization | Flat local bundles; memory records expand to ordered field accesses with original sites. |
| Scalar Option | Tag/payload operations, conversion range tests, guarded unwrap; no owner operations. |
| Structured control preparation | Explicit result locals/test preparation, saved range endpoints and hidden range cursor; preserve written invariant/decreases clauses beside generated bounds/ranks. Check source invariants before normal/break/continue exits and print a safe increment guard. Retain direct calls and ordered matches. |
| Machine ranges | Machine-width operations plus explicit source range facts/guards and size/i53 wrapping adjustment. Complement masks size to 53 unsigned bits; i53 uses 54 signed bits, sign extension and its range guard, in code and annotations. |
| Threshold digit pool | The one explicit 309-byte data pool and indexed lookup described below; no computed branch. |
| Lane bridge | Exact extracted-constant identity check and named kernel-checked fallback equivalence (§2). |
| Scratch binding | Source `levels/saved` bound to caller scratch partitions, not invented source arrays. |

[observed] Lane C's `number.lsr::threshold_digit` matches indices 0..308 to
ASCII digit literals and defaults to 48, not numeric zero. [inferred] (design lane) Print
the 309-byte pool as numeric digits 0..9, an ordinary indexed load for `i<309`
with **default 0**, and an explicit `+48` for the source helper's ASCII result.
Validate each literal against its source arm and print this encoding adaptation;
it preserves the source default 48, including calls beyond index 308. This
special literal-data extraction is not permission for general match-to-table
conversion, jump tables, arbitrary optimization or compile-time evaluation.
All other matches retain ordered arms. S3 places/proves the read-only pool.

[inferred] B owns `crates/laser-native/src/fragment*` and **all CLI files**,
including fragment and verify routing/runners in `crates/laser-cli/src/`.
No new dependency. Check the full static closure, all branches/declarations,
after ordinary package checking. Reject unsupported types/effects/constructs,
owned/escaping buffers, aliasing roots, cycles, missing bounds and bad primitive
identities. Report `E_FRAGMENT_{TYPE,EFFECT,CONSTRUCT,CALL,BOUND,PRIMITIVE}`
with span, caller chain and actionable rewrite; collect independent failures,
never certify partial output. List unreachable test scaffolding as outside.

## 5. Whole lexer coverage and storage invariants

[observed] The behavior is the frozen ladder subset in
[`CONTRACT.md`](lexer/CONTRACT.md), [`SPEC.md`](../ladder/02-lexer/SPEC.md),
and Lane C's `lexer.lsr`, `scan.lsr`, `number.lsr`, not current exact2 HEAD.
[inferred] Include identifiers/vendor/hyphen rules, longest punctuation,
decimal/exponent numbers, strings/six escapes, colors, nested templates and
expressions, comments, LF/CRLF/Unicode right trim, blank lines, indentation,
attribute replacement, reset keywords, final dedents/eof, all seven refusal
IDs, recovery and the twentieth stop. No scanning-only substitute for this core.

[inferred] Bounds remain proof obligations, not results of the manual audit:

| Storage/state | Bound and discipline |
|---|---|
| Positions/line/column | `n <= 16_777_214`; lines/eof and columns `<= n+1 < 2^24`. Escape cursors may reach `limit+1` but never emit it as a span. |
| Indentation | Strictly increasing active indents imply `D(D+1)/2 <= n`: at most 5792 non-root levels, 5793 slots. Replacement preserves ordering/depth; recovery restores a previously bounded initialized prefix. |
| Depth/seen/saved counts | Bounded by bytes/levels; closing depth saturates at zero; preserve per-line backup and refusal restoration. |
| Template frames | At byte `p`, prior output `<=2p+1` leaves `>=2(n-p)` records under capacity `2n+1`; at most `n-p` frames, each charged to a distinct byte. Borrow only the unfilled token tail; no concurrent output while scanning. |
| Tokens | `2n+1` including eof (attained by `" ."`); nonstructural tokens and indent spaces have disjoint byte charges, dedents match indents, newlines close nonempty groups. Suppress output after first refusal. |
| Refusals/consumed | One per line, at most 20, source order. At 20 consume the refused line through LF or `n`, then stop; otherwise consumed is `n`. |

[inferred] Output suppression must still permit template **scratch** writes and
recovery state changes. On refusal restore indentation; reset bracket depth
if the line had a nonstructural token, otherwise restore saved depth. Preserve
logical recovery newline behavior even when its output is suppressed. Prove
template capacity and initialized reads on post-refusal paths too.

[inferred] Number refusal stays integer-only: accumulate exponent digits only
while the previous accumulator is `<65536`, then ignore later digits; the result
is at most 655359, not saturation at 65536. Zero never overflows. Compare signed
order `digits_before_point-leading_zeros+signed_exponent` with 309; at equality
compare all significant digits with `T=2^1024-2^970`, zero-extending. Late digits
can decide; i64 suffices under n's bound. Refuse iff an exponent is present and
this value is `>=T`; no-exponent overflow is accepted. Keep
`common/src/project.rs` outside the artifact for float values, unescaping,
template delimiters, hex mapping, messages and JSON; `Binary64.lean` is not
the refusal oracle. If templates/recovery cannot fit, report missing cases
and narrow the claim per LLP §4; do not add allocation or tighten the input.

## 6. What S2 must demonstrate

[observed] Existing `laser verify` uses stage-0 semantics under `semantics/`,
not fragment IR; its integer/view restrictions block this package. [inferred]
Widening that evaluator is **off the S2 gate** and lane D is dropped from S2.
Its independent results may accompany the gate, never stand in for IR execution.

[inferred] The gate is `laser verify showcase/lexer/fragment --fragment`:
**28/28 ports plus all five directed tests through fragment IR**, zero divergent,
unknown, missing or refused, plus **all 32 goldens through that IR interpreter
and shared `project`**. The scalar directed assertions live in a separate
checked extracted root; allocation remains host setup. Threshold inputs also
run the complete lexer. No directed test is filtered out.
Compare raw observed prefixes/counts/consumed with Pilot and the reference arm;
host setup only supplies bytes/storage, invokes IR and reads outputs, never lexes.
Unknown/exhausted budgets and stale source/IR/semantic hashes fail completion.

[inferred] The 28 are explicit projection ports: 23 public golden tests plus
the five original `ladder/02-lexer/laser/tests.lsr` tests, mapped one-to-one in
`PORTS.md`. Keep the twenty-stop/bracket-recovery port; it is not among the 32
goldens. Preserve the benchmark's 40 calls/1040 assertion; replace fake I/O by
the same bytes, move JSON/messages/escaping checks to `project`, omit tracing.
Lane C records the synthetic JSON span adaptation in `PORTS.md`; preserve its
value/line/start with the legal source-byte endpoint. Report these as ports,
and report the unchanged original Pilot suite separately. The orchestrator
records this clarification of LLP §4 before declaring S2; host wrappers have
not thereby run in Lean. The five extra directed Laser tests are separate.

[inferred] Additional completion evidence:

1. Ordinary check, Pilot and native C tests pass; a clean `laser fragment` run
   accepts C's full closure. C adapter uses static scratch; allocation/growth
   counters and borrowed descriptors stay unchanged, initialization stays timed.
2. All 32 goldens agree through `project` and in raw observations, including
   refusals/consumed; these goldens are distinct from the sealed S5 corpus.
3. Directed cases cover widths/ranges, eager arguments/alias rejection,
   short-circuit guards, annotation/exhaustion distinctions, T±1/T, far tails,
   exponent-cap cases, deep/escaped templates, replacement/recovery, trim and
   early stop. Test both fallback and folded lanes when bridges are available.
4. Deterministic regeneration matches reviewed terms; Lean checks schema,
   well-formedness, relation/lemma interfaces and available bridges; S1 still
   builds. Headline `#print axioms` uses only `propext`, `Classical.choice`,
   `Quot.sound`; no sorry, added axiom or native_decide. Tests are not S3 proof.

[inferred] Checks stay opt-in/asynchronous as needed; add no blocking gate.
Run `npm run check` at handoff; the orchestrator stages new files and reruns
its tracked-file checks. This design lane neither stages nor commits.

## 7. Dispatch and integration plan

[inferred] (design lane) Budgets/reserve are agent-time estimates, at most two
hours per lane; report concrete blockers at budget. No S3 backend work here.

| Owner / budget | Files/deliverable | Dependency and exit |
|---|---|---|
| A, 110 min | `validator/Validator/Showcase/FragmentV1*.lean`: schema, interpreter, refinement relation, sequencing/call/nested-loop/fuel lemmas, one worked source→term example. | First: hand B concrete constructors, call modes, annotation/fuel outcomes, entry binding and observation format. Build and semantic cases pass before printer implementation. |
| B, 120 min | `laser-native/src/fragment*`; all `laser-cli/src/` changes: `laser fragment`, checker/printer/snapshot checks and `verify --fragment` runner. | Starts implementation after A's interface/example. Verify refusals, exact identities, deterministic elaborating terms, 28 ports and 32 IR goldens; integrate bridge data supplied by E. |
| C, scalar work done | `showcase/lexer/fragment/` ordinary lexer, tests/ports/audit and C adapter. | Recorded Pilot/C/golden results stand as source evidence; integration must replace stack adapter scratch and add a clean B `laser fragment` run to C's exit criterion. No dependency on lanes. |
| D | Stage-0 widening removed from S2. | No CLI/model assignment or S2 dependency. |
| E, 120 min | Lane fallbacks/bridge lemmas and reviewed `fragment/ir/*.lean` freeze only. | After A/B: exact-term bridge evidence to B, never edit B's producer/CLI files. Freeze scalar terms after scalar gate; unavailable bridges remain explicitly unpinned. |
| Orchestrator, reserve 30 min integration | Own cross-lane fixes/verification and evidence/stage record in LLP 0002.003. | Accept port/entry clarifications, integrate static scratch, run gates, review snapshot, record counts/hashes and open lane work. Evidence integration does not wait indefinitely for optional lane proofs. |

## 8. Design-lane milestones

[observed] Round-2 UTC readings from `date -u`: start
`2026-10-24T22:57:34Z`; draft `2026-10-24T23:02:19Z`; end and repository-check
results are reported in this lane's final handoff. Only this document changes here.

## 9. Review disposition

[inferred] Full blind reviews: `fragdesign-1.sol.md` and
`fragdesign-1.grok.md`, in the orchestrator-supplied scratchpad review directory.
The following dispositions cover every numbered finding and the keep lists.

- **Sol 1 — Adopt:** pin observation-based refinement first; hide scratch/spills, separate safety from traces, permit different budgets and supply composition lemmas (§3).
- **Sol 2 — Adopt:** require normal completion without failing guards for every valid input; retained failure paths are unreachable under the theorem (§3).
- **Sol 3 — Adopt:** eager fresh argument temporaries plus conservative root-alias rejection replace dynamic reservation modeling (§2).
- **Sol 4 — Adapt:** retain source-shaped calls/matches and print every named elaboration unfolded; the source→IR trust gap remains explicit until S6 (§4).
- **Sol 5 — Adopt:** self-contained fallbacks, checked identity and rfl against the exact bridge constant eliminate normalization/dependency ambiguity (§2).
- **Sol 6 — Adapt:** A's concrete schema/example comes first, B owns CLI/runner, E freezes/proves lanes, and orchestrator integration has its own reserve (§7).
- **Grok 1 — Adopt:** fixed internal save-x30/BL/RET calls and per-function composition replace full inlining; only five scalar predicates expand (§2).
- **Grok 2 — Adopt:** machine-width operations carry source range/access facts or guards; loop annotations are S2 checks, and S3 discharges guard elimination (§3).
- **Grok 3 — Adapt/reject padding change:** caller scratch and constant SP remove the large stack/probing issue; retain b.len=n+64 and LF deliberately per LLP §11.4 decision 2, proving logical endpoints separately (§2).
- **Grok 4 — Adapt:** restrict predicate expansion, expose scalarization/Option, keep matches structured; the 309-byte numeric digit pool/default 0 has explicit ASCII +48 to preserve Lane C (§4).
- **Grok 5 — Adopt:** exact-constant lane bridges preserve whole-range/no-partial-store semantics; proved padding supplies a fact without a redundant guard (§2).
- **Grok 6 — Adopt:** template ranks use limit+1-i (already in C); keep storage charges, post-refusal scratch writes and incumbent exponent bound (§5).
- **Grok 7 — Adopt:** 28 projection ports and all 32 goldens run on fragment IR; stage-0 widening is off gate, with original Pilot results separately labeled (§6).
- **Grok 8 — Adopt:** A before B; B owns all CLI/checker files, C requires fragment acceptance, D drops out and E never edits B's files (§7).
- **Sol/Grok keep lists — Retain:** ordinary source/full scalar lexer, bounded buffers and integer refusal, source/IR trust disclosure, canonical Lean terms, S1 preservation, permitted axioms and opt-in checks remain (§§1–6).
