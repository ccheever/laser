# S6 bounded pilot

**Status:** Draft measurement, not an audit promotion  
**Author:** Codex, lane sc-s6pilot  
**Date:** 2026-10-27 UTC  
**Scope:** `ident_end`, `emit`, and the four identifier callees

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — price S6 before allocating the full stage. -->

[observed] Both requested normal-completion headlines are kernel checked:
`S6.Pilot.ident_end_refines_surface` and `S6.Pilot.emit_refines_surface`.
Each prints exactly `[propext, Classical.choice, Quot.sound]` through
[`S6/Axioms.lean`](S6/Axioms.lean). Eight printer equalities cover the six
functions plus the `Token` and `State` declarations. The independent byte/token
checker passes 8/8 comparisons and 37/37 normalization/mutation regressions (36 after fix round 1; the orchestrator added an exact-marker regression in fix round 2).

[observed] This does **not** remove the front end from the whole lexer's trusted
base. The other sixteen functions and the whole-program composition are absent;
no existing audit, specification, frozen IR, or `validator/` proof was edited.
The initial pilot added `validator-s6/`; fix round 1 edits only that package.
Nothing was staged or committed.

## Boundary and exact statement

[observed] The headlines quantify over an existing IR function-entry frame,
actual byte memory and initialized-byte predicate, parameter values, and any IR
budget returning normally. They **conclude an actual finite source derivation**,
matching returns, every memory byte and every initialized bit. `emit` additionally
compares all eight scalarized `State` fields with the resulting source record.
There is no source-completion premise. See
[`IdentRefinement.lean`](S6/IdentRefinement.lean) and
[`EmitRefinement.lean`](S6/EmitRefinement.lean).

[observed] The domain is the inherited helper contract, rather than arbitrary
raw frames. Identifier entry requires `FrameReady`, `Source`, matching inputs,
`start <= limit <= a.n`. Emit entry requires `FrameReady`, `Tokens`, matching
inputs, `LexState.Bounded`, token credit, and the existing kind/span/column bounds.
The final-run wrappers use `callers = []` to observe the function's own return.
`ident_joint` and `emit_joint` retain arbitrary caller stacks and supply actual
`Checked` segments; these are the intended internal-call building blocks.

[inferred] This statement shape fits `RefinesAt`: that relation already supplies
finite normal IR completion and compares `observeChecked`. The common memory
and initialized-bit equalities preserve that observation (`observation_shared`).
The full stage must lift the scoped segments through source calls and prove the
root source execution before composing with `Refines lexerS3 image.toArtifact`.
The pilot does not claim that this whole-program lifting is already done.

[observed] Guard correspondence is proved **per construct**, including failed
bounds/shared-access checks, size addition, scalar Option unwrap and u32 shift.
The u32-or range guard is proved redundant. `ir_guard_failure` supplies the real
IR halt transition. Source `StmtTrap`/`Traps` preserve the state preceding failure,
including earlier successful stores. The pilot does not provide an additional
closed per-function theorem for every out-of-contract entry; on the admitted
helper domain, the checked IR segments already establish absence of guard
failures. This is a material limit when reusing the results outside that domain.

## Semantics and correspondence decisions

[inferred] The task authorizes a bounded sibling semantics, not a general Laser
semantics. `SurfaceSyntax` retains names, parameter modes/types, record selection,
source operators, calls, and explicit grouping. `SurfaceEval` gives short-circuit
expression evaluation and finite inductive statement execution. Expression fuel
bounds nesting/call depth; it is not a loop-iteration bound. The source loop
condition is evaluated anew before each iteration, in written order.

[observed] Source scalar values carry an explicit source kind and reuse
FragmentV1 `Value`/bit vectors. Buffers, byte memory, layouts, initialization and
`observeChecked` are shared. Source records are field bundles rather than IR
cells. `heapView` drops private temporary cells and access logs; it retains exact
memory and initialization. Source stores update those two common components.
Neither headline promises trace equality, allocation equality, equal budgets,
or equality of private temporaries.

[observed] **Annotation behavior differs:** Pilot, the Rust interpreter, checks
`invariant` and `decreases` at runtime and can trap with `E_INVARIANT_FAILED` or
`E_DECREASES_FAILED` (`crates/laser-pilot/src/eval/expr.rs:422–440`,
`eval/specification.rs:8–34`). The surface `Exec` rules retain and print these
annotations but erase their evaluation.

[inferred] This erasure is sound for the admitted normal-completion domain:
`ident_end`'s annotations are pure, and `IdentIR.pilot_header_progress` proves
the invariant and nonnegative, strictly decreasing rank checks along its whole
admitted path (`ident_invariants`, `ident_rankchecks`, `ident_rank_value`).
Erasing those successful checks changes no return or shared byte/init state.
`emit` has no loop annotations. The headlines do not cover annotation-failing
entries or claim equivalence to Pilot on arbitrary programs; there is no
correspondence for IR `annotationFailure`. This bounded policy does not change
Pilot's runtime behavior.

[observed] Arithmetic checks precede representation truncation. `size` addition
uses `2^53-1`; u32 conversion uses `2^32-1`; u32 left shift checks count and the
mathematical shifted value. Shift counts follow the source kind: below 8 for
u8, 32 for u32, 53 for size, and 54 for i53, independently of storage width
(`crates/laser-pilot/src/numbers.rs:41–57`). Kernel regressions isolate the last
valid and first invalid size/i53 counts using zero as the shifted value. The
positive i53 literal `8` is the only signed operand used by the pilot functions.
Negative i53 arithmetic, complement/sign extension, arbitrary
signed shifts and other integer types are outside this semantics's supported
pilot terms. `at` checks its length condition before loading. Stores reserve and
check the target before evaluating a potentially trapping RHS.

[inferred] **Source correspondence policy:** the printer operates on the source
AST, never on the IR. The Python checker extracts the exact definitions from the
checked-in files by top-level declaration IDs and lexically balanced braces.
It skips strings, byte strings, templates (including nested holes/literals), and
`//` comments before identifying scope. Each selected ID must be an attribute
directly before its top-level function or record declaration (including the
printed derive attribute), and the name must be unique among top-level named
declarations in that file. Apostrophe/character-literal and block-comment forms
are rejected outside the checker subset: Laser's lexer has apostrophe
punctuation and `//` comments, not character literals or `/*` comments
(`crates/laser-syntax/src/lexer.rs:62–136,335–438,440–446`). It compares
lexical tokens while preserving newline boundaries, including those terminating
statements. It discards horizontal ASCII spacing, blank lines and `//` comments;
the enclosing `#[id]` line is excluded. It preserves parentheses, operators,
attribute tokens, names and numbers, and rejects unsupported lexical characters.
Ignoring indentation is safe for these explicitly braced definitions. Ignoring
all whitespace would be unsafe: Laser newlines terminate statements
(`crates/laser-syntax/src/parser.rs:20`, `parser/expr.rs:673`); the initial checker
was corrected during the audit. The checker never calls that parser, `laser fmt`,
sema, the producer or a decompiler. Files are read as bytes and decoded as UTF-8,
without universal newline translation. CR is horizontal whitespace; CRLF has
one LF statement boundary; a line comment ends at either CR or LF, with only LF
creating a boundary (`lexer.rs:63–94`). The lone-CR mutation after
`let mut i = start` is rejected.

[observed] Record declarations and derive attributes are also printed and
compared. `state_schema` checks bundle names and integer kinds against the
printed State schema; `token_schema` checks token scalar types against the
common layout. Offsets/alignment remain part of the existing shared entry and
layout contract. The checked byte equality is external Python evidence coupled
with kernel printer/literal equalities, not a Lean proof about filesystem I/O.

## What was reused and what is generic

[observed] Existing IR execution facts were reused, not reproved from the
compiler: `ident_prep`, `ident_exec_sound`, annotation/increment rules,
`emit_exec`, `execStores_sound`, and the common memory rules. The existing
identifier summary only gave bounds, progress and a stopping condition. Those
facts alone do not determine the first stopping cursor. `IdentIR.lean` strengthens
its actual finite loop path with a tested-cursor history; the source while rule
replays that history. This accounts for 139 instance-specific lines, adapted
from `validator/.../Scanners/IdentLoop.lean`, without editing it.

| Elaboration | Generic result | Reuse for the other sixteen functions |
|---|---|---|
| Eager predicates | `predicate_expansion`, `eager_predicate_simulation` | Argument capture and call/body composition unchanged; comparison/body certificates remain per predicate. Four source callees are instantiated here. |
| Short circuit / preparation | `short_circuit_and/or`, `short_circuit_preparation` | Unchanged for bool operands; skipped operands need no derivation. Add an or-preparation wrapper if wanted. |
| Structured while | `structured_while_prefix` | The finite-history replay pattern reuses; the current history has a natural cursor increment. Mutating, nested, break/continue loops need a richer history. |
| Records | `record_field`, `record_store_scalarization`, shared address rules | Ordered memory field stores reuse directly for Token/Refusal/Level. Schema and complete-root cell/bundle relations need new instances. |
| Scalar Option | `scalar_option`, `scalar_option_guard_trap` | u32 conversion/unwrap reuse unchanged; generalize payload width/tag representation for `Option<size>`. |
| Machine ranges | `size_add_range/guard`, `size_add_guard_trap`, `u32_shift8_range/guard/trap`, `u32_or_guard` | Reuse these operations directly; add size subtraction/multiply, u32 increments and relevant signed operations. |
| Completion / observation | `completed_unique`, `checked_return_run`, `observation_shared` | Unchanged; source call/continuation lifting remains. |

[inferred] In terms of theorem bodies retained unchanged, reuse is 100% for
argument capture, short-circuit rules, existing field-store/selection rules,
observation and completion. The loop replay theorem also retains its body;
only about 20–40% of the identifier's concrete history builder is likely useful
for a mutating root loop. Generalizing the scalar Option rule from u32 to size
should retain about 60–80% of its proof structure. Existing range rules retain
100% for the exact operation/type pairs; new arithmetic pairs likely reuse
40–70% of the pattern. These percentages are engineering estimates, not measured
coverage or a claim that the remaining hypotheses are already discharged.

[observed] The preparation simulations explicitly take subexpression/body
simulation hypotheses. They are compositional rules, not a proved generic
producer. The headline derivations instantiate the source expression/control and
store rules and reuse the already checked frozen-IR preparation certificates.
There is no automatic discharge of all generic simulation premises for arbitrary
IR. In particular, the new `Preparation.lean` rules are reusable API work; the
frozen identifier preparation is still certified by its existing concrete row.

## Measurements and files

[observed] One agent, one worktree, no subagents. UTC timestamps were read with
`date -u`; times are local wall-clock measurements on the assigned shared machine,
not official benchmark results. The nine-hour deadline was 2026-10-27T15:21:13Z.

| Event | UTC | Elapsed since previous event | Since start |
|---|---|---:|---:|
| Start | 2026-10-27T06:21:13Z | — | 0 |
| M1: semantics, identifier term, round trip | 2026-10-27T06:28:16Z | 7m 03s | 7m 03s |
| M2: identifier headline proved | 2026-10-27T06:45:16Z | 17m 00s | 24m 03s |
| M3: emit headline proved | 2026-10-27T06:55:53Z | 10m 37s | 34m 40s |
| Audit checkpoint: strengthened round trip, schemas, traps/tests | 2026-10-27T07:15:28Z | 19m 35s | 54m 15s |
| M4: report, final build and repository check | 2026-10-27T07:21:29Z | 6m 01s | 1h 00m 16s |
| End | 2026-10-27T07:22:34Z | — | 1h 01m 21s |

[observed] After fix round 1 the package has 20 Lean files, 1,909 Lean lines,
and a 340-line Python checker. Largest source file: 340
lines. Build configuration adds `lakefile.toml`, `lake-manifest.json`, the matching
`lean-toolchain`, and `.gitignore`. There are no external packages beyond the
path dependency on `../validator` and no Rust crate.

| File | Lines |
|---|---:|
| `S6/SurfaceSyntax.lean` | 147 |
| `S6/SurfaceEval.lean` | 230 |
| `S6/SurfaceTerms.lean` | 97 |
| `S6/SurfaceLemmas.lean` | 101 |
| `S6/Preparation.lean` | 74 |
| `S6/SurfaceControl.lean` | 29 |
| `S6/SurfaceIdent.lean` | 186 |
| `S6/SurfaceCondition.lean` | 107 |
| `S6/SurfaceIdentRun.lean` | 62 |
| `S6/IdentIR.lean` | 139 |
| `S6/IdentRefinement.lean` | 95 |
| `S6/SurfaceEmit.lean` | 90 |
| `S6/SurfaceEmitFacts.lean` | 63 |
| `S6/SurfaceEmitRun.lean` | 86 |
| `S6/EmitRefinement.lean` | 91 |
| `S6/Completion.lean` | 34 |
| `S6/SurfaceTraps.lean` | 150 |
| `S6/SurfaceTests.lean` | 105 |
| `S6/Axioms.lean` | 22 |
| `S6.lean` | 1 |

## What scan_line and lex_spans add

[observed] `scan_line` is not another identifier loop. The frozen split bodies
`F0016P0000.lean` + `F0016Z.lean` have 583 textual lines, six while constructors,
80 conditional constructors, nine direct call sites, eight return constructors,
15 loads and 60 guards. These are textual constructor counts, not dynamic costs.
The source is `lexer.lsr:60–188`.

[inferred] Its concrete new obligations are: whitespace `continue` and comment
`break`; early refusal returns from inside quoted-string/numeric/template paths;
multiple numeric loops with optional exponent; an `Option<size>` tag/payload
returned by `template_end`; scratch Token writes inside that callee; `bad_col`
forwarded as a second inout root alongside the eight-field State root; and
sequential updates of `depth`, `seen`, `first` and `second` before `emit`. A
single-cursor read-only history cannot carry those effects. The source language
needs impure calls, early-return/break/continue flows and conditional expressions.
The bridge must preserve all record fields and byte/init effects through each
selected path, not just the returned refusal code.

[observed] `lex_spans`'s `F0017P0000.lean` + `F0017Z.lean` have 541 textual lines,
ten while constructors, 32 conditional constructors, ten direct call sites,
18 loads, 19 stores and 133 guards. Source `lexer.lsr:193–332` contains range
loops whose IR saves start/end, maintains a hidden cursor and inserts an increment
guard; `F0017Z.lean:99–104` is one concrete example.

[inferred] Its extra obligations are: entry asserts and local State construction;
physical-line and indentation scans; complete Level copies into `saved`; rollback
of Level memory and depth after refusal; dedent popping with a saved limit;
multiple `emit` calls inside range loops; reading the previous token and writing
a new record; refusal records and the stop-at-20 path; EOF emission; and the
three-field conditional `LexOut` return. Levels/saved have shared scratch
partitions from the entry contract. Source/IR call preparation must retain their
region identity, reservation order and complete State-root borrowing. Finally,
root completion must imply exactly `observeChecked`'s selected initialized output
prefix. The pilot does not model these constructs yet. The source checker also needs to
recognize the root signature's `! {trap}` braces before extracting its body;
the six current function signatures contain no effect-set braces.

## Full S6 price

[inferred] The **likely band is 50–105 lane-hours total**, conditional on reusable
call/control/effect rules handling the hard functions. The **risk-inclusive band
is 50–220 lane-hours total**, including the open case where `scan_line` and
`lex_spans` require per-branch histories and take the total into 120–220 hours.
Both include this pilot, all eighteen frozen functions, the source-to-words
theorem and the audit change. These are engineering estimates, not statistical
bounds, a commitment or an implementer assignment. The following compositional
plan sums to 48–102 additional hours; the pilot and rounding give the likely band.

| Remaining work | Low | High |
|---|---:|---:|
| Remaining source terms, declarations, printer/checker extensions | 4 | 8 |
| Source calls/control/Option generalization and generic bridge rules | 6 | 14 |
| Other fourteen helper instances, including numeric pool and template stack | 8 | 16 |
| `scan_line` effect/control simulation | 8 | 18 |
| `lex_spans` effect/control simulation | 10 | 22 |
| Root source completion and composition with `Refines lexerS3 image.toArtifact` | 4 | 8 |
| Audit source-closure hashes, statement/axiom pins, receipts and independent source check | 3 | 6 |
| Review, replay and integration repairs | 5 | 10 |
| **Additional lane-hours** | **48** | **102** |

[observed] The measured pilot closes a read-only cursor loop and one record
writer. `Stmt`/`Exec` still have no break, continue, impure call or early-return
composition rule (`SurfaceSyntax.lean`, `SurfaceEval.lean`). The control and
rollback obligations listed above have not been measured. This evidence does
not distinguish the panel seats' full-stage estimates.

[inferred] The likely band assumes scoped source calls and effect histories
compose across branches, arithmetic rules are extended once, and existing IR
certificates remain usable. Its upper end allows repeated preparation and
integration repairs, but not extensive per-branch history reconstruction. The
risk-inclusive upper end reserves roughly 115 further hours beyond that ceiling
for branch-specific histories, nested exits, multiple inout roots and rollback,
plus their root-composition/review repairs. The two root functions dominate;
the easy functions' 34m40s is not a multiplier for the whole lexer.

[inferred] An early discriminator for a full S6 is an **eight-lane-hour time box
on `template_end`**, including `Option<size>`, early returns, continue, nested
loops and scratch writes. Record whether one set of flow/call/effect rules
handles multiple branches and transfers completion without duplicating their
histories. A completed instance with that reuse supports the likely band. If
each branch needs its own history, or the time box ends without a compositional
completion proof, budget against the risk-inclusive band and re-estimate before
starting the two roots. This is proposed follow-on work, not done by this pilot.
A universal producer theorem, lanes, ISA changes and other showcases remain
outside both bands.

## Verification and handoff

[observed] Fix round 1 addresses the four review findings: lexical declaration
selection and name uniqueness; byte-preserving newline handling; source-kind
shift-count limits; and conditional likely/risk-inclusive full-stage pricing.
The template-copy and comment-copy attacks are mutation regressions. Additional
cases cover quoted/byte-string and nested-declaration decoys, unattached IDs,
duplicate function/type names, and harmless literals/comments/CRLF. Four new
kernel examples check the size 52/53 and i53 53/54 count boundaries.

[inferred] Choices within this brief: reject unsupported apostrophe/character
and block-comment forms rather than treating them as Laser literals/comments;
keep declaration-boundary recognition restricted to these body-delimited pilot
declarations; retain the compositional 50–105 likely estimate, add a 50–220
risk-inclusive estimate, and propose an eight-hour `template_end` discriminator.
No new source constructs or whole-S6 proofs were implemented.

[observed] All commands below use the existing tracked pilot files. The lane
did not stage or commit. No frozen IR, existing `validator/` proof, benchmark
corpus or held-out input was changed or inspected for tuning. No dependency,
global check or tracker was added; `.lake` was retained. Lean commands ran
serially with `LEAN_NUM_THREADS=1`. The first rebuild failed because
`u32_shift8_range` needed `IntTy.shiftBits` in its simplifier list; the one-line
proof repair preserves its statement and the emit headline. Process inspection
via `ps` was denied by the sandbox, so no process-memory measurement is claimed.

| Command | Final result |
|---|---|
| `python3 validator-s6/check_source.py --self-test` | Exit 0; 8/8 source comparisons, 37/37 normalization/mutation regressions (after fix round 2). |
| `env LEAN_NUM_THREADS=1 lake build` (package cwd) | Exit 0; 619 jobs, including all 16 kernel regression examples and the emit/identifier headlines. |
| `env LEAN_NUM_THREADS=1 lake env lean S6/Axioms.lean` | Exit 0; 15 axiom reports. Both headlines have exactly the three permitted axioms; all other reports use subsets. |
| `npm run check` (repository cwd) | Exit 0 in 5.97s; budgets pass, 22/22 caps tests, issue format passes, 129 LLP docs / 4,664 refs / 7,367 files; zero reference/metadata errors. |
| `git diff --check` | Exit 0; changed files are confined to `validator-s6/`. |
| `wc -l validator-s6/check_source.py validator-s6/S6/*.lean validator-s6/S6.lean` | 340 Python lines; 20 Lean files / 1,909 lines, largest Lean file 230. |

[observed] Both headline axiom sets are exactly
`[propext, Classical.choice, Quot.sound]`. No `sorry`, `axiom` or `native_decide`
was added. No whole-closure `leanchecker --fresh` replay was requested or run;
the imported validator objects remain the existing checked dependency artifacts.

[observed] Fix-round checkpoints below were read with `date -u`; the hard stop
is 2026-10-27T10:46:41Z, three hours after start. The earlier measurement table
records the original pilot, not this repair round.

| Fix-round checkpoint | UTC |
|---|---|
| Start | 2026-10-27T07:46:41Z |
| Findings 1/2: checker and all 36 regressions passed | 2026-10-27T07:52:15Z |
| Finding 3: corrected shift semantics and full build passed | 2026-10-27T07:53:24Z |
| Axiom audit passed; finding 4 pricing and annotation disclosure drafted | 2026-10-27T07:54:44Z |
| Repository check and final 8/8 + 36/36 source checks passed | 2026-10-27T07:56:09Z |
| End | 2026-10-27T07:57:00Z |

## template_end discriminator

[observed] **M3 is closed.** `S6.Pilot.template_end_refines_surface` in
`S6/TemplateRefinement.lean` proves that normal frozen-IR completion on the
existing helper entry contract implies an actual source derivation with the
same `Option<size>`, **every memory byte and every initialized bit**. There is
no source-completion premise. Its kernel axiom report is exactly
`[propext, Classical.choice, Quot.sound]`. The two original headline files are
byte-for-byte unchanged from 47af6a97. The independent checker passes **10/10**
source comparisons and **56/56** normalization/mutation regressions (51 at
handoff; five added by the review fix round below).

[inferred] **The measured call/control/effect rules compose per construct.**
There are function-specific branch certificates, counted below, but **zero
per-branch or per-exit histories or effect relations**. This supports using the
likely band for the tested mechanics. It does not measure the two root functions,
multiple inout roots, or rollback.

### Built and checked

[observed] Lane sc-s6tmpl changed only `validator-s6/`. From the pre-discriminator
pilot, the package grew from 20 to **50 Lean files**, 1,909 to **5,433 Lean
lines** (+3,524). The first partial handoff had 37 files / 3,945 lines; the
continuation adds 13 files / 1,482 lines plus six axiom-audit lines. The largest
Lean file remains `SurfaceEval.lean`, 325 lines. `check_source.py` remains at
362 lines (340 before the discriminator). Dependencies, build configuration,
frozen IR, existing `validator/` proofs and original headline statements are
unchanged. No source semantic rule was changed during the continuation.

[observed] The first handoff built the following 17 Lean files. They remain
part of the final proof and measurement; the source-completion gap they exposed
is now closed.

| File under `S6/` | Lines | Result |
|---|---:|---|
| `SurfaceFlow.lean` | 116 | Generic sequence, four-flow loop replay, conditional, Option and call-effect rules |
| `SurfaceExecute.lean` | 162 | Executable witness search and generic `execute_sound` |
| `SurfaceContext.lean` | 38 | Named scalar updates preserve other reads and reservations |
| `SurfaceFrame.lean` | 57 | Exact four-store source completion of `frame` |
| `FrameRefinement.lean` | 57 | `frame_joint` and `frame_refines_surface`, reusing S3 `frame_exec` |
| `TemplateEffects.lean` | 79 | Full Token readback and footprint determine every byte/init bit |
| `TemplateFullFrames.lean` | 113 | Shared `FullFrames` relation, initialization, update, transport and uniqueness |
| `TemplateFullStores.lean` | 60 | Complete start-field store readback and exact `frame` call effects |
| `TemplateFullAtoms.lean` | 234 | Strengthened S3 action-kind proofs |
| `TemplateFullExec.lean` | 155 | Generic tracked-control proof carries the stronger relation |
| `TemplateFullLoop.lean` | 203 | Whole IR outer-loop rank induction |
| `TemplateFullIR.lean` | 71 | Universal `template_full_ir_joint` on the inherited helper contract |
| `TemplateIR.lean` | 120 | Original-summary entry composition and arbitrary-budget completion |
| `SurfaceTemplateFacts.lean` | 106 | Source header/read facts and pure lookahead |
| `SurfaceTemplateEscape.lean` | 61 | Universal escape/continue source certificate |
| `TemplateBoundary.lean` | 59 | Kernel counterexamples to byte/init reconstruction from `FramesAgree` alone |
| `TemplateTests.lean` | 124 | Fourteen source/IR comparisons and eight kernel construct examples |

[observed] The continuation adds:

| File under `S6/` | Lines | Result |
|---|---:|---|
| `SurfaceScalar.lean` | 147 | Folded generic scalar/evaluation equations, reservation stability and local assignments |
| `SurfaceTemplateRead.lean` | 96 | Separate top-index, token address, initialization and depth-read correspondence |
| `SurfaceTemplateEffects.lean` | 76 | Raw-heap source `frame` and arbitrary-caller invocation |
| `SurfaceTemplateBindings.lean` | 88 | Shared parameter/counter/buffer bookkeeping |
| `SurfaceTemplateQuote.lean` | 110 | Universal finite source quote-loop replay, including escaped overshoot |
| `SurfaceTemplateBody.lean` | 89 | Shared body prefix, witness wrappers and frame/store effect preservation |
| `SurfaceTemplateBranches.lean` | 148 | Shared push/lookahead adapters and zero-depth source certificates |
| `SurfaceTemplateDepth.lean` | 145 | Shared depth-store adapter and nonzero-depth source certificates |
| `SurfaceTemplateQuotedBranch.lean` | 69 | The same nested-loop replay feeds normal and early-None continuations |
| `TemplateBodyJoint.lean` | 169 | Exhaustive source/abstract-IR body correspondence using S3 certificates |
| `TemplateLoopJoint.lean` | 189 | One finite joint outer-loop replay, plus checked-loop assembly |
| `TemplateEntryJoint.lean` | 111 | Source initialization and strengthened joint helper-entry composition |
| `TemplateRefinement.lean` | 45 | Requested normal-completion headline |

[observed] Existing pilot files changed by the complete discriminator:
`SurfaceSyntax.lean`, `SurfaceEval.lean`, `SurfaceTerms.lean`, `SurfaceIdent.lean`,
`SurfaceIdentRun.lean`, `SurfaceCondition.lean`, `SurfaceEmit.lean`,
`SurfaceTests.lean`, `Axioms.lean`, `check_source.py`, and this report. Since
47af6a97, existing code changes are confined to six audit lines in `Axioms.lean`;
comments in `TemplateIR.lean`, `TemplateFullFrames.lean` and
`TemplateBoundary.lean` were updated to describe the completed bridge.

[observed] The new syntax covers unlabelled unit `break`, `continue`, early
value return through nested loops, unit statement calls with named whole-buffer
`inout` roots, `Option<size>` constructors, conditional expressions and `else if`.
The terms also need immutable/typed bindings, multiple invariant clauses,
indexed field reads, `!=`, and `-=`. There are twelve new generic `Exec`
constructors. `execute_sound` checks their composition together with all old
constructors; there is no function-recognizing execution rule.

[observed] The first handoff checked semantics against Pilot
`eval/expr.rs:367–376,422–451,586–600`, argument preparation/reservation and
release in `eval/call.rs:360–546,552–587`, enum payload construction at
`call.rs:435–444`, and sema `check/expr.rs:434–471,626–686`. The nearest loop
consumes a break/continue; returns cross both loops; only the chosen conditional
arm runs. Arguments reserve buffers before later argument evaluation. Conflicts
and read-only inout roots fail; default buffer parameters become read-only;
callee locals are private and its entire heap returns to the caller. Scalar or
record inout, labelled/value breaks, impure expression calls and Option operations
beyond these constructors remain outside this bounded extension.

[inferred] The inherited annotation-erasure policy remains: printed invariant
and decreases clauses are not evaluated by source `Exec`. The reused IR proof
checks its real annotations, and the joint replay follows those admitted checked
steps. No general Pilot adequacy claim is added.

### How the headline closes

[observed] `FramesAgree` alone cannot recover the other three token fields,
untouched-slot bytes, or untouched-slot initialized bits. `TemplateBoundary`'s
two counterexamples concern that predicate, not executions or the helper entry
contract. The shared `FullFrames` relation retains full known records, exact old
bytes/bits for unknown slots, and the complement of scratch. Its one update rule
handles both four-store pushes and single-field brace updates; pops write nothing.
`full_frames_unique` gives equality at every address, including popped slots.
The existing S3 branch certificates remain unchanged.

[observed] The failed scratch-read approach from the first handoff was replaced
by standalone `token_start_surface`, `template_top_eval`, `token_depth_eval` and
`template_depth_eval`. Branch proofs rewrite with folded scalar equations rather
than recursively unfolding `eval` and prepared addresses. `sourceHeap` preserves
private source heap fields while transporting exactly the shared bytes/init.
The `frame` invocation proof evaluates its scalar arguments in the context where
the token buffer is already reserved.

[observed] `template_body_joint` pairs every S3 abstract body certificate with an
actual source derivation, its updated scalar bindings and the same full effect
model. `template_quote_loop_source` provides one finite replay for both quote
outcomes. `template_header_joint` performs one rank induction over the outer
cursor and composes normal, continue and returned flows using the generic `Exec`
rules. The same relation proves heap equality when transferring to the next
header and on either return. There is no history or effect relation specialized to any
selected byte branch or exit site.

[observed] `template_full_ir_source_joint` strengthens the initializer composition
used by `template_full_ir_joint`, reusing `template_exec_sound_full` and S3's
initializer/preparation certificates. It constructs both full function executions
on the inherited entry contract. `template_end_refines_surface` then uses
`checked_return_run` and `completed_unique` to identify the actual arbitrary-budget
normal IR run with this checked execution. The resulting existential source
derivation and all-address byte/init equalities are the requested headline.

### Composition measurement

[observed] Counts are physical theorem-declaration spans, statement plus proof,
excluding preceding comments/imports and subsequent commands. They include private
helpers and projection lemmas, but exclude definitions, printer equalities,
regression examples and pre-existing pilot lemmas. Local helper proofs are
included in their enclosing theorem's span. The earlier **59 lemmas / 1,197
lines** were recounted unchanged; the continuation adds **67 / 1,144**:

| Continuation kind | Lemmas | Declaration-span lines |
|---|---:|---:|
| Generic scalar/evaluation/context/assignment equations | 20 | 119 |
| Shared source binding bookkeeping | 8 | 61 |
| Source token/index/read/lookahead adapters | 6 | 98 |
| Shared source call and field-store adapters | 5 | 82 |
| Shared full-frame effect preservation | 2 | 22 |
| Shared body entry and exhaustive joint body dispatch | 2 | 161 |
| Function-specific branch/test/exit certificates | 13 | 247 |
| Quote condition, body and single nested-loop replay | 3 | 78 |
| Joint outer replay, todo equality and checked-loop assembly | 3 | 165 |
| Entry initialization, joint composition and headline | 5 | 111 |
| **Continuation subtotal** | **67** | **1,144** |
| **Whole discriminator total** | **126** | **2,341** |
| **Branch/exit-site histories or effect relations** | **0** | **0** |

[observed] Across both sessions, the generic source rules/helpers account for
**32 lemmas / 292 lines** (the old 12 / 173 plus 20 / 119). Function-specific
branch/test/exit certificates account for **15 / 285** (the old two escape
certificates / 38 plus 13 / 247). The exhaustive body-dispatch theorem adds
130 lines and explicitly selects each frozen S3 certificate. This is substantial
branch-specific proof work; it is not a claim that branch proofs were eliminated.
One shared `FullFrames` effect relation, one body-step witness type, and normal/
return witness wrappers serve all branches. There is one new rank induction for
the nested quote loop and one for the joint outer loop; the earlier IR-only rank
proof remains as measured work. No separate branch/exit histories were needed.

[inferred] **Verdict: compositional completion succeeded.** Generic control,
call and effect rules carry each branch's actual heap through the nested loops,
continue and early returns. The result supports the likely-band assumption for
these mechanics; the cost is shared adapters plus finite function-specific
certificates. It provides no affirmative evidence that per-branch histories will
be necessary for `scan_line` or `lex_spans`.

[inferred] **Revised full-S6 working estimate: 50–120 lane-hours likely,
50–220 risk-inclusive.** Retain the partial report's 15-hour increase over the
old likely ceiling for stronger helper effect summaries and source adapters;
M3 now supplies the missing positive composition evidence. Use the likely band
for planning this approach. Keep the wider contingency for the still-unmeasured
roots, multiple inout roots, rollback, root closure and integration/review.
These are engineering estimates, not statistical bounds. This discriminator
closed before the deadline; it is not an eight-hour negative result.

### Time, decisions and verification

[observed] One agent, no subagents, no remote commands, no held-out inputs,
no staging or commits. UTC checkpoints were read with `date -u`; the unchanged
hard deadline is **2026-10-27T16:27:46Z**. The initial handoff stopped early after
misapplying the repository fix-loop rule to proof construction. The continuation
used the remaining time box and stopped M3 work only after the headline closed.
Elapsed times below include the interval between sessions. Measurements are
local shared-machine wall clock, not official benchmark timings.

| Event | UTC | Since original start |
|---|---|---:|
| Original start | 2026-10-27T08:27:46Z | 0 |
| M1: terms, extensions, kernel equalities, 10/10 round trips | 2026-10-27T08:36:12Z | 8m 26s |
| M2: generic exits/calls/Option and exact source `frame` | 2026-10-27T08:42:31Z | 14m 45s |
| Stronger IR relation through the entire loop | 2026-10-27T09:06:11Z | 38m 25s |
| Initial partial handoff; M3 still open | 2026-10-27T09:24:37Z | 56m 51s |
| Continuation start | 2026-10-27T09:56:34Z | 1h 28m 48s |
| Universal source/abstract-IR body correspondence checked | 2026-10-27T10:18:30Z | 1h 50m 44s |
| Joint outer-loop replay checked | 2026-10-27T10:20:15Z | 1h 52m 29s |
| **M3: requested headline checked; standard axioms only** | **2026-10-27T10:22:35Z** | **1h 54m 49s** |
| M4: final report and required checks | 2026-10-27T10:29:41Z | 2h 1m 55s |
| End | 2026-10-27T10:30:19Z | 2h 2m 33s |

[inferred] Decisions not dictated by the brief: extend the existing semantics;
restrict new inout support to named whole-buffer roots; add a generic executable
witness generator and its kernel adequacy proof; prove the additional `frame`
refinement; strengthen the effect relation to complete known/unknown scratch
records; use folded construct equations and shared source bindings; preserve
private source heap fields explicitly; and strengthen the existing rank replay
with source derivations rather than replaying a bounded test executor. The
annotation erasure and byte/token identity policy were inherited. No directional
language change or new process apparatus was introduced.

[observed] Final verification (commands run serially for Lean, with
`LEAN_NUM_THREADS=1`):

| Command | Result |
|---|---|
| `lake build` in `validator-s6/` | Pass, 827 jobs; all original/new headlines, printer equalities and generic rules compile. |
| `lake env lean S6/Axioms.lean` | Pass, 38 reports; every axiom is permitted. All four source headlines have exactly the three standard axioms. |
| `lake env lean /tmp/s6-all-new-axioms.lean` | Pass, 66 public continuation theorems audited; all use permitted subsets. The sole private todo-equality helper is included in the headline closure. The audit file is temporary and is not added to the package. |
| `lake env lean S6/TemplateTests.lean` | Pass, 14/14 concrete source/frozen-IR comparisons and eight kernel construct examples. |
| `python3 validator-s6/check_source.py --self-test` | Pass, 10/10 source matches and 51/51 regressions at handoff, retaining all 37 original regressions and 14 construct mutations; 56/56 after the review fix round. |
| `npm run check` | Pass; budgets, 22/22 caps regressions, issue format and 129 LLP documents / 4,705 references / 7,411 files, zero reference/metadata errors. |
| `git diff --check` and scope/staging audit | Pass; only `validator-s6/` changed, nothing staged, all source files below the cap. |
| Byte comparison with 47af6a97 | Original identifier/emit headline files unchanged. |

[observed] Construction also used per-module `lake build S6.<module>` and
`lake env lean S6/<module>.lean` checks for the 13 new modules. Intermediate
elaboration failures were repaired; final checks above are authoritative. No
`sorry`, added `axiom` or `native_decide` is retained. `.lake` was preserved and
Lean processes ran one at a time. The sandbox denied process inspection in the
first session; no process-memory measurement is claimed. No whole-closure
`leanchecker --fresh` replay was requested or run; the imported validator objects
remain the existing checked dependency artifacts. The repository gate reads
tracked files: the orchestrator must rerun it after adding the 13 new files.

[observed] All four requested milestones are complete. Full S6, general source
adequacy, unmeasured call/rollback cases and the root proofs remain outside this
lane. No commit or staging was performed.

### Review fix round (orchestrator)

[observed] Two blind reviews (GPT-6.1 Sol xhigh, Grok 4.7 xhigh) of 47af6a97
and 7e897528 found no defect in either headline, the surface rules or the
composition count. Sol found two gaps in the source binding, each reproduced
with valid or near-valid Laser source that left 10/10 comparisons passing:

- **Constructor shadowing.** Laser resolves module members before the prelude
  (`crates/laser-sema/src/resolve.rs`), so a package declaration
  `fn Some(x: size) -> Option<size> { None }` changes `template_end`'s meaning
  while the surface term keeps fixed `Some` semantics. `check_source.py` now
  rejects any top-level declaration or enum variant, in any fragment `.lsr`
  file, whose name occurs in a printed term, except the checked bindings in
  their own files.
- **Numeric continuations.** Laser's number lexer absorbs adjacent letters,
  digits, `_` and `.` (`crates/laser-syntax/src/lexer.rs`), so `34invariant`
  is one bad literal, not `34` then `invariant`. The tokenizer now fails
  closed on such a continuation.

[observed] Five regressions cover them (`34invariant`, `1_0`, `fn Some`, an
enum variant `None`, a duplicate `fn letter`); the self-test is **56/56**.
Grok's only finding was the stale 51/51 count above. Fable was unavailable
(weekly limit until 2026-10-31), so this Lean diff had two families, not three.
