# Laser stage 0 semantics

This is an independently executable Lean 4 model of handle-free value test
closures, extracted from checked Laser source. It is differential
evidence, not a verified checker, compiler, or proof of program correctness.
The definitions follow LLP 0001.002 §§4–7, 8.2, 10, 12 and LLP 0001.018
§§3.8, 3.13; fixtures supply executable boundary cases. Pilot supplies the
observation format and trap-code vocabulary, not the evaluation algorithm.

```sh
export PATH="$HOME/.elan/bin:$PATH"
cd semantics
lake build
lake env lean --run Tests.lean
cd ..
cargo build -p laser-cli
mkdir -p semantics/.generated
./target/debug/laser lean examples/key_encoder -o semantics/.generated/Key.lean
(cd semantics && lake env lean --run .generated/Key.lean)
./target/debug/laser verify examples/key_encoder --human
scripts/verify-corpus.sh > semantics/.generated/corpus.jsonl
```

`laser lean <pkg>` writes a Lean module to stdout. `-o <new-file.lean>`
creates a file, refusing to overwrite an existing file. The output imports
`Laser`, defines `program : Laser.Program`, and provides `main` to print
verdicts. The source revision and extraction scope are in the module.
`laser verify <pkg>` incrementally builds the library, emits a temporary module,
runs it with `lake env lean --run`, runs the same test blocks under Pilot,
and prints test counts for equal, divergent and unknown verdicts, retaining
the first differing verdict, or `equal` and the test count.
Package status ranks `divergent` above `unknown` above `equal`: an observed
difference remains divergent even when another test exhausts a model budget.
Per-test counts retain both outcomes, and the corpus summary uses this same
precedence. The first differing verdict may itself be unknown.
A mismatch keeps its module in `.generated/` for reproduction. Lake is found
in `~/.elan/bin` or on PATH. No external Rust crates or Lean packages are used.

The extraction boundary is **all test blocks and their transitive direct-call
closure**. Package checking still runs first. Uncalled functions, including a
benchmark `main` that uses host I/O, are not executed or certified. Packages
without tests are refused, rather than reported equal on zero observations.
Run-only conformance fixtures therefore count as refused. An unsupported
construct in any reachable branch is `E_UNSUPPORTED`, even if the branch
would not execute. `laser check` and ordinary Pilot execution retain their
existing supported language; this command does not globally fence them.

On extraction refusal, `lean-refusals` records the package's test count and
counts affected test closures per construct. Reasons can overlap; a helper
shared by multiple tests counts once per closure. The scanner probes reachable
expressions and statements after an earlier refusal, so these are observed
blockers, not a claim that removing them is sufficient. Execution remains
package-wide: a refusal means no tests in that package were compared.

The model includes i53/i64/u8/size, checked arithmetic and casts, bool, UTF-8
strings and immutable bytes, owned lists, tuples, payload enums and ordering,
nominal value records (including recursive enum/record payloads), field places
and record patterns,
Option/Result, strict and short-circuit operators, patterns and guards, lexical
bindings and assignments, list-index places, if/match, range/list/byte loops,
return/break/continue and labeled jumps, executable loop invariants and loop/function
decreases measures, direct functions with inout, propagation, assertions and
test isolation. Builtins are explicitly allowlisted in `lean_emit.rs`.
Readonly view parameters are modeled by immutable snapshots under call loans;
stored views, view results, resource-handle APIs, other integer widths,
f32, function values, closures, generics on user functions,
capabilities and regions remain core refusals. Identity objects, tasks/channels,
unsafe and extern are reported as outside the semantics.
No accepted operation dispatches back into Pilot.

Place iteration uses the collection snapshot read before the loop. Assignments
to a strictly deeper element or field are non-structural and may overlap its
iteration reservation; replacing the iterated place or an ancestor still traps
`E_ITER_INVALIDATED`. List push/extend/pop and inout argument preparation are
structural, including when their place is deeper than the iterated collection
(LLP 0001.002 §§5, 8.3). Other shared/exclusive loans still restrict writes.
Call reservations restore the pre-call loans on any exit from argument
preparation, including ownership transferred by inout forwarding. Mutators
validate receiver existence before evaluating arguments (LLP 0001.002 §15)
and re-read it afterwards before writing the updated list.

Slice 3 adds string concat/is_empty/prefix/suffix/split/repeat, list
pop/last/extend and string-list join, plus integer-only `i53.try_from`.
Empty string separators split at Unicode scalar boundaries. Non-string join
Display, floating point, JSON printing, templates and trace calls remain
explicit refusals. Repeat output above one million bytes is model `unknown`,
not a guessed allocation trap. Value-record assertion operands project to
field-name objects using the same bounded evidence requirement as other
values. `corpus/value_records.lsr`, `lexer_text_lists.lsr`, and
`recursive_records.lsr` retain Pilot verdicts; `loop_refusals.lsr` preserves
the remaining fences without conformance goldens.

Files:

- `Laser/Syntax.lean`: checked AST; declaration identities are resolved by Rust.
- `Laser/Value.lean`: values, comparison, UTF-8 validation, named trap outcomes.
- `Laser/Binary64.lean`: [inferred] Draft exact decimal/binary64 model and formatting.
- `Laser/Primitives.lean`: independent exact arithmetic and library operations.
- `Laser/Store.lean`: lexical environments, indexed places, access reservations.
- `Laser/Eval.lean`: total, fuel-indexed big-step interpreter over that store.
- `Laser/Observe.lean`: portable per-test JSON verdicts.
- `Tests.lean`: direct semantic boundary checks, including unknown exhaustion.
- `DIVERGENCES.md`: unresolved specification/implementation differences.

Portable test records have `kind`, `revision`, `name`, `status`, `code`, and
`values`, `result`, `span`, and `assertion`. Passed records have a typed final
`result`, with null code/span/assertion and an empty operand list. A failed assertion or specification check has
`E_ASSERT_FAILED`, `E_INVARIANT_FAILED`, or `E_DECREASES_FAILED` and its predicate value, or its two top-level strict binary
operand values, evaluated once. Pilot records dedicated positional operand
snapshots, selected by checked AST node identity at the predicate's evaluation
depth; recursive occurrences cannot replace an outer operand. These slots are
independent of its bounded diagnostic subexpression trace. Messages and physical resource
ids, timing, and retirement traces are outside this projection. Logical resource
open/close events are compared in order, renumbered by opening order within each
test (excluding the test runner’s root task resource). Capture
truncation that prevents comparison is `unknown`, never equality. A test
returning Err fails without assertion values. Unknown fuel exhaustion and
invalid embeddings cannot count equal. The default limits are 10 million
expression steps, one million recursive fuel, and 128 function frames; these
are model execution bounds, not a termination theorem or portable resource
contract. Pilot bounds assertion inspection; the semantics exposes full values.
Truncation that prevents operand comparison cannot establish equality.

`verify-corpus.sh` is for the async lane, separate from `npm run check`. Its
JSONL log records HEAD, a dirty-worktree flag, per-package source revisions,
refusal reasons, the first mismatch and counts. A dirty run is evidence for the
working tree, not for an uncreated commit: the orchestrator must rerun it after
committing to attach clean evidence to that commit. It counts packages/fixtures
as embedded/refused/outside/equal/divergent/unknown and separately counts equal test verdicts.
The script exits nonzero for divergences, unknown runs, or harness errors.

Round 2 regression programs live in `corpus/`. `assertion_occurrences.lsr`,
`indexed_iterator.lsr`, and `remainder_min.lsr` agree with Pilot, including
failed assertions and the overflowing quotient. `inferred_view.lsr` is refused
with `E_UNSUPPORTED` naming the stored view; inferred binding types and function
results are searched recursively. `nested_view_binding.lsr` and
`nested_view_result.lsr` retain the checker's aggregate-view refusals.
`owned_slice.lsr` covers the review's `xs.slice(0, 1)` spelling: in this branch
it returns an owned `List<T>` and agrees; `xs[0..1]` is the inferred-view case.
`frame_budget.lsr` and `finite_frame_budget.lsr` produce model `unknown` against
Pilot's stack trap and pass respectively. No specification-defined language
stack trap is modeled by this slice.

Slice 3 review regressions add `temporary_fields.lsr` (Pilot passes for both
reviewers' field chains, temporary iteration and borrowed arguments) and
`mutation_argument_exit.lsr` (Pilot passes for `continue` inside push/extend
arguments). `divergence_with_unknown.lsr` originally retained D1 while pinning
package-status precedence with a passing Pilot recursion test that the model
cannot finish within its frame budget. Extractor/inventory tests in
`crates/laser-cli/src/lean/tests.rs` preserve Pilot passes for unsupported
shorthand float payloads, constants, function values and fake capabilities;
these remain explicit extraction refusals.

The final review adds `call_argument_exit.lsr` (shared/exclusive argument loans,
continue/break and forwarded-loan restoration), `iteration_assignment.lsr`
(field/element and compound writes over snapshots, plus invalidating whole-place,
ancestor, structural and inout writes), and `mutator_receiver_order.lsr`
(missing push/extend receivers precede argument traps and control exits).
These cases match Pilot. D1 was subsequently decided under LLP 0007 P59;
its assignment-order witness now agrees.

Slice 4 — Draft, 2026-10-23

[observed] Contracts now embed entry predicates, individually identified `old`
operands, a distinct synthetic result binding, and exit predicates. Entry guards
precede snapshots; successful ordinary returns and explicit returns check exit
guards. False guards produce `E_CONTRACT`; traps evaluating a predicate keep
their own code. Immutable value snapshots are retained across nested calls.

[observed] Synchronous user resources have separate logical storage, close
methods and a closed bit. `using` and checked cleanup bindings close in reverse
order on ordinary exits, return, break, continue and Result propagation. Fatal
traps skip cleanup; a failing close stops older cleanup. Explicit close keeps
its Result; implicit refusal produces `E_RESOURCE_UNCLOSED`. The observation
relation includes ordered logical resource events, excluding allocation IDs.
Task/scope resources remain outside the core. No effect/retirement theorem is
claimed by these executions.

[observed] Nominal wrappers and the conformance fixtures’ refinement constructors
embed their checked predicate with a synthetic self binding. `try_new` returns
None on a false predicate, `new` traps `E_REFINEMENT`, and `inner` extracts the
representation. Assertion operands retain nominal record fields.

[inferred] `Binary64.lean` independently defines exact decimal parsing,
round-to-nearest-even encoding (including gradual underflow and signed zero),
IEEE comparisons, arithmetic and shortest round-tripping decimal digits,
expanded without exponent notation for Display. Number stays an immutable
lexeme record; its conversions and constructor are modeled. This is a Draft
executable definition, not a proved binary64 library. Decimal runtime inputs
longer than 10,000 bytes are model unknown; very large exponents are bounded
using the mantissa-length limit. Other float/library operations remain refused.
The fractional `i53.try_from` policy was decided for exact conversion under
LLP 0007 P62, pending ratification; this worktree still awaits lane-d2: see D2.

[observed] On refusal, the inventory separates eligible closures (`embedded`),
missing core closures (`refused`) and closures using excluded constructs
(`outside`). A closure with both kinds of reason counts in both refused and
outside; these counts are non-exclusive. At package level any refused core
closure takes precedence over outside; both counts and all reasons survive in
the inventory. The async corpus runner uses the same package precedence.
Reasons still overlap. Eligible counts are extraction eligibility, not execution
or equality: a mixed package is still not executed. For packages without test
blocks, inventory scans source function closures for exclusions; no supported
function is counted as an embedded test. `laser verify` prints status `outside`
without an E_UNSUPPORTED refusal defect only when no core closure is refused. Ordinary checker
errors continue to precede extraction.

[observed] Assertion projection follows the checked operand types through
records, tuples, lists and enum payloads. Ordinary record fields named `id`,
`generation`, `fields` or `open` remain data. The Number/resource projections
are selected by type, including nested Option/Number operands.

[observed] Slice 4 round 2 checks both adjacent decimal candidates at each
precision, preserving nearest/ties-even selection among round-tripping
candidates. Checked float literals canonicalize leading zeroes separately from
strict JSON Number grammar. Number conversion outcomes differ by API: rejected
JSON lexemes trap in `to_f64` and return `Err(JsonError.Inexact)` in `to_i53`, as
Pilot does. Builtin `old` nodes come only from checked contract metadata;
resource close lowering requires the resource's designated method identity.

[observed] Resource assertion JSON uses the logical store's closed state,
including nested handles, captured at assertion failure. Model equality compares
resource ids. Repeated model close returns unit, matching Pilot regardless of
the close method's declared return type. It charges steps/frames and skips the
method body; recursive closes share the
128-frame bound. Today's checker rejects the reviewers' identity, closed-handle,
double-close and unclosed plain-binding examples before extraction. Direct Lean
checks cover those definitions without claiming differential agreement for
rejected programs. Assertions remain fatal traps with no Laser cleanup, under
LLP 0001.002 §10; the new corpus case agrees with Pilot's open-only trace.

[observed] Float assertion operands project recursively to JSON strings using
Pilot's `f64::to_bits()` and the model's exact bit representation. Comparison
preserves signed zero and NaN sign/payload. Human messages retain Display.
`corpus/float_evidence.lsr` pins tuple operands; `corpus/verify_round2` includes
the NaN propagation divergence recorded in DIVERGENCES.md.


## Draft stage 1a — shallow functions and proof attempts

[observed] `laser lean --shallow <pkg> [-o <new-file.lean>]` emits named
fuelled Lean functions over `Value` and explicit `Store` state, with `Outcome`
carrying Pilot trap codes. Bodies use `Laser.Shallow` and the shared
value/store primitives; they do not call `Eval` or interpret `Expr` values.
Direct calls, argument loans and mutation are explicit. The deep program is
retained solely as a validation witness. Admission checks every function,
including uncalled bodies, and refuses constructs outside the deep slice.

[observed] Every emitted test has a native-decision-checked equality between
its shallow and deep open-block outcomes, top-level cells, environments,
loans and active function measures. The scoped test wraps that same open-body definition. Integer kinds, enum names,
returned values, failed-assertion operands and traps are compared without JSON
normalization. Invalid states and budget exhaustion fail validation. This is
corpus evidence, with Lean's code generator trusted; general construct
adequacy theorems and the Rust source bridge remain unproved.

[observed] Before promoting any obligation, `laser prove` also runs the exact
Lean-vs-Pilot per-test comparison used by `laser verify`. Divergent, invalid,
unknown or missing test observations make the profile `unsupported` and block
every promotion, including sidecars. Evidence retains `PilotComparison.lean`,
the comparison verdict and the first differing test and observations. Promotion
rests on that agreement and on the tests' coverage: **code no test runs is not
compared**. Deep/shallow self-agreement alone is insufficient.

```sh
./target/debug/laser lean --shallow examples/key_encoder -o semantics/.generated/ShallowKey.lean
(cd semantics && lake env lean .generated/ShallowKey.lean)
./target/debug/laser prove examples/key_encoder
```

[observed] `laser prove` creates a fresh `semantics/.generated/prove-*/`
directory with an unpredictable random name using atomic mkdir and owner-only
permissions. An existing path is refused. It keeps the validated `ShallowProgram.lean` and `.olean`, one
editable `ObligationNNN.lean` with a `sorry` per obligation, each tactic attempt
and its log, a separate sorry-free `*-proved.lean` for successful attempts,
and `evidence.jsonl`. No prior report or compiled artifact is reused. Each
record keys the source revision, executable, Lean sources/toolchain and
external specifications. Old directories are historical evidence, not a cache.

[observed] The ladder tries `grind`, `omega`, `bv_decide?`, then `simp` over
the prelude, with 20,000 heartbeats and a ten-second process limit per attempt.
Validation gets 180 seconds. A successful SAT rung must save exactly one candidate-specific LRAT file; the
runner constructs `bv_check` from that path. It never reads tactics from logs.
With no certificate it tries the fixed `bv_normalize` tactic, which is replayed
before retaining a proof artifact. `InspectProof.lean`, in a separate process
with imported elaborator extensions disabled, replays every declaration added
since `ShallowProgram` through Lean's kernel before traversing dependencies.
Unsafe and partial additions are refused. It checks that the theorem type is
exactly the designated `goal`; missing dependencies and any inspector stderr
are tool failures.
The evidence records the elaborated value of `goal : Prop`, including for an
open sidecar; the literal name `goal` is not a proposition report.
Sidecar printing and notation cannot supply audit results. Lean 4.34.1 replay introduces
a fresh `obligation._native.bv_decide.ax_*` for `Reflect.verifyBVExpr`;
this is accepted only after certificate replay, with a named code-generator
assumption. Sidecars cannot declare axioms or executable elaboration commands.
`Lean.ofReduceBool` and `Lean.trustCompiler` are accepted only for replayed
SAT certificates, with the same named native-checker assumption. `sorryAx` and other unknown axioms cannot become proof evidence. Automation uses zero agent tokens. The
`agent-with-proof-corpus` hook is named in the evidence and is not implemented.

[observed] Inside annotated loops, supported scalar/byte-list trap sites and
loop-body `no_trap_from` obligations state the actual emitted source term over
a store with named typed-read, invariant and condition premises. They do not
prove those premises propagate from the function entry or to every body site.
Unsupported entry shapes remain templates (`statement: null`, `template: true`). Numeric intervals are metadata,
not source-site propositions: primitive side conditions alone cannot establish
source safety. Contradictory intervals are marked `unreachable-by-bounds` and
skip the ladder. For future populated numeric statements the generated module
checks interval consistency with Lean's `decide` before proof search.
Site hypotheses cannot cross any nested `while`, `for` or `loop` back edge.
Every reused head fact also requires a pure head expression and a prefix with
no writes to its variables and no calls. Equal-text facts retain distinct
source names. Body statements requiring `h_frame` remain templates when a
referenced cell may have an enclosing iteration or argument/view loan; any
emitted frame is an open assumption, not an established program-point fact.
A concrete frame witness certifies only consistency of the hypotheses.
Trap sites whose own subexpressions contain writes or calls remain templates.
Safety admits fuel-indexed loop exhaustion, but rejects fixed frame/step and
other model limits. Operand-bound assumptions appear only with operand premises.
Function/profile status composes every obligation and retains all open
assumptions. Conditional successes are `proved-under`, never unqualified
`proved`. Model-only countermodels are not defects: `counterexample` requires
an existing source test to fail and replay under Pilot.

[observed] Source clauses generate establishment (a completed source prefix),
preservation (a completed normal/jump iteration), measure nonnegativity, and
strict descent between active heads. Invariants/conditions are named premises
for preservation and body safety, never a premise assuming establishment.
Missing typed prefixes, for-loop successor bindings, recursive-call relations
and termination proofs remain templates. No invariant is invented and no
fuelled proof is called total. An empty obligation set is `unknown`.
Contracts/`old`, schema-generated codecs, footprints and bounds without a
validated translation are explicitly unsupported. The source's existing finite tests also get obligations;
they are distinct from universal contracts or properties.

[observed] A package may supply `proofs/*.lean` files. Each starts with
`import ShallowProgram`, defines `goal : Prop`, and contains declarative specification definitions only.
A trusted Lean parser loads the same compiled `ShallowProgram` environment as
the specification compilation, and accepts only `def`, `abbrev`, `structure`, `inductive`,
and `open` commands after the single import. Proof terms, deriving handlers,
attributes/modifiers, declarations under `obligation`, and all other commands
(including `run_cmd`, `run_meta`, macros, notation and simprocs) are refused.
Lean's parser handles comments, strings and Char literals; no token scanner is used. The runner
adds the proof hole using a qualified constant, runs the same ladder and
audits the resulting compiled theorem. Accepted sidecar declarations are
listed as assumptions by comparing the separately compiled specification module
with `ShallowProgram`; theorem auxiliary declarations are excluded by that
module boundary. Proofs depending on a shallow `fnN` absent from the emitted
`program.functions` inventory are unsupported. Validation evidence is per-test,
with no general function adequacy claim. Non-UTF-8 filenames return a descriptive error.
Unique source function names get `source_<name>` and `params_<name>` aliases;
unique source enum names get `family_<name>`. The key encoder's
`proofs/RoundTrip.lean` is an explicit partial round-trip specification over
typed lists, every `i64`, and UTF-8 strings, with an explicit portable-size
bound on the completed encoding. Statement review and its
induction are still human work. These files are proof inputs, not new Laser
syntax. Exit 0 means fully proved, 1 means open/conditional/refuted claims,
and 2 means an unsupported profile or a tool failure; read the evidence for
the distinction.

[observed] Trap-site collection includes assertions and numeric operations in
source tests, trapping integer builtins, index sites, plain/compound assignments,
and access obligations for user calls with inout arguments. Test indices follow
the emitter's source order. Reproducible failures record `replay_argv` to preserve
argument boundaries. Attempt outcomes distinguish `proof-search-failed`,
`timeout`, and `tool-failure`; elaboration/import errors mark the obligation
unsupported and produce exit 2.

## Stage 1a final fix round — 2026-10-24

[observed] The merged deep model retains slice 4 contracts/old snapshots,
resources, refinements, f64/Number and overlapping outside/core inventory.
Shallow extraction explicitly refuses contracts/old, resource and nominal values,
refinements, floats/Number and user impls. Inline string/bytes `.view()` iteration
is supported in both embeddings, with retained immutable byte snapshots; stored views and view results remain refused.

[observed] The corpus runner checks the three named frame-budget negative
controls against exact model unknown reasons, Pilot outcomes and counts. It
reports them as `expected_unknown`, never as equal packages. Any changed
control, other unknown, divergence or harness failure still exits nonzero.

### Executable clauses — 2026-10-24

[observed] P60 loop invariants establish before a while condition and after each
for binding, then preserve on normal and all jump exits before routing labels.
Returns and traps skip preservation. Measures run only at active heads, with
nonnegative strict descent from the previous active head. Final false while
conditions and empty for loops do not evaluate a measure. Function measures run
after requires and before old snapshots, compare the nearest active frame with
the same function identity (including indirect recursion), and restore the stack
on every exit. Independent executions start afresh.

[observed] `corpus/specification_clauses.lsr` and `specification_traps.lsr`
exercise both trap codes, positional strict/short-circuit evidence, while and
for/range/list/byte ordering, fresh bindings, normal/break/continue/return/trap
exits, condition-generated jumps, nested labels and direct/indirect recursion.
Deep/Pilot observation comparison and shallow/deep decision validation are
separate checks. General construct adequacy and source correspondence remain
open. See the dated walkthrough in LLP 0002.001 for per-obligation evidence.

## Observation and promotion hardening — 2026-10-24

[observed] Differential observations now include each test's exact typed final
value, the byte span `[file_index, start, end]` of a trap, and the failed
assertion/clause's span. Final values retain integer kinds, binary64 bits,
nominal families and constructor identities. Missing, unsupported or bounded
Pilot snapshots produce `unknown`; they cannot agree even with identical
unknown model output. Range equality compares kind, both endpoints and the
inclusive flag. Unsupported structural ordering returns `invalid`.

[observed] Every proof obligation carries `coverage`. Trap/access sites require
performed operations, separately recorded from span entry; parent operations
skipped by operand control flow do not count. Loop preservation, strict decrease
and termination require a completed body/back edge, including a matching continue.
Entry establishment remains covered on zero-trip loops. Properties use the
kernel-replayed goal's `fnN` dependency identities and their static callee closure,
with no file-span ownership. Every required source function must run under Pilot.
Uncovered obligations are unsupported and cannot promote. Failing source tests
replayed exactly are `covered-by-replay`; uncalled static branches do not weaken
a replayed counterexample. Boolean assertion evidence includes the zero-based
left-to-right index of the last false evaluated leaf, plus all false-leaf indices; skipped leaves retain their
indices. Strict contract and refinement predicate failures carry operand pairs.
This conservative dynamic fence still establishes no general input/path coverage
or extraction adequacy. A refused shallow translation remains the reported
reason, with comparison status `refused`; it is never presented as a divergence.

[observed] Lean-dependent Rust proof tests build their prelude targets once
before importing them. A prior `lake build` is no longer a prerequisite for
`cargo test --workspace`. The dated stage-plan section records a run starting
from `lake clean` and the key encoder's new proof profile.
