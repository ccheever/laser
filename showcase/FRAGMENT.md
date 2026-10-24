# S2 fragment: review candidate and implementation plan

**Status:** Draft; design only, no S2 implementation or semantic pin yet.
**Author:** Codex, lane sc-fragdesign. **Date:** 2026-10-24.
**Scope:** [LLP 0002.003 §3.1–3.3 and S2](../llp/0002.003-validated-native-backend.rfc.md#3-the-showcase-design).

[inferred] All decisions in this document are this lane's recommendations to
the orchestrator, not human ratification. Approval freezes the design below;
S2 completion pins actual source, executable semantics and reviewed IR by
revision and content hashes. This file alone does not satisfy S2.

## 1. Boundary and evidence

[observed] LLP 0002.003 §3.1 starts the claim at reviewed fragment IR and
explicitly trusts the front end until S6. Its §4 assigns rewriting and semantic
execution to S2, and the backend, allocator checker, encoder, image writer and
word theorem to S3. [rules/NOT-DOING.md](../rules/NOT-DOING.md) still excludes an
owned backend; §4 requires a scope change when S3 starts. Nothing here moves it.

[observed] At repository revision `8a4eab5ad7f6e517f953af3f3e6c8bda1a6030be`:

| Existing component | What it establishes, and what it does not |
|---|---|
| `showcase/lexer/arm-c/laser/{lexer,scan,number}.lsr` | The complete span/refusal core already uses byte views, borrowed mutable lists, scalar records, integer number refusal and explicit template frames. Its test setup allocates; its lexing entry has only `trap`. |
| `showcase/lexer/arm-c/{NOTES.md,bridge.c.in}` | The C adapter supplies fixed stack scratch and list descriptors. Checks, conversion Options, helper calls and record handling cost work; these are requirements to address, not cycle-share measurements. |
| `crates/laser-syntax/src/{ast.rs,parser/types.rs,parser/expr.rs}` | Existing syntax includes fixed integers, views, arrays, records, direct calls, index places, loops and `invariant`/`decreases`. Parsing a construct does not establish native support. |
| `crates/laser-sema/src/{types.rs,resolve.rs,copyable.rs,check/expr.rs}` | Ten integer kinds, explicit view mutability, checked types and copyability. `size` is portable `[0, 2^53-1]`; `as` requires a statically safe conversion, otherwise use `try_from`. |
| `crates/laser-native/src/{ir.rs,lower.rs,lower/control.rs,lower/specification.rs}` | Native IR has locals, calls, checked arithmetic/casts, bounds-checked places and runtime loop clauses. Its type lowering accepts immutable views and lists, but not fixed arrays or mutable views. Records are not classified as scalar. |
| `validator/Validator/Showcase/Fragment.lean` | `Showcase.Stmt` is register-level: `Fin 24` scalar/vector registers, modular 64-bit arithmetic, byte/word/xword and 128-bit memory operations, structured branches/loops; no calls, typed source locals or traps. |
| `validator/Validator/Lower/{Instructions,Conditions,Loops,Theorem}.lean` | Instruction simulations and the specific S1 identifier image theorem exist. Loop simulation here requires a loop-free body; this is not a whole-lexer compiler or general allocator proof. |

[observed] Commands run during this design: `cargo build -p laser-cli` passed;
`laser check showcase/lexer/arm-c/laser` had zero errors/warnings; its Pilot and
native C tests each passed 6/6. The original lexer passed Pilot 28/28, but its
native test command refused host fakes/calls and tracing. `laser verify` refused
all six arm-(c) tests; on
`ladder/02-lexer/laser` it inventoried 28 tests, 25 eligible and three refused,
and refused package execution. See §6 for the implications, not a 28/28 claim.

## 2. Surface: ordinary v0 Laser, with a closed execution boundary

[inferred] A fragment entry and every reachable helper must also check and run
as ordinary v0 Laser under Pilot and the existing C path. No new grammar,
keyword, pointer type or effect is introduced. Use a new package at
`showcase/lexer/fragment/`; keep arm (c) unchanged as a comparison. Tests and
drivers are ordinary Laser/host programs outside the fragment call closure;
their allocations and projection do not authorize allocation inside that closure.

[observed] LLP 0001.018 §3.3 describes a broader surface than native lowering
currently implements; its decision 30 says no SIMD in v0. The intersection
below follows the actual `laser-syntax`, `laser-sema` and `laser-native` files
in §1, rather than assuming every Draft feature works.

[inferred] The complete initial allowlist is:

| In | Restriction |
|---|---|
| `bool`, `()`, `i8/i16/i32/i64`, `u8/u16/u32/u64`, `i53`, `size` | Explicit checked types retained in IR, including inferred literal types. No `i128`, `u128`, float or pointer-as-integer surface. |
| Integer/bool literals, locals, `let`, `let mut`, assignment, compound assignment | Initializers required; admitted value types only. Strict left-to-right evaluation; compound places evaluated once. |
| `+ - * / %`, bitwise `& \| ^`, shifts, comparisons, boolean `! && \|\|`, integer `as` | Preserve checked Laser behavior and the checker's safe-cast restriction. Signedness and shift/result ranges remain explicit; checked shifts are not modular shifts. |
| Integer-only `T.try_from(x)`, `wrapping_add/sub/mul`, `ctz`, `clz` | Conversion returns scalar Option; wrapping uses the source range. Per `crates/laser-pilot/src/numbers.rs`, counts use the value's 64-bit two's-complement form even for narrow kinds, return u32, and count zero as 64. Other methods initially refused. |
| Flat `value type` records and flat tuples of scalars | Field reads/writes, construction and bit-value copies; no handles, recursive fields, stored buffers or views. `Lane128` below is the sole packed-lane representation. |
| `[]u8` input; parameter-only `List<T>` borrows and `inout List<T>` | `T` scalar or flat scalar record; indexing and `.len()` only. Descriptors cannot be rebound, copied into locals, returned, resized or stored. |
| Scalar `Option<T>`, `Some`, `None`, `.is_some/is_none/unwrap` | Tag plus scalar payload, no heap. Used by template scanning and checked-conversion helpers. No general payload enums or `Result` inside the core. |
| `if`/`else`, expression blocks, scalar literal `match` with `_` | No guards or destructuring beyond flat bindings; match preserves first-match order. |
| `while`, half-open integer `for a..b`, nearest-loop `break`/`continue`, `return` | Bounds and pure loop clauses as below. No unbounded `loop`, inclusive ranges, collection iteration, labels or value-carrying breaks. |
| Direct, monomorphic synchronous functions; default scalar/record arguments and `inout` root places | Acyclic call graph; buffers only borrowed; no indirect dispatch. Public entry states at most `! {trap}`. |
| `assert`, pure `invariant`/`decreases`; `#[id]`, flat-record `derive(Eq, Clone, Debug)` | Keep failure sites/codes. Derives for ordinary testing do not admit allocation-bearing trait calls in the core. No user contracts/`old` initially. |

[inferred] Everything else is out, including owned list/bytes/string literals
or construction in the core, list growth/copy/slice/get APIs, mutable views,
fixed-array values, general enums/generics/traits/methods, closures, recursion,
objects/frozen/resource/region storage, refinements, capabilities, I/O, async,
exceptions, `unsafe`, `extern`, holes, templates as *Laser expressions*, and
all host/library calls not allowlisted. Lexing exact2 templates is still in.
Conversion helpers use only integer `try_from` and admitted operations;
float conversion overloads and arbitrary library work remain refused.

[inferred] Functions returning a pure scalar boolean expression, with scalar
arguments and no mutation, are expanded recursively at the call site. Thus
`letter`, `digit`, `word`, `space` and `hex` become inline comparisons, with
short-circuit branches preserved. Larger helpers retain direct IR calls in
S2; S3 must prove their full inlining before allocating registers. There is
no machine-call ABI or recursion in the eventual artifact's internal core.

[inferred] Each `while` needs a written nonnegative integer `decreases` rank
and an invariant bounding it initially by input length, buffer capacity or a
literal capacity. Examples: active scan rank `end-i`, stack-pop rank `count`,
threshold-tail rank `309-significant`. Each active back edge must decrease;
early exits are explicit. `for` endpoints are evaluated once and bounded by
the same domains. These clauses are executable checks, not proved invariants.
The producer rejects a missing bound; S2 executes it, S3 proves preservation,
termination and adequate fuel. Nested loops do not inherit S1's simple proof.

### Buffers, records and scratch

[inferred] Keep the ordinary source shape of arm (c):
`lex_spans(b: []u8, n: size, inout toks: List<Token>, tok_cap: size,
inout refs: List<Refusal>, inout levels: List<Level>,
inout saved: List<Level>) -> LexOut ! {trap}`.
Here `b.len()` exposes `n+64` readable bytes, while `n` is the logical end:
valid UTF-8 in the first `n` bytes, followed by exactly 64 readable LF bytes.
Unlike arm (c)'s current descriptor of length `n`, padded lookahead is then
legal ordinary indexing. No padding byte contributes to any observation.

[inferred] The public contract remains exactly
`lex(src,n,toks,tok_cap,refs) -> (ntok,nref,consumed)` from
[`lexer/CONTRACT.md`](lexer/CONTRACT.md). The frozen IR entry header explicitly
binds its two additional source scratch parameters to **own stack regions**,
each of constant length 5793, not additional caller buffers. Pilot tests supply
initialized lists outside the call; the C comparison adapter supplies fixed
stack arrays inside the timed entry, as arm (c) already does. S3 must realize
and prove this entry adapter. The adapter is a named source/IR gap, not hidden
new syntax or a claim that ordinary Laser can declare those local arrays today.
If a completely self-contained Laser entry is required, native array support
is a separate prerequisite; this design does not quietly add it to S2.

[inferred] Pin token/refusal layouts to CONTRACT.md: 16/12 bytes, LE u32 fields,
alignment 4. `Level {indent: size, attributes: bool}` scratch uses stride 16,
8-byte indent at offset 0, one-byte boolean at offset 8; padding unobserved.
Two arrays occupy 185,376 bytes before spills/ABI alignment. Scalar-only local
`State` and `LexOut` records are bundles of named locals, not heap cells.
The driver must assert the C layouts it actually borrows; no C layout is trusted
in the S3 theorem. Its stack-frame extent and entry availability are obligations.

[inferred] `toks[i] = Token {...}` checks the target index first, evaluates
all RHS fields in source order into temporaries, then performs four 32-bit
stores at `toks+16*i+{0,4,8,12}`. Reads snapshot the fields; local record
assignment copies scalars. Refusals similarly use three stores. No clone/drop,
allocator or owner descriptor mutation exists in the fragment IR. S3 may prove
paired/vector stores equivalent; S2 does not silently change store ordering.

[inferred] Every source index becomes an explicit bounds guard plus typed
load/store, including record field offsets. Arithmetic/cast/unwrap and clause
checks likewise remain in the frozen semantics with source trap sites. Entry
requires disjoint, aligned, nonwrapping regions and CONTRACT.md's capacities.
S3 may delete a check only with a kernel-checked proof that the current path's
entry facts and established invariants imply its condition; false checks retain
ordinary behavior. A source `assert` or successful golden is not that proof.
Prove reads use initialized prefixes, including all recovery/scratch paths.

### 128-bit lanes without another surface language

[inferred] Add ordinary Laser fallback functions in `fragment/lanes.lsr` over
`value type Lane128 = {lo: u64, hi: u64}`. Low input byte is the low byte of
`lo`. `load16` packs 16 checked byte reads; `store16` unpacks to a borrowed
byte buffer. Both check the entire 16-byte range before any access; folding
retains that guard and site, including its failure outcome and absence of partial
stores. Scalar definitions express splat/dup, byte eq/unsigned gt/ge
(00/FF results), and/or/bic/not, 16-byte table lookup (out-of-range -> zero),
constant byte extraction, per-byte right shift, two-vector `ext` and S1's
`shrn4` mask extraction. Table indices stay byte-valued; shifts/extract indices
are literals in the ranges enforced by `Fragment.lean`. No native SIMD claim
is made for the C fallback. The scalar lexer need not use lanes to finish S2.

[inferred] Only these exact, pinned helper definitions may fold to existing
lane primitives in IR: resolve checked declaration identity and validate the
normalized fallback body against the pinned body, never match a name alone.
A changed body refuses primitive folding with its location. Ship Lean lemmas
equating their extracted scalar fallback terms with the lane definitions for
all operands and admissible load/store addresses. This small library bridge
is an explicit non-identity elaboration; it does not prove parsing/extraction.
Ordinary user helpers receive ordinary scalar extraction, not special treatment.
Cost: fallback library, body validation, bridge lemmas and differential cases;
no parser, checker or ordinary C-emitter extension. If those lemmas do not fit
the lane budget, leave folding unavailable and record the vector surface as
unfinished; do not claim the entire §3.2 fragment pinned. New SIMD grammar
would instead be a directional panel question, outside this lane.

## 3. Frozen IR and its readable form

[inferred] Extend the embedding **one level above** `Showcase.Stmt`, in
`validator/Validator/Showcase/FragmentV1*.lean`. Reuse `Validator.Mem`, byte
order and the existing lane definitions; preserve S1's constructors and
theorems unchanged. New `FragmentV1.Program` has typed named virtual locals,
function declarations, layouts, entry-region bindings and structured statements.
This avoids pretending that a whole lexer already fits S1's `Fin 24` registers.

[inferred] Scalar values retain their source integer kind and checked meaning;
represent fixed words with `BitVec w`, with signed interpretation where needed,
and explicit predicates for the narrower `i53`/`size` ranges. Memory remains
byte-addressed; buffer identity/permissions/extent are explicit descriptors.
Loads/stores name the descriptor and byte offset, with separate guards;
effective-address arithmetic cannot wrap. A direct call creates only a fixed
semantic local frame with checked argument modes; its DAG bounds frame depth.
`inout` scalar/record places alias caller cells; borrowed buffers retain the
same region, never a copied list. No heap allocation is modeled by a call.

[inferred] Statements are typed scalar operations, moves, guards, scalar/lane
loads/stores, sequence, conditional, scalar switch/table, bounded while/range,
direct call, return and nearest-loop break/continue. Conditions may have a
fresh preparation block (loads/comparisons) on every test; short-circuiting
never evaluates a skipped operand. Execution returns normal/jump/return/trap
or model exhaustion. Exhaustion and malformed IR are never successful output.
Use a total fuel-indexed executable evaluator, recording memory accesses;
S2 executions supply sufficient budgets, without calling this a termination proof.

[inferred] The source-to-IR map is deliberately small:

| Surface | Frozen construct / visible elaboration |
|---|---|
| Typed literal, local, scalar assignment | Literal/move to typed local; stable source binding name plus unique scope ID. |
| Arithmetic, comparisons, `as`, integer `try_from`, scalar `Option` | Checked scalar op/cast; range-test/tag for fallible conversion; Option payload moves and guarded unwrap. |
| Integer wrapping/count methods, `.is_some/is_none`, buffer `.len()` | Range-aware scalar op, tag test, or descriptor-length local; no helper call or list traversal. |
| `b[i]`, `xs[i].field`, indexed assignment | Index/offset temporaries, bounds guard, LE load/store at declared width. |
| Plain record/tuple construction, copy, field | Scalar bundle moves; memory records expand to field loads/stores (§2). |
| `&&`, `\|\|`, `if` | Structured conditional and result local; no speculative loads. |
| Scalar `match`, threshold digits | Ordered switch; a contiguous literal-only switch may be a read-only table with explicit default. |
| Boolean predicate helper | Substituted comparisons/branches, with an inline source frame. |
| Other direct function / `inout` | Direct call with evaluated arguments and explicit places; return tuple of scalar components. |
| `while`, `for a..b`, clauses | Structured loop with condition preparation, saved bounds and clause guards. |
| `break`, `continue`, `return`, `assert` | Matching structured exit, return or guard with original site/code. |
| Exact pinned lane helper | Corresponding existing lane operation, with fallback-equivalence lemma (§2). |
| Scratch source parameters | Explicit entry binding to two fixed stack regions; no source declaration is invented. |

[inferred] Threshold data is an immutable 309-byte constant table, never an
owned Laser bytes literal evaluated during lexing. Keep ordinary source's
`threshold_digit` numeric match, with zero default. Its table abbreviation must
preserve every index/default and contain the reviewed digits; folding is not
permission to execute arbitrary compile-time code. S3 owns literal placement.

[inferred] Check the canonical constructor terms into
`showcase/lexer/fragment/ir/*.lean`, beside the `.lsr` sources. This **is** the
readable textual IR; there is no second custom parser/serialization as authority.
Print local names, widths, buffer names, field offsets, conditions, loop bounds,
call targets and source sites; use ordinary Lean definitions for shared terms.
Split modules at function boundaries under the source cap. No opaque host
function, arbitrary Lean callback or embedded executable may implement an IR op.
The driver resolves these modules using the pinned validator environment.

[inferred] The root term includes format version, source revision, semantic
module hashes, primitive-body identities, entry binding and layouts. Deterministic
regeneration is diffed and reviewed; it does not automatically replace the
specification. S3's theorem must quote this exact root constant and contract,
not accept an arbitrary program parameter. A hash is provenance, not proof.

[inferred] S3 obligations are now explicit: eliminate direct calls correctly;
realize stack regions; lower typed checks/clauses/exits and nested control flow;
relate virtual locals to registers **and spills** with an allocation checker;
extend instruction simulations for missing widths/operations; prove composition,
placement, access safety and termination through the decoded image words.
`Lower/Instructions.lean` reuses only the part it already proves. Neither the
new interpreter nor the old S1 step establishes these new obligations.

## 4. Producer: extraction, not an executable-code backend

[inferred] Add `laser fragment <pkg> --entry lex_spans --contract lexer-v1
-o <new-dir>` with the explicit entry profile binding `levels`/`saved` as above;
`--check <snapshot-dir>` regenerates temporarily and reports differences.
Emit versioned Lean terms and diagnostics only. No registers, instruction
selection, encoder, object file, executable, system compiler or loader is run.

[inferred] Put the Rust representation/checker/printer in
`crates/laser-native/src/fragment{.rs,/check.rs,/lower.rs,/print.rs}` and CLI
routing in `crates/laser-cli/src/{args.rs,commands.rs,fragment.rs,main.rs}`.
Consume checked syntax and `laser-sema::Tables` **before** existing native
lowering: `native::ir` does not retain the required source sites and already
makes ownership decisions this specification must display independently.
Reuse integer kinds and diagnostics; add no crate or dependency. Normal source
tests continue through the existing native lowerer and C emitter.

[inferred] Check the entry's entire static call closure, every branch and
referenced declaration. Reject unknown types, escaping/owned buffers, allocation
or other effects, unsupported builtins, cycles, missing loop bounds and bad
primitive bodies. Ordinary package checking precedes this; unreachable-to-entry
test scaffolding is listed as outside the artifact, never silently certified.
Use `E_FRAGMENT_TYPE`, `_EFFECT`, `_CONSTRUCT`, `_CALL`, `_BOUND`, `_PRIMITIVE`
under the `E_FRAGMENT_` prefix, with primary span, caller chain, offending type
or operation and an actionable ordinary-Laser rewrite. Collect independent
failures before exiting nonzero; never emit a partial successful specification.

## 5. Whole lexer coverage and storage invariants

[observed] The behavior to preserve is the frozen ladder subset, not current
exact2 HEAD: [`lexer/CONTRACT.md`](lexer/CONTRACT.md),
[`ladder/02-lexer/SPEC.md`](../ladder/02-lexer/SPEC.md), and the executable
`showcase/lexer/arm-c/laser/{lexer,scan,number}.lsr` pin the following details.

[inferred] Include all identifiers/vendor prefixes/hyphen lookahead; all
punctuation and longest matches; numbers with optional decimal/exponent;
quoted strings and all six accepted escapes; hex colors; nested template and
`${...}` scanning; comments; LF/CRLF and Unicode right trim; blank lines;
indent/dedent, attribute-only replacement, bracket reset keywords, final
dedents/eof; seven refusal IDs in order, recovery and the twentieth stop.
This is the entire §3.3 lexer core, not merely S1's identifier step.

[inferred] Bounded state, using CONTRACT.md's arguments (still proof obligations):

| State/storage | Bound and discipline |
|---|---|
| Input/cursor/line/column | `n <= 16_777_214`; logical positions stay within input, with bounded lookahead separately. Lines incl. eof `<= n+1`; columns `<= n+1 < 2^24`, so packing is checked u32 with a provable bound. Escape scanners may temporarily advance to `end+1`; never emit that as a span. |
| Indentation | Root plus at most 5792 active levels: `D(D+1)/2 <= n`. Two 5793-entry fixed regions hold levels and saved prefixes, including attribute flags. Initialize root; read/copy only initialized prefixes. Attribute replacement does not add depth. |
| Bracket depth, per-line seen/first/second, saved depth/count | Scalars bounded by consumed bytes/levels; saturate closing depth at zero. Save state before the line, restore as prescribed on refusal. |
| Template/expression frames | Use unfilled token-buffer records as in `arm-c/laser/scan.lsr`, no recursion. At template start `p`, at most `2p+1` prior records leave `>=2(n-p)` records; frames consume distinct bytes, at most `n-p`. Scratch and emitted prefix never overlap. |
| Tokens | Caller capacity `>=2n+1`, including eof. Suppress all subsequent token writes after first refusal, so recovery cannot repeatedly spend the token-bound charges. |
| Refusals and consumed | At most one per line, 20 slots; increment after checked write. At 20 return the refused line's LF endpoint or `n`; scan no later line. Otherwise `consumed=n`. |

[inferred] Keep recovery state even once token stores are suppressed; refusal
observation discards tokens, not indentation/depth decisions on following lines.
Restore the saved indentation, reset depth when a nonstructural token preceded
failure, otherwise restore depth. Recovery newline is part of logical recovery
even when no observable token store is needed. Prove the template scratch bound
also after refusals and the indentation bound under attribute replacement.

[inferred] Number refusal stays integer-only. Accumulate exponent digits only
while the previous accumulator is `<65536`, then ignore remaining digits;
the result is `<655360`, **not** saturation at 65536 or an exact huge exponent.
Track mantissa leading zeros/digits with bounded signed counters; zero never
overflows. Compare order `digits_before_point-leading_zeros+signed_exponent`
with 309; on equality compare all significant digits against
`T=2^1024-2^970`, zero-extending the shorter sequence. A late nonzero digit
can decide the result. Refuse iff exponent present and value `>=T`; no-exponent
overflow is accepted. `i64` suffices for the signed counters/order under `n`.

[inferred] Keep `project` in `showcase/lexer/common/src/project.rs` outside the
artifact: f64 conversion, unescaping, template delimiter removal, hex mapping,
messages and JSON. Do not use `semantics/Laser/Binary64.lean` to decide refusal;
its execution limits and exact-exponent interpretation are not this contract.

[inferred] No required lexical behavior currently needs closures or heap storage
given this representation. That is an expressibility assessment, not a proof.
If full templates, recovery or state cannot be implemented under these bounds,
stop and report the missing input cases and a scanning-only claim under §4's
S2 stop rule. Do not add allocation, tighten the input/nesting contract, move
refusals outside, or rename a partial scanner the full lexer. Failure of the
optional vector folding does not justify narrowing scalar lexer coverage.

## 6. What S2 must demonstrate

[observed] `crates/laser-cli/src/{lean.rs,lean_emit.rs}` and
`semantics/{README.md,Laser/Syntax.lean,Laser/Value.lean}` describe independent,
fuelled stage-0 differential execution over test closures, not `Fragment` IR.
Today `int_kind` admits only i53/i64/u8/size; `string.view`/`bytes.view` work
for inline iteration but are not general call-argument allowlist entries.
The arm-(c) run refused for u32 and `string.view` (6/6 affected). The original
28-test package run found Caps/host calls, JSON, templates and trace among the
three blocked closures. Eligible inventory is not executed equality.

[inferred] Extend **deep** stage-0 extraction/model/observation for the missing
integer widths and direct byte-view arguments; retain stored-view/view-result
refusals. Width changes include signed bit operations, shifts, ranges, casts,
wrapping/count operations and exact typed observation; changing only Rust's
allowlist is insufficient. Keep the independent stage-0 evaluator, no dispatch
to Pilot or to the new fragment interpreter. Shallow proof support is not S2.

[inferred] Preserve the 28 original test identities in 28 explicit projection
ports: 23 public goldens plus the five tests in `ladder/02-lexer/laser/tests.lsr`.
Port their lexer assertions to raw spans/refusals. The three mixed tests move
JSON/escaping expectations to `project` checks, replace the fake-I/O invocation
with the same bytes supplied directly, and remove benchmark tracing while
retaining its 40 iterations/1040-token assertion. Run unchanged original tests
under Pilot separately and report the native-wrapper refusals; native golden
projection is checked through the contract harness. This changes the literal “28 tests equal”
reading of LLP §4: the orchestrator must record/accept that clarification in
the covering stage record before declaring S2 done. Ports are not evidence
that unchanged host wrappers ran in Lean; implementing host semantics is deferred.

[inferred] Done when all of these hold, with revisions and actual counts recorded:

1. Ordinary `laser check`, Pilot tests and native C tests accept the new package;
   borrowed buffers retain capacity, and the timed C adapter's allocation/growth
   counters stay unchanged. Setup and projection remain visibly outside lexing.
2. All 32 public/withheld **goldens**, distinct from the sealed S5 corpus, pass
   through the shared `project`; raw records, refusal order and consumed endpoints
   also agree with the reference arm. Goldens alone cannot recover every raw span.
3. `laser verify showcase/lexer/fragment` reports 28/28 equal, zero divergent,
   unknown or refused for the projection ports; the separate unchanged-suite
   result and the port-to-original mapping are reported alongside it.
4. `laser verify ... --fragment` additionally runs the **frozen** constructor
   terms in Lean and compares the same core observations with Pilot/deep Lean.
   Its wrapper only prepares bytes/storage and reads outputs; it cannot lex in
   host code. Run every golden through this interpreter and shared `project`.
   Unknown budgets, missing tests and stale source/IR hashes fail completion.
5. Directed cases cover all widths/short-circuit guards, both sides and exact
   equality at T, far significant tails, exponent-cap counterexamples above
   65K digits, deep templates, attribute replacement/recovery, UTF-8 trim, all
   kinds/IDs and early-stop accounting. Compare fallback lanes to IR lanes.
6. Deterministic regeneration matches the reviewed snapshot; Lean checks its
   types/well-formedness and fallback bridge lemmas, existing S1 theorems still
   build, headline axioms contain only the permitted standard three. No `sorry`,
   added axiom or `native_decide`. Kernel execution tests are not the S3 theorem.

[inferred] Run these opt-in checks asynchronously as needed, never add a gate.
Run `npm run check` after integration; its tracked-file scope requires the
orchestrator to stage the new files and rerun it. This lane does not stage.

## 7. Dispatch plan

[inferred] Estimates are agent time, each at most two hours; stop with concrete
blockers at the budget, not an unfinished component reported as done. No lane
may start S3's backend work. Share this document's interfaces before dispatch.

| Lane / budget | Files and deliverable | Dependencies and verification |
|---|---|---|
| A: executable IR, 110 min | `validator/Validator/Showcase/FragmentV1*.lean`: typed locals, regions, scalar/call/control semantics, access observations, reuse existing lanes; direct semantic cases. | Starts immediately. Verify width/trap/loop/call-mode cases, exhaustion distinctions, conservative reuse of S1; `lake build` and semantic tests. No allocator or word lowering. |
| B: producer, 120 min | `crates/laser-native/src/fragment*`, CLI `args.rs`, `commands.rs`, `main.rs`, new `fragment.rs`: closure checker, term printer, entry profile, snapshot comparison. | Develop in parallel with A against §3's interface; finish after A. Verify ordinary-C compatibility, every refusal category including unreachable branches/cycles, deterministic terms and Lean elaboration. |
| C: scalar lexer, 120 min | `showcase/lexer/fragment/{package.json,lexer.lsr,scan.lsr,number.lsr,tests.lsr}`, C adapter/build integration using the existing common harness. Full core plus 28 projection ports and identity mapping. | Parallel with A/B; no dependence on vector folding. Verify check, Pilot/C tests, all 32 goldens, raw reference identity and allocation counters. Reuse arm (c)'s algorithms, not its implementation as a second oracle. |
| D: verification bridge, 120 min | CLI `lean_emit.rs`, `lean.rs` and tests; `semantics/Laser/{Syntax,Value,Primitives,Observe}.lean`, `semantics/README.md`; new fragment runner module for `verify --fragment`. | Width/view work starts beside A/B/C; end-to-end comparison waits for them. Verify signed/unsigned boundaries, argument loans, typed observations, 28 ports, Lean-IR golden execution; keep the two evaluators independent. |
| E: lanes and freeze, 120 min | `fragment/lanes.lsr`, `validator/Validator/Showcase/FragmentV1LaneBridge.lean`, producer's pinned-body cases, reviewed `fragment/ir/*.lean`, stage record in LLP 0002.003. | Facade starts in parallel with A–D; prove bridge after A/B, freeze after C/D. Verify all operands via bridge lemmas, differential cases, snapshot identity, S1 rebuild and final gates. Coordinate pinned-body handoff with B; no concurrent edits to its checker. |

[inferred] A/B/C are the first three coding lanes if the fleet limits
concurrency; D then E fill freed slots. D's model work and E's facade can
overlap unfinished C. Integration is sequential: accept the §6 test-gate
clarification, finish all scalar checks, add validated lane folding, review and
freeze IR, record evidence. A vector-bridge budget miss leaves that item open.

## 8. Design-lane milestones

[observed] UTC readings from `date -u`: start `2026-10-24T22:24:11Z`;
reading done `2026-10-24T22:29:22Z`; first draft complete
`2026-10-24T22:33:15Z`. End reading and repository-check result are included
in the lane report. Only this document is changed here.
