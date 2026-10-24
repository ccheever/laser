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
return/break/continue, direct functions with inout, propagation, assertions and
test isolation. Builtins are explicitly allowlisted in `lean_emit.rs`.
Readonly view parameters are modeled by immutable snapshots under call loans;
stored views, view results, identity-bearing values, other integer widths,
floats, function values, closures, contracts, generics on user functions,
resources, capabilities, async, regions and foreign code are refused.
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
- `Laser/Primitives.lean`: independent exact arithmetic and library operations.
- `Laser/Store.lean`: lexical environments, indexed places, access reservations.
- `Laser/Eval.lean`: total, fuel-indexed big-step interpreter over that store.
- `Laser/Observe.lean`: portable per-test JSON verdicts.
- `Tests.lean`: direct semantic boundary checks, including unknown exhaustion.
- `DIVERGENCES.md`: unresolved specification/implementation differences.

Portable test records have `kind`, `revision`, `name`, `status`, `code`, and
`values`. Passed records have no code or values. A failed assertion has
`E_ASSERT_FAILED` and its predicate value, or its two top-level strict binary
operand values, evaluated once. Pilot records dedicated positional operand
snapshots, selected by checked AST node identity at the predicate's evaluation
depth; recursive occurrences cannot replace an outer operand. These slots are
independent of its bounded diagnostic subexpression trace. Messages, source spans, resource
ids, timing, and retirement traces are outside this projection. Capture
truncation that prevents comparison is an error, never equality. A test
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
as embedded/refused/equal/divergent and separately counts equal test verdicts.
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
arguments). `divergence_with_unknown.lsr` keeps D1 unresolved while pinning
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
These cases match Pilot; D1's assignment validation order remains undecided.

## Draft stage 1a — shallow functions and proof attempts

[observed] `laser lean --shallow <pkg> [-o <new-file.lean>]` emits named
fuelled Lean functions over `Value` and explicit `Store` state, with `Outcome`
carrying Pilot trap codes. Bodies use `Laser.Shallow` and the shared
value/store primitives; they do not call `Eval` or interpret `Expr` values.
Direct calls, argument loans and mutation are explicit. The deep program is
retained solely as a validation witness. Admission checks every function,
including uncalled bodies, and refuses constructs outside the deep slice.

[observed] Every emitted test has a native-decision-checked equality between
its shallow and deep open-block outcomes, top-level cells, environments and
loans. The scoped test wraps that same open-body definition. Integer kinds, enum names,
returned values, failed-assertion operands and traps are compared without JSON
normalization. Invalid states and budget exhaustion fail validation. This is
corpus evidence, with Lean's code generator trusted; general construct
adequacy theorems and the Rust source bridge remain unproved.

```sh
./target/debug/laser lean --shallow examples/key_encoder -o semantics/.generated/ShallowKey.lean
(cd semantics && lake env lean .generated/ShallowKey.lean)
./target/debug/laser prove examples/key_encoder
```

[observed] `laser prove` creates a fresh `semantics/.generated/prove-*/`
directory. It keeps the validated `ShallowProgram.lean` and `.olean`, one
editable `ObligationNNN.lean` with a `sorry` per obligation, each tactic attempt
and its log, a separate sorry-free `*-proved.lean` for successful attempts,
and `evidence.jsonl`. No prior report or compiled artifact is reused. Each
record keys the source revision, executable, Lean sources/toolchain and
external specifications. Old directories are historical evidence, not a cache.

[observed] The ladder tries `grind`, `omega`, `bv_decide?`, then `simp` over
the prelude, with 20,000 heartbeats and a ten-second process limit per attempt.
Validation gets 180 seconds. A successful SAT rung must save and replay its
suggested `bv_check` certificate; normalization-only `bv_normalize` is replayed
before retaining a proof artifact. `InspectProof.lean`, in a separate process
with imported elaborator extensions disabled, traverses actual compiled kernel
declarations and checks that the theorem type is exactly the designated `goal`.
Sidecar printing and notation cannot supply audit results. Lean 4.34.1 replay introduces
a fresh `obligation._native.bv_decide.ax_*` for `Reflect.verifyBVExpr`;
this is accepted only after certificate replay, with a named code-generator
assumption. Sidecars cannot declare axioms or executable elaboration commands.
`Lean.ofReduceBool` and `Lean.trustCompiler` are accepted only for replayed
SAT certificates, with the same named native-checker assumption. `sorryAx` and other unknown axioms cannot become proof evidence. Automation uses zero agent tokens. The
`agent-with-proof-corpus` hook is named in the evidence and is not implemented.

[observed] Trap-site and `no_trap_from` obligations are templates
(`statement: null`, `template: true`) until the actual source operands/term
are related to a typed reachable entry store. Numeric intervals are metadata,
not source-site propositions: primitive side conditions alone cannot establish
source safety. Contradictory intervals are marked `unreachable-by-bounds` and
skip the ladder. For future populated numeric statements the generated module
checks interval consistency with Lean's `decide` before proof search.
Function/profile status composes every obligation and retains all open
assumptions. Conditional successes are `proved-under`, never unqualified
`proved`. Model-only countermodels are not defects: `counterexample` requires
an existing source test to fail and replay under Pilot.

[observed] Every loop gets open establishment, preservation and termination
templates. No invariant is invented and no fuelled proof is called total.
Contracts/`old`, schema-generated codecs, footprints and bounds without a
validated translation are explicitly unsupported. Parser/checker/Pilot
behavior is unchanged. The source's existing finite tests also get obligations;
they are distinct from universal contracts or properties.

[observed] A package may supply `proofs/*.lean` files. Each starts with
`import ShallowProgram`, defines `goal : Prop`, and contains declarative specification definitions only.
Axioms, proof lemmas, attributes, notation/macros, native execution overrides
and executable commands are refused with a descriptive error. The runner
adds the proof hole using a qualified constant, runs the same ladder and
audits the resulting compiled theorem. Accepted sidecar declarations are
listed as assumptions. Non-UTF-8 filenames return a descriptive error.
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
