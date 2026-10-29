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
source operators, calls, and explicit grouping. `SurfaceRuntime.eval` retains pure expression certificates with nesting/call-
depth fuel. Since review fix round 1, actual source execution is the finite
`SurfaceMachine` path in `Surface.Exec`, with complete permissions and
annotations. Search fuel counts machine transitions and is not a premise of
source meaning. The loop condition is evaluated anew before each iteration,
in written order.

[observed] Source scalar values carry an explicit source kind and reuse
FragmentV1 `Value`/bit vectors. Buffers, byte memory, layouts, initialization and
`observeChecked` are shared. Source records are field bundles rather than IR
cells. `heapView` drops private temporary cells and access logs; it retains exact
memory and initialization. Source stores update those two common components.
Neither headline promises trace equality, allocation equality, equal budgets,
or equality of private temporaries.

[observed] **Annotation behavior (review fix round 1):** the source machine now
checks every invariant at entry and after normal, continue, and break bodies,
and checks the nonnegative/strictly decreasing measure after a true condition.
A returned body skips the post-body invariant. False predicates trap with
`E_INVARIANT_FAILED` / `E_DECREASES_FAILED`; expression failures retain their
original code (`crates/laser-pilot/src/eval/expr.rs:422–451`,
`eval/specification.rs:8–34`, `eval/contracts.rs:124–151`). The previous erasure
policy is withdrawn. The original replay calculus has been explicitly renamed
`ErasedExec` and has no claim to be source execution; exact proof migration is
reported in the stage-1 review-fix section below.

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

[observed] Review fix round 1 supersedes this discriminator's annotation policy.
The exact source machine checks the annotations, and `Surface.Exec` denotes that
machine alone. The discriminator's earlier replay derivations are explicitly
named `ErasedExec`; they need a checked machine bridge before reuse as a source
refinement. See the current fix report for the migration status.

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
annotation-erasure policy was inherited at that historical handoff and is
withdrawn by review fix round 1; byte/token identity remains in force. No directional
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

## Full S6 stage 1: surface completion

[inferred] Lane `sc-s6surf` follows the orchestrator's full-S6 stage-1 brief;
this is not a new human ratification. Scope is `validator-s6/` only. The clock
started **2026-10-27T14:55:32Z**, with a hard deadline of **20:55:32Z**.
No staging or commits are authorized. The original stage-1 brief required
byte-identical headlines; the review-fix brief below permits necessary exact-
semantics repairs. Foundation is empty; the governing in-flight design is
LLP 0002.003 §§3.1–3.3,4 and LLP 0002.003.001 §§6,8.1.

### M1: construct and declaration inventory

[observed] Inventory completed at **2026-10-27T15:06:17Z**, by reading every
function in `showcase/lexer/fragment/{scan,lexer,number}.lsr` against the starting
`S6/SurfaceSyntax.lean` and `S6/SurfaceEval.lean`. "None" below means the
starting syntax/evaluator already covered the constructs, not that a refinement
was already proved. Calls to multi-statement callees were not expressible by
the starting pure expression-call evaluator even where a function term existed.

| Frozen function | Missing source constructs at lane entry |
|---|---|
| `letter` | None |
| `digit` | None |
| `hex` | None; missing term and binding |
| `space` | None; missing term and binding |
| `word` | None |
| `at` | None |
| `ident_end` | None |
| `frame` | None |
| `template_end` | None in its direct proof; expression calls to this mutating multi-statement function were missing |
| `declaration` | Multi-statement expression call; retained newline continuations in its final boolean expression |
| `vendor_end` | Boolean `!`; multi-statement expression calls (`ident_end`); retained multiline expression layout |
| `trimmed_end` | `>`; otherwise existing control and byte operations |
| `punct` | Numeric literal/wildcard `match` with ordered first-match selection |
| `emit` | Scalar/record inout call preparation and copy-out, alongside the buffer root |
| `scan_line` | Record/scalar inout roots; mixed/multiple inout roots; nested effectful expression calls; `!`, `>`; `Option<size>.is_none/unwrap`; boolean literals; conditional call arguments; calls of multi-statement helpers |
| `lex_spans` | Public/effect-row signature; assertions; `*`, `>`, `>>`; record construction and field punning; whole-record indexed copies; boolean memory fields; range `for` with saved bounds; scalar/record copy-out and nested calls; conditional record fields |
| `threshold_digit` | Numeric literal/wildcard `match` |
| `number_overflows` | Public/effect-row signature; `i64`; signed subtraction/comparison/negation and negative literals; `*`, `>`; checked integer cast; boolean literals and `!`; multi-statement expression calls |

[observed] The complete declaration closure is **Token, State, Refusal, Level,
LexOut**, all in `lexer.lsr`. Their fields are primitive `u32`, `size`, and
`bool`. Parameter/type vocabulary additionally uses `u8`, `i64`, `[]u8`,
`List<Token>`, `List<Refusal>`, `List<Level>`, and prelude `Option<size>`
(`Some`/`None`). There are no additional package-defined record/value types in
these 18 definitions. Prelude names are protected by the existing shadow check.

### M2: generic meaning and implementation citations

[observed] The complete surface is implemented by a generic small-step machine
in `S6/SurfaceMachine.lean`, with finite `MachineSteps` derivations independent
of search fuel. `SurfaceRuntime.lean` retains the pure expression certificates
used by existing proofs. `SurfaceEval.lean` imports the complete machine and
provides both the original construct rules and generic machine/call composition
rules. No execution rule recognizes any of the eighteen function names.
At stage 1, `execute_sound` extracted finite machine paths through the
old replay relation. Review fix round 1 replaces its conclusion with exact
permission-carrying `Exec` and proves the reverse direction. `execute_traps` preserves the actual context at failure, including earlier
stores and scalar/record updates across calls.

[observed] Each addition follows the implementation below. Line numbers are
for the checked-in Rust sources read in this lane; the implementation locations
are in `S6/` unless otherwise stated.

| Construct | Defining Laser implementation | Surface implementation |
|---|---|---|
| `i64`, negative literals, signed arithmetic/comparisons, `*`, `>`, `>>` | `crates/laser-sema/src/types.rs:10–83`; `crates/laser-sema/src/check/expr.rs:207–322`; `crates/laser-pilot/src/numbers.rs:8–65`; `crates/laser-pilot/src/eval/expr.rs:296–330,644–683` | `SurfaceSyntax.lean:11–49`; `SurfaceRuntime.lean:37–163` (`checkedInt`, `signedBinary`, `checkedBinary`) |
| Checked integer cast | `crates/laser-pilot/src/eval/expr.rs:565–586`; `crates/laser-sema/src/check/expr.rs:373–401` | `SurfaceRuntime.lean:225` (`eval`); `SurfaceMachine.lean` (`applyUnary`, expression continuations); `SurfaceFlow.lean` (`cast_checked`, `checked_int_range`) |
| Boolean literals and `!` | `crates/laser-pilot/src/eval/expr.rs:313–330,603–629`; `crates/laser-sema/src/check/expr.rs:207–249` | `SurfaceSyntax.lean:51–80`; `SurfaceRuntime.lean:109` (`unaryValue`); `SurfaceFlow.lean` (`boolean_not`) |
| Numeric/wildcard match | `crates/laser-pilot/src/eval/expr.rs:377–414`; `crates/laser-sema/src/check/expr.rs:434–471` | `SurfaceSyntax.lean:55–80`; `SurfaceMachine.lean` (`matchNat`); `SurfaceFlow.lean` (`match_nat_selected`) |
| Whole-record indexed read, construction, field punning, bool memory fields | `crates/laser-pilot/src/eval/expr.rs:260–274,712–790`; `crates/laser-sema/src/check/expr.rs:205–206`; `crates/laser-sema/src/copyable.rs:11–85` | `SurfaceRuntime.lean:200–221` (`fieldValue`, `readRecord`); `SurfaceMachine.lean` (`recordField`); source declarations in the term modules |
| Scalar/record inout, mixed/multiple roots, nested expression calls, conditional arguments | `crates/laser-pilot/src/eval/call.rs:360–587,625–719`; `crates/laser-pilot/src/eval/expr.rs:367–376`; `crates/laser-sema/src/check/calls.rs:691–716` | `SurfaceMachine.lean:64–134` (`machineRead`, `prepareArgument`, `copyOut`, `beginArguments`), `CallReady`; `SurfaceEval.lean` and `SurfaceFlow.lean` call rules |
| Option<size> `is_none` and `unwrap` | `crates/laser-pilot/src/builtins/mod.rs:147–158`; constructor handling at `eval/call.rs:435–444` | `SurfaceRuntime.lean` (`unwrapValue`, `isNoneValue`); `SurfaceFlow.lean` (`option_size_unwrap`, `option_size_is_none`) |
| Assertions | `crates/laser-pilot/src/eval/stmt.rs:273–289`; `crates/laser-sema/src/check/blocks.rs:344–348` | `SurfaceSyntax.lean:148–166`; `SurfaceMachine.lean` (`assertion`) |
| Range for, captured endpoints, hidden cursor and loop exits | `crates/laser-pilot/src/eval/expr.rs:793–911`; `crates/laser-sema/src/check/expr.rs:477–536` | `SurfaceSyntax.lean:148–166`; `SurfaceMachine.lean` (`rangeLo`, `rangeHi`, `rangeBody`, `beginRange`) |
| Target/index evaluation before the RHS, compound old-value capture | `crates/laser-pilot/src/eval/stmt.rs:213–262` | `SurfaceMachine.lean` (`placeIndex`, `prepareAssignment`, `assignment`) |
| Public signature and `! {trap}` row | `crates/laser-sema/src/effects.rs:55–102`; `crates/laser-sema/src/types.rs:91–123` | `SurfaceSyntax.lean` (`Function.public_`, `effects`, printer); `check_source.py` body extraction |
| Retained multiline expression continuations | Existing source continuation syntax in `scan.lsr:119–124,177–179` | `Expr.newline`, character-list printer, newline-preserving checker; evaluation erases only the layout wrapper |

[inferred] Semantic choices and boundaries, including decisions not dictated
by the brief:

1. **Retain the existing bounded semantics and proof interface.** The machine
   completes the checked, first-order frozen fragment; it is not a general
   adequacy theorem for every Laser program. Inout arguments are named whole
   roots, with transparent parentheses. Arbitrary projection inout, objects,
   higher-order calls and labelled/value breaks remain outside this fragment.
2. **Model shared scalar/record places by copy-in/copy-out.** Pilot actually
   lends shared places (`call.rs:661–680`). Arguments are evaluated left to
   right. Scalar and primitive-record defaults are value snapshots; buffers
   are read borrows. Each inout reservation precedes the next argument.
   Copy-out follows parameter order and also runs while unwinding a trap.
   Callee locals stay private; every shared heap byte/init bit crosses the call.
   This models the frozen functions' non-shadowed whole roots, not arbitrary
   lexical-shadowing programs.
3. **Keep local-root loans and buffer-region reservations separate.** Renamed
   buffer descriptors alias by region identity; scalar/record roots alias by
   binding identity in their call frame. Equal local and region *strings* do
   not create an alias. Repeated mutable roots, reads after mutable reservation,
   mutation after a buffer read borrow, and read-only mutable arguments trap
   with `E_ACCESS_CONFLICT`. A scalar value copied before a later mutable borrow
   remains its old value.
4. **Check mathematical results before encoding bits.** Signed i64/i53 values
   use mathematical `Int`; negative literals include the i64 minimum without
   first requiring its positive magnitude to fit. Multiplication, subtraction,
   negation, casts and shifts never silently wrap. Shift counts follow the
   source kind. Old natural-arithmetic lemmas now explicitly require
   `Unsigned kind`; their previous unrestricted kind parameter could not be
   retained after adding signed interpretations. Review fix round 1 preserves their entry/result domains but changes their
   source witnesses as documented below.
5. **Treat a trap effect row as permission, not a handler.** The two public
   rows are retained, printed and bound. They neither suppress overflow or
   assertion checks nor turn a trap into a return. Public visibility is also
   retained as signature metadata in this closed package.
6. **Check annotations at Pilot's actual timing.** Invariants are evaluated
   before the condition at loop entry and after every normal, continue, or break
   body; returns and traps skip the post-body checks. Decreases is evaluated only
   after a true condition, must be nonnegative, and must be strictly below the
   previous admitted iteration's value. A fresh nested loop starts with no
   previous value. False clauses use `E_INVARIANT_FAILED` or
   `E_DECREASES_FAILED`; expression failures propagate their original codes.
   `Surface.Exec` is the exact machine relation with complete permissions.
   Historical `ErasedExec` derivations are not source execution certificates.

### M3: terms and independent binding

[observed] `SurfaceTerms.lean` retains the original eight Function terms and
Token/State declarations. `SurfaceTermsScan.lean` adds six functions;
`SurfaceTermsNumber.lean` adds two; `SurfaceTermsLexer.lean` adds scan_line,
lex_spans, Refusal, Level and LexOut. Every term has a kernel-checked printer
literal equality. `SurfaceProgram.lean` assembles all **18 functions and five
declarations**, with declaration/layout schema facts. The source terms do not
read or decompile the frozen IR.

[observed] At stage 1, `check_source.py` read the `SurfaceTerms*.lean` files.
Review fix round 1 replaces that text extraction with evaluated, certified Lean
constant values and adds a Lean-side kind reconstruction checker. It binds
**23/23 declarations: 18/18 functions plus 5/5 value types**. Its selector handles
public functions and skips the signature effect-row braces before selecting the
body. Its lexer handles `=>`, `..`, `*` and `!`, while preserving numeric-literal
continuation rejection and newline boundaries. All original 56 regressions
remain; 33 new mutations give **89/89**. Mutations cover each added construct,
signed kind/cast/negation, match arms/defaults, both scalar and record inout
modes, root forwarding, Option operations, conditional arguments, assertions,
range endpoints, record construction/punning/copies, bool fields, shifts,
effect rows, public signatures and all three added schemas.

[observed] Differential testing caught an actual transcription defect:
`scan_line`'s `i - begin - 1` initially gave the final literal the default i53
kind. Nested type inference was corrected to retain the inner size operand's
kind; colour-token and mixed-punctuation executions then passed. No source,
frozen IR, expected output or regression acceptance condition was changed to
make that comparison pass.

### M4: executable evidence

[observed] `S6/SurfaceEvidence.lean` passes **2,282/2,282** source/frozen-IR
executions. It makes **2,477,024 byte/init pairs** of comparisons: every byte
and initialized bit of every passed buffer, plus 16-byte red zones on both sides
and the complete read-only threshold pool. Returns and every scalarized inout
field are compared separately. On nested traps, the comparison reads the
original entry frame's aliased cells, not the current callee's differently named
frame. Five cases require matching runtime traps and their partial effects.

| Direct entry | Cases |
|---|---:|
| letter, digit, hex, space, word | 256 each (1,280 total) |
| at | 2 |
| declaration | 8 |
| vendor_end | 5 |
| trimmed_end | 3 |
| punct | 640 |
| threshold_digit | 312 |
| number_overflows | 11 |
| scan_line | 11 |
| lex_spans | 9 |
| emit (additional already-proved helper trap case) | 1 |
| **Total** | **2,282** |

[observed] All fourteen functions lacking headlines have direct entries in this
suite. Inputs are synthetic dev inputs in the test source, not held-out corpus
inputs. The line/file cases cover ordinary tokens, exponent overflow and its
binary64 boundary neighbours, escapes, templates including a missing close,
colours, comments, declaration recovery using a whole previous Token record,
indentation, EOF dedents, saved-Level rollback, tabs and stopping after twenty
refusals. Traps cover malformed exponent subtraction, column subtraction,
nested emit bounds, an emit shift after three completed stores, and a root
assertion. Comparisons include unused output slots and Level padding, not only
published prefixes.

[observed] `S6/SurfaceConstructTests.lean` passes **26/26** generic construct
executions, plus its kernel examples and a source-call composition certificate.
It tests scalar/record snapshots before later mutable borrowing; mutable-root
aliases; read-after-mutable and mutable-after-read buffer conflicts; read-only
roots; separate local/region namespaces; parenthesized roots; nested effectful
arguments; copy-out on traps; captured range bounds and exits; Option traps;
short circuiting; name-based field puns; target/RHS order; and a 1,100-group
index. Kernel examples check signed endpoints, multiplication overflow, casts,
shift bounds, Option operations and field-kind preservation. The existing
`TemplateTests.lean` still passes its **14/14** differential comparisons and
eight kernel examples. The original atomic SurfaceTests also remain building.

### M5: files, verification and freeze

[observed] New files are `INTERFACE.md` and eight Lean modules:

| New file | Responsibility |
|---|---|
| `S6/SurfaceRuntime.lean:1` | Existing expression/heap model extracted from SurfaceEval; checked signed operations, Option and record reads |
| `S6/SurfaceMachine.lean:1` | Construct-based continuations, ordered roots, copy-out, finite paths and call preparation |
| `S6/SurfaceProgram.lean:1` | Complete eighteen-function/five-declaration source closure and schemas |
| `S6/SurfaceTermsScan.lean:1` | Remaining six scan helpers and printer equalities |
| `S6/SurfaceTermsNumber.lean:1` | Both numeric functions, including the complete threshold match |
| `S6/SurfaceTermsLexer.lean:1` | scan_line, lex_spans and three additional declarations |
| `S6/SurfaceEvidence.lean:1` | Complete-buffer, inout and trap differential evidence |
| `S6/SurfaceConstructTests.lean:1` | Generic execution regressions and kernel examples |

[observed] Existing semantic/interface changes are in `SurfaceSyntax.lean:11`,
`SurfaceEval.lean:8`, `SurfaceExecute.lean:11`, `SurfaceFlow.lean:14`,
`SurfaceScalar.lean:25` and `SurfaceTraps.lean:32`; binding changes are in
`SurfaceTerms.lean:25` and `check_source.py:15`. `Axioms.lean:1` imports the
complete closure and reports its new public certificates. Mechanical proof
repairs are in SurfaceLemmas, SurfaceIdent, SurfaceCondition, SurfaceEmitFacts,
SurfaceEmitRun, SurfaceTemplateFacts, SurfaceTemplateQuote and TemplateLoopJoint.
The latter two use annotation conversion instead of invalid inductive inversion.
At the stage-1 handoff all four headline files were byte-identical to that
worktree's starting HEAD. Review fix round 1 changes their source witnesses
to the exact permission-aware machine, as recorded below. Only `validator-s6/` changed. No file was staged,
committed, stashed or reset.

[observed] Final verification, with Lean invocations run sequentially and
`LEAN_NUM_THREADS=1`:

| Command | Final result |
|---|---|
| `lake build` from `validator-s6/` | Pass, **835 jobs**; 58 Lean files including all original/new modules. Warm final run under one second; observed peak about 0.9 GiB. |
| `lake env lean S6/Axioms.lean` | Pass, **72 reports**. Every report uses only permitted axioms; each of the four existing headlines has exactly `propext`, `Classical.choice`, `Quot.sound`. |
| `lake build S6.SurfaceEvidence` (serial dependency build) | Pass, **2,282/2,282**, **2,477,024** byte/init comparisons, five matching traps; fourteen unproved functions covered directly. Final evidence-module build took **176.5 seconds** locally. |
| `lake build S6.SurfaceConstructTests` (serial dependency build) | Pass, **26/26** executions and every kernel example/composition certificate. |
| `lake build S6.TemplateTests` (serial dependency build) | Pass, **14/14** and all eight existing kernel examples. |
| `lake env lean /tmp/s6-counts.lean` | Pass; independent coverage enumeration confirmed all fourteen remaining entries and five traps. The temporary file is not part of the package. |
| `python3 validator-s6/check_source.py --self-test` | Pass, **23/23** bindings and **89/89** regressions. |
| `npm run check` | Pass in **6.27 s**: budgets, **22/22** caps regressions, issue format; **129 LLP docs / 4,718 refs / 7,427 files**, zero reference/metadata errors. |
| Headline byte comparison, scope/staging and new-file checks | Pass; four unchanged headline files, 18 changed and nine new files, all within scope; new sources below 1,500 lines and without trailing whitespace. |

[observed] Construction used scoped `lake build S6.<module>` and temporary
`lake env lean` diagnostics. Initial elaboration/transcription failures were
repaired before the results above. A build launched from the repository root
failed for lack of a lakefile; all actual package checks used validator-s6's
pinned Lean 4.34.1. Two early incremental build invocations briefly overlapped;
this was corrected with a topological serial build driver for subsequent builds
and final checks. The first large String-printer check was stopped near the
memory ceiling (about 39.2 GiB observed RSS); the successful character-list
printer stayed around 1.2 GiB. Process memory was inspected with libproc for
this lane's recorded child processes; cancellation used the tool session when
cross-command signalling was denied. `.lake` was preserved; no clean or deletion
was run. There were no subagents or remote commands.

[inferred] The interface is frozen for the next lanes. `INTERFACE.md` gives the
exact headline pattern and all eighteen names, result/inout observations, call
preparation/body/effect lemmas, environment-adapter obligations, and disjoint
locations for new helper and scan-line proof files. The remaining helper,
scan_line, lex_spans and root-composition proofs are the follow-on work, not
unfinished stage-1 semantics. Full S6 and general Laser adequacy are not claimed.
Annotation failures are now explicit source traps; the review-fix section below records the repaired proof boundary. The repository
gate only sees tracked files: the orchestrator must rerun it after adding the
new files. No additional gate, dependency or tracker was introduced.

[observed] `git diff --check` passes. The final source-cap/scope audit includes
untracked files, which the repository gate cannot yet see. No `sorry`, added
axiom or `native_decide` is needed by the checked closure. The source checker,
all printer equalities and all final axiom reports are part of the package.

[observed] UTC checkpoints were read with `date -u`; times below are recorded
post-verification checkpoints, not official runtime timings. The six-hour hard
stop remains 2026-10-27T20:55:32Z. Stage 1 finished early because M5 was complete.

| Event | UTC |
|---|---|
| Start | 2026-10-27T14:55:32Z |
| M1: complete inventory | 2026-10-27T15:06:17Z |
| M2: complete generic semantics, construct tests and repaired original proofs | 2026-10-27T16:26:28Z |
| M3: 23 kernel/binding checks and 89 regressions | 2026-10-27T16:32:10Z |
| M4: final 2,282 executions, full-buffer comparisons and coverage audit | 2026-10-27T16:32:10Z |
| M5: report, interface and all required commands pass | 2026-10-27T16:36:32Z |
| End | 2026-10-27T16:37:48Z |


### Review fix round 1

[inferred] This round follows the orchestrator's F1–F7 brief, not a new human
ratification. Both blind reviews (`s6surf.sol.md`, `s6surf.grok.md`) were read in
full before edits. The four-hour clock began **2026-10-27T17:10:46Z** and ends
at **2026-10-27T21:10:46Z**. All edits remain within `validator-s6/`; no staging
or commit is performed. Earlier stage-1 counts above are historical.

[observed] F1: `SourceValues.lean` evaluates each fully qualified actual String
constant with its AST, kernel printer equality and kind certificate supplied
to `boundFunction`/`boundDeclaration`. The
checker rebuilds the imports and consumes fresh JSON, rejecting missing, extra,
duplicate constants and duplicate object fields. It never selects Lean text by
regex. The self-test reproduces Sol's live-definition reformat plus commented
replacement literal and changed Laser body. It rebuilds a source-only temporary
Lean package, verifies that the actual exported values are unchanged, and rejects
the source mismatch. The generated fixture lives in a temporary `raw/` directory outside the
repository and retains its Lean caches; the test does not delete a `.lake` directory.

[observed] F2: every package `.lsr` is scanned recursively. The exact import
allowlist is **empty** (there are no current imports). Import/alias/extension and
other namespace forms are rejected; every scanned declaration is fenced against
the source terms' free names and the exact current declaration set. Four
existing driver/test auxiliaries are explicitly allowed: main/main.lsr,
sample/tests.lsr, and short_circuit_reads plus directed_scalars/directed.lsr.
They are not in any bound term's free names; the free-name fence still applies
to them. Nested or unrelated new declarations are rejected conservatively. Relative paths prevent a nested basename from
impersonating an allowed definition. Regressions reject `import shadow.{Some}`,
a nested `Some` override, nested imports/types/impls and package symlinks.

[observed] F3: `Surface.Exec` is now a finite path of the actual `machineStep`
with a terminal endpoint and complete Scope/Machine permission state. Kernel
proofs establish soundness, completeness (existence of sufficient search fuel)
and deterministic results. `BodyPath`, `ExprPath`, `ArgumentsPath` and the loop
path rules derive transitions of that same machine and quantify over arbitrary
caller continuations. `callEntry` preserves outstanding reservations; calls
install actual read-only parameter names and restore the caller's metadata.
The historical weaker calculus and trap rules are explicitly `ErasedExec` and
`ErasedTraps`, with no bridge claiming they imply source execution. A kernel
regression proves that every exact execution of Sol's read-only-call attack has
`E_ACCESS_CONFLICT`; a separate call-composition proof includes actual callee
permissions, argument loans, copy-out and immutable caller result binding.
Effectful calls and `for` use the actual machine path, as INTERFACE.md requires.

[observed] F4: choice 6 and the previous annotation-erasure policy are withdrawn.
The machine checks each invariant before the first condition and after normal,
continue or break bodies; it checks nonnegative/strictly decreasing measures
only on true conditions. Nested loops reset previous measures; returns skip
post-body checks. False checks use Pilot's invariant/decreases codes; expression
traps propagate unchanged. All four headline source proofs now derive exact
body paths. The ident/template proofs establish each invariant and previous
rank rather than erasing them. Tests cover failed entry/post-body invariants,
normal/continue/break/return timing, false conditions, measure failures and
annotation-expression overflow. Differential cases include two scan_line
invariant failures and an ident_end invariant failure.

[observed] The forbidden-to-edit frozen IR loses expression diagnostic detail
inside annotation safety clauses: template_end's `limit+1` overflow at
`2^53-1` is IR `annotationFailure invariant`, whereas Pilot and the surface
report `E_OVERFLOW`. The differential case records and checks that distinction
explicitly; it is not counted as equal-code correspondence. It lies outside
the existing bounded headline entry contracts. No frozen IR was changed.

[observed] F5: INTERFACE.md prescribes arbitrary-caller IR/source joints,
complete return values and `SharedStateAgree` (entire heap/init functions and
every scalarized inout read through the captured entry frame), plus same-code
trap joints retaining partial effects. It names all eight State fields and
bad_col, gives no angle-bracket conjunct placeholders, and states the call-tree
composition argument. `SurfaceObservation.lean` defines these observations and
an exact `TrapPath`. The interface lists what each later lane must add to the
four existing root wrappers: full-program/environment adapters, joint packaging,
and admitted trap paths. This fix does not claim those remaining S6 refinements.

[observed] Necessary headline statement repairs: each old Context-only source
execution conjunct becomes `BodyPath` with actual read-only parameter names.
ident_end uses its actual parameter binding order; template_end additionally
existentially names final read-only locals. All original entry hypotheses, IR
run observations, return-value equalities, State-field equalities and full
heap/init equalities are retained. Source completion remains a conclusion.
The old source conjunct could not be retained as the trusted meaning after
permissions and loop annotations were made binding.

[observed] F6: `SurfaceTyping.lean` independently reconstructs literal/operand
kinds using Laser's expected-type inference (`check/expr.rs:207–322,724–751`),
including i53 defaults, sized opposite operands, typed lets, parameters, fields,
returns, casts and shifts. The kernel checks all eighteen function and five
declaration certificates. A one-literal u8→i64 mutation prints identically but
fails with `literal kind: carried i64, inferred u8`; the self-test also asks Lean
to certify that mutation and requires rejection. Printed syntax plus the
reconstructed kinds identifies the term; the external filesystem comparison
remains explicit evidence, not a theorem about Python.

[observed] F7: six scan_line cases start with `-` and reach vendor detection;
new invariant/overflow cases exercise F4. Read-only/source/constant descriptor
writes report `E_ACCESS_CONFLICT`, separately from index failures. Independent, kernel-checked
expected codes cover all eight trap codes and each trap-producing operation
family, including the pure evaluator's separate literal/match sites, so agreement between
two interpreters cannot hide a shared code typo. Complete buffer/init/inout and
partial-effect comparisons remain enabled.

[observed] Final verification and UTC timestamps follow the manifest below.

[observed] File manifest for this round (19 new, 35 changed):

| Created | Changed |
|---|---|
| `S6/SurfaceBytePaths.lean` | `INTERFACE.md` |
| `S6/SurfaceCallPaths.lean` | `PILOT.md` |
| `S6/SurfaceEmitExact.lean` | `S6/Axioms.lean` |
| `S6/SurfaceExact.lean` | `S6/EmitRefinement.lean` |
| `S6/SurfaceFrameExact.lean` | `S6/FrameRefinement.lean` |
| `S6/SurfaceFrameRawExact.lean` | `S6/IdentRefinement.lean` |
| `S6/SurfaceIdentExact.lean` | `S6/SurfaceConstructTests.lean` |
| `S6/SurfaceLoopPaths.lean` | `S6/SurfaceControl.lean` |
| `S6/SurfaceObservation.lean` | `S6/SurfaceEmit.lean` |
| `S6/SurfacePaths.lean` | `S6/SurfaceEmitRun.lean` |
| `S6/SurfacePredicatePaths.lean` | `S6/SurfaceEval.lean` |
| `S6/SurfaceReplay.lean` | `S6/SurfaceEvidence.lean` |
| `S6/SurfaceReplayLoops.lean` | `S6/SurfaceExecute.lean` |
| `S6/SurfaceReplayValues.lean` | `S6/SurfaceFlow.lean` |
| `S6/SurfaceScalarPaths.lean` | `S6/SurfaceFrame.lean` |
| `S6/SurfaceTemplateValues.lean` | `S6/SurfaceIdentRun.lean` |
| `S6/SurfaceTyping.lean` | `S6/SurfaceMachine.lean` |
| `SourceValues.lean` | `S6/SurfaceRuntime.lean` |
| `build_serial.py` | `S6/SurfaceScalar.lean` |
|  | `S6/SurfaceSyntax.lean` |
|  | `S6/SurfaceTemplateBody.lean` |
|  | `S6/SurfaceTemplateBranches.lean` |
|  | `S6/SurfaceTemplateDepth.lean` |
|  | `S6/SurfaceTemplateEffects.lean` |
|  | `S6/SurfaceTemplateEscape.lean` |
|  | `S6/SurfaceTemplateQuote.lean` |
|  | `S6/SurfaceTemplateQuotedBranch.lean` |
|  | `S6/SurfaceTests.lean` |
|  | `S6/SurfaceTraps.lean` |
|  | `S6/TemplateBodyJoint.lean` |
|  | `S6/TemplateEntryJoint.lean` |
|  | `S6/TemplateLoopJoint.lean` |
|  | `S6/TemplateRefinement.lean` |
|  | `S6/TemplateTests.lean` |
|  | `check_source.py` |

[inferred] Implementation decisions not dictated by the brief: define the trusted
relation directly over finite machine paths, keep the weaker historic auxiliaries
under explicit Erased names, and derive compositional path/CPS replay lemmas from
that machine. This permits kernel reuse of the existing finite IR histories
without an extra source-completion premise. Export printer and typing certificates
as required arguments of the same fully qualified term. Reject all non-bound
package declarations (apart from four explicitly listed existing auxiliaries)
and all symlinks conservatively. Raise only the template
evidence search budget to 4,000 after annotation steps exceeded its old 500-step
budget. Add a package-local serial build/RSS monitor; it never cleans caches.

[observed] Early diagnostics included one brief accidental overlapping build
while the evidence compiler was still active. I corrected the scheduling;
subsequent builds and final verification ran sequentially. No observed process
approached 40 GiB. Initial proof/elaboration failures, including two expensive
reflexivity attempts in the template examples, were repaired using kernel `cbv`.
No `sorry`, new axiom or `native_decide` remains. No cache was deleted.


[observed] Final verification (Lean commands serialized with
`LEAN_NUM_THREADS=1`; logs under `/tmp/s6-review-verification/`):

| Command | Result | Completed UTC |
|---|---|---|
| `python3 validator-s6/build_serial.py S6` | Pass; all S6 imports, including the four exact headlines and tests; the exporter is checked separately by the source command below | 2026-10-27T18:53:35Z |
| `cd validator-s6 && lake build` | Pass, **852 jobs**, including **70/70** construct and **14/14** template regressions | 2026-10-27T19:04:10Z |
| `cd validator-s6 && lake env lean S6/Axioms.lean` plus set audit | Pass, **101/101** reports use permitted axioms; all four headlines have exactly `propext`, `Classical.choice`, `Quot.sound` | 2026-10-27T19:04:11Z |
| `cd validator-s6 && lake env lean S6/SurfaceEvidence.lean` | Pass, **2,292/2,292** cases and **2,490,988** byte/init pairs | 2026-10-27T19:11:55Z |
| `cd validator-s6 && lake env lean S6/SurfaceConstructTests.lean` | Pass, **70/70**, the kernel-evaluated code oracles and exact call/determinism examples | 2026-10-27T19:11:57Z |
| `cd validator-s6 && lake env lean S6/TemplateTests.lean` | Pass, **14/14** and all eight kernel examples; loop-control examples now conclude exact Exec | 2026-10-27T19:11:59Z |
| `python3 validator-s6/check_source.py --self-test` | Pass, **23/23** bindings and **104/104** regressions, including the freshly rebuilt Lean comment attack and rejected wrong-kind certificate | 2026-10-27T19:14:09Z |
| `npm run check` | Pass, **22/22** caps regressions; issue format; **129 LLP docs / 4,736 refs / 7,446 files**, zero errors/unchecked | 2026-10-27T19:14:15Z |
| `git diff --check` | Pass | 2026-10-27T19:14:16Z |
| Scope/staging/source guards | Pass, **54 files** (19 created, 35 changed), all within validator-s6; no staged files; new sources below 1,500 lines; no proof escapes or source trailing whitespace | 2026-10-27T19:14:00Z |

[observed] The differential total includes **2,291 matching normal/trap
observations and one explicitly checked annotation diagnostic-loss case**.
There are 2,283 normal entries and nine required failures; eight failures have
matching codes/canonical annotation kinds, and the template overflow has the
frozen IR limitation explained above. Every case compares all selected buffers,
red zones, init bits and scalarized inouts. It is not an unrestricted equal-code
refinement of the frozen IR outside the entry contracts.

[observed] The final monitored verification peak was approximately **1.27 GiB**
per process; the monitor stops a recorded process above 40 GiB. Final checks
were sequential. No cache was deleted, and no file was staged or committed.
The stricter namespace check initially exposed the four existing auxiliaries;
its exact allowlist was corrected before the final 104/104 pass. All proof and
checker failures encountered in this round were repaired. The orchestrator
must re-run repository checks after adding the new files, since the caps gate
only promises coverage of tracked files.

[observed] Per-finding clock (from `date -u` and command completion records):

| Milestone | UTC |
|---|---|
| Start | 2026-10-27T17:10:46Z |
| F1/F2 initial exporter/import regressions, 97/97 | 2026-10-27T17:14:28Z |
| F3 exact relation, reverse direction and all four migrated headlines built | 2026-10-27T18:53:35Z |
| F4 annotation replay and expanded differential verification | 2026-10-27T19:11:55Z |
| F5 complete joint/return/inout/trap interface and composition obligations recorded | 2026-10-27T19:09:36Z |
| F7 all eight trap-code oracles, vendor and invariant cases checked | 2026-10-27T19:11:57Z |
| F1 final rebuilt-comment attack, F2 recursive fence, F6 all 23 kind certificates and rejected mutation | 2026-10-27T19:14:09Z |
| End | 2026-10-27T19:17:31Z |

[observed] All F1–F7 repairs are closed in this tree. Remaining whole-program
proof work is the later lanes' joint/environment/trap packaging listed in
INTERFACE.md, not an assumed source-completion premise. The frozen annotation
expression diagnostic loss outside the bounded contracts remains explicit.

[observed] Post-report `npm run check` also passed (4.91 seconds, same counts);
`git diff --check` passed again. Total wall clock: 2h 6m 45s, within the four-hour box.

## Helpers and joint interface

[observed] Lane sc-s6help continuation started 2026-10-27T19:56:39Z.
M0 extended completed 2026-10-27T20:00:35Z (3m 56s): all sixteen
`Joint.Entry` predicates and both `letter_normal` and `at_normal` build.
The readiness marker is `S6/JOINT-READY.txt`; entry definitions are frozen.

[observed] M1 completed 2026-10-27T20:08:52Z: all eight leaf `Normal` and
eight companion `Trap` facts build under the identical entry predicates.
`threshold_digit` uses one generic numbered-table lookup induction and one
kernel reduction checking all 309 rows. Source paths retain actual Scope
permissions and quantify over arbitrary continuations.

[inferred] (orchestrator brief) The entry contracts add full source reads,
complete memory/init equality, source descriptors and record schema to S3.
Implementation adds explicit source permission facts for fresh bindings,
writable State and template token-region reservations; S3 alone cannot
constrain those source facts. No caller restriction or completion premise
is added. The generic trap proof compares finite IR prefixes with the
proved normal segment; any later caller failure is outside `Within`. Thus
these bounded successful S3 entries admit no guard/annotation failure.

[observed] M3 completed 2026-10-27T20:36:47Z: `ident_end`, `emit`, `frame`
and `template_end` each have a `Joint.Normal` and `Joint.Trap` fact with
`SharedStateAgree`. Template replay now retains actual inherited loans and
reservations and uses `fullLayouts`/`fullProgram`; its initialization clears
only the source bindings it actually introduces. The original headline
statements and original surface meanings remain unchanged.

[observed] At this point `declaration` also has both joints, for 13 of the
16 functions. `vendor_end`, `trimmed_end`, and `number_overflows` remain.

[observed] M2 completed 2026-10-27T21:43:26Z: `declaration`,
`vendor_end`, `trimmed_end` and `number_overflows` have both joints.
All sixteen functions now have the frozen `Normal` and `Trap` statements.
The numeric proof strengthens the S3 safety summary with finite mantissa
and exponent histories and a value witness, then reconstructs exact source
paths. Both padding proofs establish that an admitted padding loop returns
false before crossing the nonzero threshold digit at index 308.

[observed] Supplementary adapter checked 2026-10-27T21:47:33Z:
`Joint.Entry.emit_fields` in `S6/JointFields.lean` permits State fields in
any order while requiring identical named reads. The equivalence theorem
`Joint.Entry.emit_fields_iff_canonical` relates this new predicate to the
original `Entry.emit` at an explicitly normalized Scope. Its new
`emit_fields_normal` and `emit_fields_trap` facts preserve all eight State
inouts and full memory/init equality. **No frozen Entry definition changed.**
`S6/Joint.lean` retains its M0 SHA-256:
`10400e8a04718b50a24cf1c8372d0af0f2e43f77edb62224d23cfbd25d2edc93`.

[inferred] This adapter is needed for caller composition because the observed
`Surface.Target.write` operation puts an assigned field at the front of its
record; an exact ordered-record entry read is stronger than field
correspondence. The adapter is additional, and does not silently replace any
of the sixteen original contracts.

[observed] M4 completed 2026-10-27T21:55:32Z. The bundle
`S6.Joint.HelpersReady` and proof `S6.Joint.helpers_ready` are in
`S6/JointHelpers.lean`. They expose sixteen frozen Normal/Trap pairs, plus
the supplementary emit-fields pair. `S6/HelperAxioms.lean` is the public
axiom barrel; `S6.lean` imports it.

[observed] The lane corpus has **406 audited theorems: 138 generic and 268
per-function/aggregate**. There are 400 public declarations and six private
declarations. Generic counts cover arbitrary-term path/replay, scalar,
permission, memory, record and finite-history support; concrete source/IR
certificates, function headlines and the aggregate bundle are counted in the
second group. Generic replay support is in `ScopedReplay`, `TemplateReplay`,
`History`, `Completion`, `NumberSigned`, `Loop`, `Memory`, `Traps`, and selected
term-independent lemmas in the other modules. All six private helpers have
local `#print axioms` lines; their reports are checked alongside the 400
public reports. Every reported dependency is among `propext`,
`Classical.choice`, and `Quot.sound`.

[observed] Final verification commands and results:

| Command | Result |
|---|---|
| `lake build S6.Joint` | M0 passed, 623 jobs; letter and at smoke joints |
| `python3 build_serial.py S6.Helpers.Leaves` | M1 passed; all eight leaf pairs |
| `lake build S6.Helpers.Template S6.Helpers.Emit` | M3 passed, 856 jobs |
| `lake build S6.Helpers.Trimmed` | Passed, 901 jobs |
| `lake build S6.Helpers.Vendor` | Passed; both complete vendor joints |
| `lake build S6.Helpers.Number` | Passed, 1044 jobs |
| `lake build S6.Helpers.EmitFields` | Passed; supplementary order-independent State adapter |
| Serial import build of `S6.HelperAxioms` using `build_serial.run_checked` | All helper imports and bundle passed after fixing two bundle namespace qualifications |
| `lake build` | Passed, 1173 jobs; final measured peak 1.15 GiB |
| `lake env lean S6/HelperAxioms.lean` | 400 public audits passed; six local private reports from the successful build also passed |
| `python3 check_source.py --self-test` | 23/23 source round trips and 104/104 normalization/mutation regressions passed |
| `npm run check` | Passed: 22/22 caps regressions, issue format, and ref-check (129 LLP docs, 4822 refs, 0 errors, 0 unchecked) |
| `git diff --check` | Passed |

[observed] Development also checked the new individual modules with
`lake env lean S6/Helpers/<module>.lean` and serialized target builds.
Intermediate elaboration failures were repaired before the final build.
One initial central-audit attempt used private kernel names that Lean's
identifier parser rejected; the final audit keeps private audit lines in
their defining modules. The final build and reports contain no failed
proofs or unexpected axioms.

[observed] The monitored vendor-prefix build peaked at 11.26 GiB; the trimmed
IR certificate peaked at 3.72 GiB. No cache was cleaned or deleted.
[inferred] Two early checks did not enforce serialization: the multiple-target
M3 build and a scoped-replay check before the trimmed IR shell cell was
reaped. They may have overlapped compiler processes; no process-count trace
was retained for those invocations. Subsequent builds and final verification
were serialized, with the monitored build wrapper retaining child PIDs and
stopping a child above 40 GiB.

[observed] Files delivered: the extended, subsequently frozen `S6/Joint.lean`;
74 new modules under `S6/Helpers/` (8748 lines total); new
`S6/JointFields.lean`, `S6/JointHelpers.lean`, `S6/HelperAxioms.lean`, and
`S6/JOINT-READY.txt`; an import in `S6.lean`; and this appended report in
`PILOT.md`. The helper modules cover leaves, exact source permissions,
record/memory operations, template replay, backward trimming, vendor calls,
finite numeric histories, signed arithmetic, and the common proof
combinators. The largest helper source file is 462 lines. The frozen IR,
existing validator proofs, and source meanings were not edited.

[inferred] Proof-organization decisions beyond the brief: retain arbitrary
inherited source permissions explicitly; prove admitted failure impossibility
once from successful checked segments; strengthen weak numeric/vendor safety
summaries with finite value histories; use the final threshold digit to close
both padding proofs; and add the explicit emit field-order adapter. None
changes a frozen entry definition or restricts IR callers. No source-completion
premise is used by a helper joint.

[observed] The required M0–M4 work is complete. No proof obligation remains
open in this lane. New files were deliberately not staged: repository checks
inspect tracked files, so the orchestrator must rerun the gate after adding
the delivered files. The explicit Lean imports build all new proof modules.
No commits or other git mutations were performed by this lane.

[observed] Timing (UTC): start 2026-10-27T19:56:39Z; M0 2026-10-27T20:00:35Z;
M1 2026-10-27T20:08:52Z; M3 2026-10-27T20:36:47Z;
M2 2026-10-27T21:43:26Z; M4 2026-10-27T21:55:32Z;
end 2026-10-27T21:57:28Z. Elapsed wall clock: 2:00:49; within the restarted eight-hour box.

## scan_line

**Status:** M1–M4 complete, including both unconditional theorems.
**Author:** Codex, lane sc-s6scan
**Started:** 2026-10-27T20:01:31Z
**Continuation started:** 2026-10-28T00:05:09Z
**Deadline:** 2026-10-28T06:01Z

[inferred] (orchestrator) The assignment is LLP 0002.003.001 §8's scan lane:
prove the actual `scan_line` surface term under the twelve immediate callee
joints, then close those hypotheses with `helpers_ready`. The continuation
explicitly requires the supplementary `emit_fields` pair. No helper joint,
frozen IR, `Joint.lean`, or other validator package was changed. Nothing was
staged or committed.

[observed] The four requested theorems are kernel checked:

- `S6.ScanLine.scan_line_normal : Callees → Joint.Normal scanLineFn scanLine ScanLineEntry`;
- `S6.ScanLine.scan_line_trap : Callees → Joint.Trap scanLineFn scanLine ScanLineEntry`;
- `S6.ScanLine.scan_line_normal_closed : Joint.Normal scanLineFn scanLine ScanLineEntry`;
- `S6.ScanLine.scan_line_trap_closed : Joint.Trap scanLineFn scanLine ScanLineEntry`.

[observed] [Normal.lean](S6/ScanLine/Normal.lean) constructs the checked IR
segment and the actual source `BodyPath`, with matching u32 return, entire
memory and initialized-bit functions, all eight State fields (`ntok`, `nref`,
`depth`, `line`, `base`, `seen`, `first`, `second`) and `bad_col`.
[Closed.lean](S6/ScanLine/Closed.lean) instantiates `Callees` from
`Joint.helpers_ready`; its emit members are `emitFieldsNormal` and
`emitFieldsTrap`. Both IR and source caller continuations remain arbitrary.
There is no source-completion, search-fuel, or empty-caller hypothesis.

[observed] `ScanLineEntry` retains S3's `ScanReady`, its exact input bundle,
matching source descriptors/State/scalars, writable `s` and `bad_col`, free
local loans and the token-region permission needed by nested inout calls.
`NoFailure.lean` discharges the trap joint by S3's checked completion and the
`Within` boundary: an admitted failure cannot precede that return, and a path
past it pops a caller. This is a proved exclusion of the trap antecedent,
not an omitted State or diagnostic observation.

### Composition and the emit review fix

[observed] `Callees.emit_joint` uses `Entry.emit_fields` for both normal and
trap joints. `EmitScope.lean` prepares the six arguments in written order,
including the toks reservation and the subsequent State loan. `EmitCallee.lean`
applies the assumed joint at that actual, unnormalized entry. It reuses the
helper lane's existing actual-scope source certificate only to identify the
returned record by machine determinism. `EmitCall.lean` performs the real IR
return and source copy-out. No caller proof uses `emit_fields_iff_canonical`,
`canonicalScope`, or the frozen `emit_normal` at a real call.

[observed] `FieldsAgree` now retains the field-name schema as well as all eight
values. Field writes preserve the machine's move-to-front order. The seven
unfinished `RecordTransport/` modules from session 1 were removed; no record
normalization transport is built or used.

[observed] `FrontJoint.lean`, `VendorContext.lean` and `Dispatch.lean` compose
the actual byte read, whitespace/comment tests, diagnostic conversion, vendor
binding and complete nested dispatcher. `ArmResult` is one shared endpoint
relation. `CommitJoint.lean` joins every successful arm through classification,
seen increment and emit. `Body.lean` and `OuterLoop.lean` use one outer rank
induction, with the actual invariant checks on continue/break and the actual
previous rank. `LoopHeader` preserves unrelated inherited readonly names;
mutable `kind` is installed when the source reaches its binding.

[observed] Shared adapters resolve two weaknesses of the frozen observations:
`returnValues` alone does not identify a source value constructor, and a joint's
normal segment alone does not select the same pending return as a stronger S3
footprint specification. `ResultShape/`, `Plain/`, `ReturnBoundary.lean` and the
caller-transport modules provide checked local adapters. They add no helper
normal/trap theorem and assume no source execution.

| Arm | First selected-arm check, UTC on 2026-10-27 | Generic composition and concrete work |
|---|---|---|
| Whitespace | 20:27:39 | Generic binding, scalar call, increment and continue; complete outer continue edge now included. |
| Identifiers/vendor | 22:57:10; vendor prelude 22:59:53 | Generic conditional/call/copy-out and assignment joins; shared unsigned-kind and pending-return adapters were needed. |
| Decimal numbers | 22:29:53 | One generic cursor loop serves whole/fraction/exponent scans; concrete fraction/sign/exponent prefixes and the actual overflow call select refusal 3 or kind 2. |
| Quoted strings | 21:16:13 | One nested rank induction; four source byte/escape prefixes pair ten inherited S3 cases. The six valid escapes share one certificate; refusals 4/5 retain the actual cursor and bad_col. |
| Templates | 23:35:38 | Generic reservations, Option call/unwrap and source restoration; the None/Some choices retain scratch writes and refusal 6. |
| Hex colors | 23:50:58 | Generic cursor/control rules; the IR adapter reuses seven byte ranges plus stop, and 44 count/following-byte cases plus the invalid-count case. These are concrete case applications. |
| Punctuation | 23:20:55 | Generic lookahead, scalar call, cursor charge and field writes; one opening and one closing depth certificate cover every bracket byte and refusal 7. |

[observed] All these selected arms are integrated into the complete body and
headline as of 2026-10-28T00:54:58Z. There are **zero new per-branch execution
histories or per-branch effect relations**. The concrete certificates above are
not counted as generic rules.

[observed] The complete scan folder contains **136 Lean modules, 12,659 lines,
and 602 explicit theorem declarations**; the largest file has 346 lines. A
source-declaration count separates **332 theorems in 58 shared rule/adapter
modules** from **270 in 78 concrete source/control modules**. The shared group
covers scope/heap/permission updates, caller and return adapters, value-shape
preservation, generic loops/calls, and the common emit boundary; the concrete
group includes syntax equalities, selected-arm certificates, selectors and
function assembly. These counts include session 1 and exclude inherited S3
proofs and the helper lane. They are not a claim that 332 new language-semantic
rules were required.

### Checkpoints and verification

[observed] Checkpoint timestamps are captured `date -u` observations after the
corresponding successful check, not inferred process-completion times.

| Checkpoint | UTC |
|---|---|
| Original start | 2026-10-27T20:01:31Z |
| M1 original callee bundle and local entry | 2026-10-27T20:04:20Z |
| Conditional trap joint | 2026-10-27T20:07:55Z |
| Continuation start | 2026-10-28T00:05:09Z |
| Actual emit_fields call/return checked | 2026-10-28T00:14:05Z |
| Common classification/emit commit checked | 2026-10-28T00:19:11Z |
| Whole dispatcher and vendor context checked | 2026-10-28T00:46:00Z |
| M2 integrated; M3 conditional and closed joints checked | 2026-10-28T00:54:58Z |
| Full package build checked | 2026-10-28T00:56:51Z |
| Explicit axiom audit and source self-test checked | 2026-10-28T00:57:57Z |
| M4 / end | 2026-10-28T01:01:03Z |

[observed] Final verification:

| Command | Result |
|---|---|
| `lake build S6.ScanLineAxioms` | Pass, 2,861 jobs; all four headlines use exactly the three standard axioms. |
| `lake build` | Pass, 2,874 jobs; 2,155 printed axiom reports contain no nonstandard axiom. |
| `lake env lean S6/ScanLineAxioms.lean` | Pass, 27 explicit reports; each uses a subset of `propext`, `Classical.choice`, `Quot.sound`. |
| `python3 check_source.py --self-test` | Pass, 23/23 source round trips and 104/104 normalization/mutation regressions. |
| `git diff --check` | Pass. |
| `npm run check` | Pass, all seven budget categories, 22/22 caps regressions, issue formatting, and 129 LLP documents / 5,436 references with zero errors or unchecked references (tracked files). |

[observed] Development used targeted `lake build S6.ScanLine.<module>` checks;
transient elaboration/type failures were repaired before these final successful
builds. A source scan finds no `sorry`, added `axiom`, or `native_decide` in the
scan folder. The repository gate sees tracked files; the orchestrator must
repeat it after adding the new modules, as required by the lane brief.

[inferred] Decisions not fixed by the brief: strengthen the local field
invariant with its exact name schema; remove the abandoned record transport;
identify emit's actual returned record through the helper lane's existing
source certificate and machine determinism; use finite initialized-read/at
control certificates for the common front; use shared endpoint relations and
one rank induction for the outer loop; and preserve inherited readonly names
until the mutable source binding actually executes. No new process apparatus
or check was added.

[inferred] Revised remaining estimate: **12–24 lane-hours for lex_spans plus
root composition** (9–18 for lex_spans, 3–6 for closing root execution and the
source-to-image observation). The actual-scope emit boundary, arbitrary caller
transport, complete State comparison, selectors and shared loop joins are now
available. Multiple mutable roots, rollback/recovery buffers and the returned
LexOut schema still need measurement in lex_spans. The scan lane is complete;
those whole-lexer obligations remain outside this assignment. Nothing observed
here triggers the 40-lane-hour scan stop rule.

[observed] M4 completed at 2026-10-28T01:01:03Z, 4:59:32 after the original
start, inside the original ten-hour box. No lane obligation remains open.

## Fix round 1: scan_line entry field order

[observed] The former `ScanLineEntry` required exact declaration-order State
equality. The caller's line increment and classification resets move written
fields to the front, making that clause false at lexer.lsr:287. It now uses
`Joint.FieldEntry.state`. `scan_line_normal` obtains `FieldsAgree` from the
actual record's named lookups; its `BodyPath` still starts at the given `entry`.
The trap proof reads only `ScanReady` and IR inputs. All four conditional/closed
headlines check with the new entry. `Joint.lean` is unchanged, and no Scope
normalization or canonical-entry transport is used.

[observed] `S6/ScanLine/EntryWrite.lean` proves `state_field_write` for every
name in `stateNames`, and `state_of_field_write` for an observed successful
`Target.write`. The output retains the actual move-to-front record, loans and
readonly roots. `state_write_value` checks the updated field's value against
`stateFields`: line/first/second are u32; the other five are size. The module
also identifies the exact lex_spans literal, proves its expression and mutable
binding paths, and proves the resulting fresh State satisfies field entry.
These eight new lemmas are included in `ScanLineAxioms.lean`.

[observed] Every other entry clause was checked against lexer.lsr:249–287,
the earlier line prelude, and the source call-entry rules. No additional false
clause was found; none was weakened:

| Clauses | Evidence at the real call |
|---|---|
| `ScanReady`, exact IR inputs | Existing S3 `RootSplit.IndentScan.scan_ready`, `scan_ready_entry` and `scan_call_checked` establish the bounds, byte tests, token prefix, credit and scalar bundle. The three flags are reset immediately before the call. |
| Source/token descriptors | The call forwards b/toks with their respective read/inout modes and unchanged descriptors. |
| start/end/bad_col reads | Arguments pass pos as start and end as end; bad_col is initialized to u32 one at line 250 and is untouched before the call. |
| Writable s/bad_col, available locals | Both parameters are inout; callee readonly names are b/end/start, and callee local loans are empty. |
| Free toks reservation | `beginArguments` installs the saved caller reservations at body entry; argument-preparation reservations do not become inherited callee reservations. Root and completed nested calls leave no toks reservation there. |
| Entire memory/init equality | Scalar/record argument capture and descriptor preparation do not write shared memory. |

[observed] Fix started 2026-10-28T01:03:38Z. Item clocks (all UTC):

| Item | Start | End |
|---|---|---|
| 1. Replace State entry clause | 2026-10-28T01:04:32Z | 2026-10-28T01:04:32Z |
| 2. Recheck four headlines | 2026-10-28T01:04:36Z | 2026-10-28T01:06:41Z |
| 3. Write preservation and literal base | 2026-10-28T01:05:08Z | 2026-10-28T01:08:05Z |
| 4. Audit remaining clauses | 2026-10-28T01:06:36Z | 2026-10-28T01:07:17Z |
| 5. Report and final verification | 2026-10-28T01:08:05Z | 2026-10-28T01:11:10Z |

[observed] Final verification passed:

| Command | Result |
|---|---|
| `lake build` | 2,875 jobs; all 2,195 printed axiom reports use permitted subsets. |
| `lake env lean S6/ScanLineAxioms.lean` | 35/35 reports use permitted subsets; each of the four headlines uses exactly `propext`, `Classical.choice`, `Quot.sound`. |
| `python3 check_source.py --self-test` | 23/23 source round trips; 104/104 normalization/mutation regressions. |
| `npm run check` | Passed, including 22/22 caps regressions and 5,437 references with zero errors or unchecked references. |
| `git diff --check` | Passed, including the new module through the temporary index. |

[observed] The sandbox denied writes to the shared Git metadata. A temporary
index and object directory under `/tmp` marked the new module intent-to-add
for the tracked-file gate. The actual index remains unchanged; nothing is
staged or committed. Development encountered and fixed two record-layout
parse errors before the successful checks. The fix finished before 03:05 UTC.

## lex_spans

[inferred] Lane sc-s6lex implements the orchestrator's root joint assignment.
The entry and all source paths use the actual Scope; no source record is
canonicalized. `Joint.lean`, the frozen IR and all existing helper/scan statements
remain unchanged. This lane performs no staging or commits; the orchestrator owns integration.

[observed] Milestones (UTC, checkpoints captured with `date -u`):

| Milestone | UTC | Result |
|---|---|---|
| Start | 2026-10-28T01:13:26Z | Rules and frozen contracts read. |
| M0 | 2026-10-28T01:16:04Z | Entry built and frozen; clause/source pointers in `S6/LexSpans/M0.md`. |
| M2 | 2026-10-28T01:29:35Z | `lex_spans_trap_closed` built, with exactly the three permitted axioms. |
| M1 | 2026-10-28T04:55:25Z | `lex_spans_normal_closed` built, with exactly the three permitted axioms. |
| M3 | 2026-10-28T04:59:46Z | Full build, axiom audit, source regressions and repository checks passed. |

[observed] `S6.LexSpans.root_entry` in `RootWitness.lean`
constructs the frozen entry at a source parameter Scope from S3's raw root input.
`IRInit.lean` and `IRBody.lean` generalize S3's checked root stages to the joint's
allocated frame and initial initialization map; `IRContinuation*.lean` extends
only the active or suspended root continuation, preserving every state bit.
`SourceAsserts.lean` proves the five actual source assertions as a permission-aware
prefix. `Closed.lean` composes `helpers_ready` and `scan_line_normal_closed`
into `lex_spans_normal_closed`: the outer line loop, indentation and both stack
copies, the actual `ScanLineEntry` call, refusal recording, closing emits, and
the `LexOut` return. The result preserves equality of every heap byte and
initialization bit, including all four inout buffers. Every emit uses the
field-order-independent entry at its actual caller Scope.

[inferred] Internal loop views carry a writable `consumed` local so refusal
code 20 can assign the consumed prefix. The fresh mutable binding establishes
this permission. An internal value-schema invariant preserves State field
kinds through callee copy-out. Neither fact strengthens the frozen entry.

[observed] `FrameReady`'s existing call-rank clause implies the root caller stack
is empty (`root_frame_callers`): lex_spans has the maximum frozen rank, four.
`LexSpansEntry` adds no empty-caller premise. The theorem types retain the frozen
joint's quantification over configurations and caller stacks.

[observed] Trap coverage is exactly `Joint.FailureCode` and `Joint.Within`:
guard failure, invariant failure, rank failure and decrease failure, including
nested callees and partial writes. `lex_spans_ir` supplies checked completion;
`checked_no_within_failure` excludes those antecedents before the captured return.
Malformed execution, exhaustion and failures in the later continuation are not
admitted by the frozen Trap interface. This proof assumes no source execution.

[observed] Final verification:

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build` | 3,050 jobs; all 2,332 printed axiom reports use permitted subsets. |
| `LEAN_NUM_THREADS=1 lake env lean S6/LexSpansAxioms.lean` | 3/3 reports use exactly `propext`, `Classical.choice`, `Quot.sound`, including both closed headlines and `root_entry`. |
| `python3 check_source.py --self-test` | 23/23 source round trips; 104/104 normalization/mutation regressions. |
| `npm run check` | Passed: 22/22 caps regressions; 5,612 references, zero errors or unchecked references. |
| `git diff --check` | Passed. A separate read of all 175 proof/audit modules found no trailing whitespace or files over 1,500 lines; the largest is 274 lines. |

[observed] The frozen entry's SHA-256 remains
`9d3a7611f6f50e0099befb2b3ea8ae3688855b8fee51c5c5c79ba1c85bfe1c7d`.
The joint, helper/scan contracts and frozen IR have no changes from b4b4288e.
The repository gate inspects tracked files; the newly created, untracked modules
are covered by the Lean import closure and the separate size/whitespace check.
The orchestrator must rerun the tracked-file gate after adding them. This lane
has not staged or committed anything. No proof obligation remains open.

## root

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — close the source root before changing the S6 audit claim. -->

[observed] Lane `sc-s6root` started at **2026-10-28T01:35:31Z** (`date -u`).
The final M1–M4 proof modules were rechecked through `S6.RootAxioms` at
**2026-10-28T01:45:35Z**; the direct axiom audit finished at
**2026-10-28T01:46:30Z**. These are UTC milestone recheck timestamps, after
specializing the record-return adapter, rather than reconstructed timestamps
for the earlier development attempts.

[inferred] Governing context: LLP 0002.003 §§3.1, 3.3 and 4 (the theorem,
shared entry/observation and S6 exit), and LLP 0002.003.001 §8 (the source
semantics/joint method), both in-flight Draft rationale. Foundation is empty.
The concrete frozen obligations are `INTERFACE.md`, `S6/Joint.lean` and
`S6/LexSpans/Entry.lean`. This lane changes none of them.

### M1–M4: conditional root closure

[observed] `S6/Root/Entry.lean` defines `sourceEntry` with exactly the five
source descriptors, n, tok_cap, S3's entry memory/init map, empty loans and
reservations, and the source parameters' actual readonly names. `sourceStart`
adds the empty root continuation. `root_entry` proves **every clause** of the
unchanged `LexSpansEntry` from `InputContract lexerS3 a m` and the actual
`entryStart lexerS3 a m = .ok ir`. `root_frame_ready` also derives allocation,
parameter reads, type compatibility, fresh temporaries and caller-rank facts.
No output/scratch initialization or source completion is assumed.

[observed] `S6/Root/Source.lean` defines `SourceRun` by permission-carrying
`Exec`, returning a source record in exact LexOut declaration order.
`lexOut_of_path` derives its names (`ntok`, `nref`, `consumed`) from the actual
source path. `sourceObservation` applies the shared `observeChecked` to those
fields and the final source heap/init map. `source_run_executable` supplies
finite executable search fuel; `source_run_no_failure` excludes any terminal
source error by exact-machine determinism.

[observed] The local `S6/Root/ResultShape/` adapter specializes the existing
scan lane's result-shape invariant to record field names. It follows actual
machine steps, including calls, loop checks, failures and record construction.
Nested calls cannot replace the root's return shape. It does not reorder a
Scope, assume a source run, or prove a new semantics.

[observed] `S6/Root/IR.lean` closes the root continuation: `bodyEntry` removes
only the already-installed body task before invoking `Checked`, which prepends
that task itself. `root_body_start` proves that this gives the exact original
`entryStart` configuration. The empty IR caller stack is established only in
this root wrapper. `checked_root_result` uses the completed observed IR run
to discharge the pending return's type/arity check; an invalid pending return
would contradict deterministic IR completion. `source_to_ir`, conditional on
`Joint.Normal`, concludes source completion, the complete flattened LexOut,
**all memory bytes and init bits**, and `sourceObservation = observeResult`.
It assumes no source execution.

[observed] `S6/Root/Refinement.lean` proves `source_refines_of normal trap
image proved : SourceRefines image`, keeping `proved : Refines lexerS3 image`
as its hypothesis. `SourceRefines` retains ProgramContract, image compatibility,
coverage, the exact `∀ a m initial` prefix and all three entry predicates,
`RefinesAt` with every safety conjunct, and the universal ABI suffix. Its added
`SourceRefinesAt` uses the IR fuel/result and machine fuel/result/observation
obtained from that same `RefinesAt` witness. `SourceTraps`, proved using the
supplied `Joint.Trap`, closes every admitted equal-code root failure and retains
complete shared state at that failure. Normal completion already excludes a
source failure by source determinism; the trap joint is used for this additional
explicit failure correspondence.

[inferred] Decisions local to this lane (orchestrator brief, not human
ratification):

1. Keep LexOut's runtime fields as `Val`, preserving the exact returned source
   values. The source path proves names/order; flattened-return equality proves
   the three raw u64 fields and their natural counts. No source value or Scope
   is reconstructed from an IR value list.
2. Specialize the scan lane's syntax/continuation invariant in a new namespace
   for record names, rather than change its existing theorem statements.
3. Retain the whole existing refinement/ABI package and add explicit trap
   correspondence to `SourceRefines`, beyond the required matching normal run.
4. Leave the V2 instantiation to integration. S6 currently requires only
   `laser-validator`; V2 also brings `laser-s4v2r`, `laser-s4homes` and
   `laser-s4shape`. No dependency/configuration change is needed for the generic
   theorem. The integration module needs `import S6.Root.Refinement` and
   `import S4V2R.V2.Headline`, then applies `source_refines_of normal trap
   S4V2R.V2.shapeRecipeImage.toArtifact S4V2R.V2.lexer_shape_recipe_refines`.

[observed] Remaining integration: supply the parallel lex_spans lane's
`lex_spans_normal_closed` and `lex_spans_trap_closed`, instantiate the chosen
image, then update audit generation/receipts. This lane makes no unconditional
source-to-image claim and does not edit `AUDIT.md` or its generator. No commit
or Git index mutation is made here.

### Draft replacement for AUDIT.md item 6

[inferred] **Draft for the orchestrator; activate only after both lex_spans
joints and the selected image instantiation have been kernel checked and the
source binding checker has passed on the audited checkout.** Suggested item:

> 6. Laser source binding and fragment surface meaning: the selected image
> refines the checked-in source terms through `S6.Root.source_refines_of` and
> the closed lex_spans normal/trap joints. The Rust parser, checker and fragment
> producer are no longer trusted for the correctness of this bound fragment.
> The source syntax, arithmetic, permissions, control flow, declarations,
> literal-kind reconstruction, root entry and observation definitions below
> are trusted to express the intended Laser meaning and boundary. Lean checks
> the root/helper/joint proofs. The independent binding checker is trusted to
> identify those Lean terms with the actual source bytes and declaration
> environment, including its stated lexical normalization. Its filesystem I/O,
> Python 3 runtime/standard library, and Lean export execution are outside the
> kernel theorem. The claim covers the bound closed lexer fragment, not a
> verified Rust producer or arbitrary Laser programs.

[observed] The exact 85 Rust paths removed from item 6's correctness trust
set are the current files under its four existing directory entries plus its
four explicit single-file entries:

```text
crates/laser-core/src/diag.rs
crates/laser-core/src/divergence.rs
crates/laser-core/src/json.rs
crates/laser-core/src/lib.rs
crates/laser-core/src/sha256.rs
crates/laser-core/src/source.rs
crates/laser-core/src/span.rs
crates/laser-syntax/src/ast.rs
crates/laser-syntax/src/forms.rs
crates/laser-syntax/src/ident.rs
crates/laser-syntax/src/lexer.rs
crates/laser-syntax/src/lib.rs
crates/laser-syntax/src/parser/composition_tests.rs
crates/laser-syntax/src/parser/divergence_tests.rs
crates/laser-syntax/src/parser/divergences.rs
crates/laser-syntax/src/parser/expr.rs
crates/laser-syntax/src/parser/items.rs
crates/laser-syntax/src/parser/nodes.rs
crates/laser-syntax/src/parser/pass2_tests.rs
crates/laser-syntax/src/parser/patterns.rs
crates/laser-syntax/src/parser/record_update_tests.rs
crates/laser-syntax/src/parser/review_tests.rs
crates/laser-syntax/src/parser/shapes.rs
crates/laser-syntax/src/parser/spec_tests.rs
crates/laser-syntax/src/parser/syntax_tests.rs
crates/laser-syntax/src/parser/types.rs
crates/laser-syntax/src/parser.rs
crates/laser-syntax/src/printer/comments.rs
crates/laser-syntax/src/printer/tests.rs
crates/laser-syntax/src/printer.rs
crates/laser-syntax/src/token.rs
crates/laser-sema/src/adapters.rs
crates/laser-sema/src/builtins.rs
crates/laser-sema/src/builtins_data.rs
crates/laser-sema/src/check/access.rs
crates/laser-sema/src/check/amendments.rs
crates/laser-sema/src/check/authority.rs
crates/laser-sema/src/check/blocks.rs
crates/laser-sema/src/check/callable.rs
crates/laser-sema/src/check/calls.rs
crates/laser-sema/src/check/contracts.rs
crates/laser-sema/src/check/expr.rs
crates/laser-sema/src/check/mod.rs
crates/laser-sema/src/check/numeric.rs
crates/laser-sema/src/check/read_inference.rs
crates/laser-sema/src/check/specification.rs
crates/laser-sema/src/check/specification_entry.rs
crates/laser-sema/src/constants.rs
crates/laser-sema/src/copyable.rs
crates/laser-sema/src/effects.rs
crates/laser-sema/src/exhaustive.rs
crates/laser-sema/src/infer.rs
crates/laser-sema/src/items.rs
crates/laser-sema/src/lib.rs
crates/laser-sema/src/ownership.rs
crates/laser-sema/src/patterns.rs
crates/laser-sema/src/resolve.rs
crates/laser-sema/src/schema.rs
crates/laser-sema/src/shapes.rs
crates/laser-sema/src/tables.rs
crates/laser-sema/src/tests.rs
crates/laser-sema/src/tests_amendment_review.rs
crates/laser-sema/src/tests_amendments.rs
crates/laser-sema/src/tests_composition.rs
crates/laser-sema/src/tests_composition_review.rs
crates/laser-sema/src/tests_core.rs
crates/laser-sema/src/tests_edges.rs
crates/laser-sema/src/tests_extended.rs
crates/laser-sema/src/tests_integration.rs
crates/laser-sema/src/tests_ownership.rs
crates/laser-sema/src/tests_prelude.rs
crates/laser-sema/src/tests_review.rs
crates/laser-sema/src/tests_review2.rs
crates/laser-sema/src/types.rs
crates/laser-native/src/fragment/check.rs
crates/laser-native/src/fragment/control.rs
crates/laser-native/src/fragment/expr.rs
crates/laser-native/src/fragment/numeric.rs
crates/laser-native/src/fragment/print.rs
crates/laser-native/src/fragment/tests.rs
crates/laser-native/src/fragment/walk.rs
crates/laser-cli/src/commands.rs
crates/laser-cli/src/input.rs
crates/laser-cli/src/fragment.rs
crates/laser-native/src/fragment.rs
```

[inferred] The exact source-meaning and statement definition files added to
that audit item are below. Printer/typing equalities and proof bodies in these
files are kernel-checked; trusting the definitions' correspondence with Laser
is distinct from trusting a proof implementation. Other pre-existing fragment,
ISA, memory/layout, entry/observation and loader trust items remain applicable.

```text
validator-s6/S6/SurfaceSyntax.lean
validator-s6/S6/SurfaceRuntime.lean
validator-s6/S6/SurfaceMachine.lean
validator-s6/S6/SurfaceExact.lean
validator-s6/S6/SurfacePaths.lean
validator-s6/S6/SurfaceObservation.lean
validator-s6/S6/SurfaceCallPaths.lean
validator-s6/S6/SurfaceIdent.lean
validator-s6/S6/SurfaceProgram.lean
validator-s6/S6/SurfaceTerms.lean
validator-s6/S6/SurfaceTermsScan.lean
validator-s6/S6/SurfaceTermsNumber.lean
validator-s6/S6/SurfaceTermsLexer.lean
validator-s6/S6/SurfaceTyping.lean
validator-s6/S6/Joint.lean
validator-s6/S6/LexSpans/Entry.lean
validator-s6/S6/Root/Entry.lean
validator-s6/S6/Root/Source.lean
validator-s6/S6/Root/IR.lean
validator-s6/S6/Root/Refinement.lean
```

[inferred] The exact binding/export/build-input files to name and hash are:

```text
validator-s6/check_source.py
validator-s6/SourceValues.lean
validator-s6/lean-toolchain
validator-s6/lakefile.toml
validator-s6/lake-manifest.json
```

[observed] The bound source files are exactly
`showcase/lexer/fragment/scan.lsr`, `showcase/lexer/fragment/lexer.lsr`, and
`showcase/lexer/fragment/number.lsr` (18 functions and five declarations).
`check_source.py` additionally scans every package `.lsr` recursively for
shadowing/imports and allows only its named auxiliary definitions outside this
bound closure. It rebuilds the source-term/typing imports serially and runs
`lake env lean --run SourceValues.lean`; it does not invoke the Rust front end.
The audit integrator must hash the complete `.lsr` package inventory as well
as these exact binding and meaning files, so additions cannot escape the check.
`S6/RootAxioms.lean`, the `S6/Root/ResultShape/*.lean` proofs, and the closed
helper/scan/lex_spans proof closure are proof evidence to kernel check, not
additional unverified semantic implementations. The frozen IR becomes the
proved intermediate program on this source-to-image route.

### M5: verification and handoff

[observed] Verification results for the final Lean sources:

| Command (inside validator-s6 unless stated) | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build` | Pass, 2,886 jobs, finished 2026-10-28T01:47:49Z. All 2,215 printed axiom reports use only permitted subsets. |
| `LEAN_NUM_THREADS=1 lake env lean S6/RootAxioms.lean` | Pass, 20/20 reports. `root_entry`, `source_to_ir`, `source_refines_at_of`, `source_traps_of`, and `source_refines_of` use exactly propext, Classical.choice, Quot.sound. Finished 2026-10-28T01:46:30Z. |
| `python3 check_source.py --self-test` | Pass, 23/23 source round trips and 104/104 normalization/mutation regressions; finished 2026-10-28T01:48:53Z. |
| `npm run check` (repository root) | Pass, 22/22 caps regressions, issues passed, 129 LLP docs / 5,575 refs / zero errors or unchecked refs; 5.90 seconds, finished 2026-10-28T01:48:26Z. |
| `git diff --check` (repository root) | Pass. Separate `git diff --no-index --check /dev/null <path>` checks emitted no whitespace diagnostics for all ten new Lean files. |
| Source file caps (all ten new Lean files) | Pass; maximum 165 lines, below 1,500. |
| Frozen-file diff (`Joint.lean`, `LexSpans/Entry.lean`, frozen IR, `AUDIT.md`) | Pass, unchanged. |

[observed] Development target builds were also run for `S6.Root.Entry`
(710 jobs), `S6.Root.ResultShape.Machine` (715), `S6.Root.Source` (716),
`S6.Root.IR` (717), `S6.Root.Refinement` (718), and `S6.RootAxioms` (719).
Each target passed after local elaboration corrections; the final full build
also rechecked the specialized result-shape adapter. One attempt to build
`S6.Root.ResultShape.Machine` from the repository root failed because that
directory has no Lake configuration; rerunning inside validator-s6 passed.
Two temporary verification snippets initially mishandled multiline axiom-list
whitespace and Git's no-index status 1 for different files; corrected snippets
verified 2,215/20 permitted reports and all ten new files' whitespace.

[observed] Process-discipline lapse: the direct axiom audit was started while
the full build session was still active, causing a brief overlap. It completed
in under a second; subsequent Lean/source-checker work waited for the build to
finish. No `lake clean`, cache deletion, process-name kill, Git index mutation,
commit, remote command, or held-out input access occurred. `ps` was denied by
the sandbox. The checked build used the existing warm caches and one Lean
thread per command.

[observed] `npm run check` includes tracked-file checks. The ten new Lean files
remain untracked because the lane forbids `git add`; their line caps and
whitespace were checked separately. The orchestrator must rerun the gate after
adding them. Existing `ref-check` walks the checkout and included their refs.

[observed] Files created: `S6/Root/{Entry,Source,IR,Refinement}.lean`,
`S6/Root/ResultShape/{Syntax,Operations,Control,Expression,Machine}.lean`, and
`S6/RootAxioms.lean`. Files changed: `S6.lean` (one import) and `PILOT.md`
(this root section). All M1–M5 lane deliverables are complete. The parallel
lex_spans joints, concrete V2 instantiation and audit activation remain the
explicit integration steps described above; no root proof problem remains.

[observed] Final gate recheck passed after the completed report (22/22 caps
regressions, 5,575 refs, zero errors). **M5 and lane end: 2026-10-28T01:51:25Z UTC**.
Start-to-end wall clock is approximately 16 minutes; the eight-hour box and
09:50 UTC deadline were not reached. Remaining root-lane proof work: none.

## audit integration

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — activate S6's audit exit only with concrete image instantiations and source-binding evidence. -->

[observed] Lane `sc-s6audit` started at **2026-10-28T05:11:15Z** (`date -u`).
The orchestrator preserved the in-progress work in checkpoint `f578fa62`.
This lane resumed at **2026-10-28T07:23:07Z** (`date -u`), after the service
capacity interruption reported in the resumption brief. The resumed lane
makes no commit or index mutation; the orchestrator owns integration.
The frozen IR, `Joint.lean`, `LexSpans/Entry.lean` and existing theorem
statements are unchanged.

[inferred] (orchestrator) One shared receipt at
`showcase/lexer/arm-d/image/s6/audit-receipt.json` binds the generic
`S6.source_refines` and all six concrete `S6Final.*_source_refines`
statements. The new path-dependent `validator-s6final` package instantiates
S3, homes, recipe, V2-lite, V2 and inline using each image's own unconditional
headline. The existing CLI retains its five image choices; the inline
instantiation is included in S6's audit without claiming an inline literal
or deployment audit.

[inferred] (orchestrator) The S6 admission audit follows the checked
environment through types, opaque bodies and inductive constructors. It
requires the exact empty admission set and exactly the standard three
axioms for every headline, rejects reachable project execution overrides,
checks all imported owned S6 declarations and uses the existing source/API
scanner. Exact syntactic statement pins reject changed images, added
premises and a missing generic image binder.

[inferred] (orchestrator) Default audit mode compares the shared receipt's
complete local Lean/build-configuration and `.lsr` inventories with current
bytes, including added/deleted files. Fresh modes rebuild `S6Final.Axioms`,
run it directly, capture all seven statements and axiom reports, and run
the independent source checker's full self-test. Only deterministic summary
lines enter the receipt; the full output, including the retained temporary
regression fixture path, stays in ignored `arm-d/raw/s5audit/`. This is
elaboration/admission evidence, not a claim of S6 full-closure kernel replay.
Existing image receipts retain their independent literal checks and bounded
kernel replays. Each image's `SourceAudit.trace` is removed before rebuilding
and running its receipt executable, so copied caches cannot retain another
worktree's repository path.

[observed] The trusted-definition inventory extends the root lane's draft
with Sol's two entry inputs: `Simple.tokenBuffer` in
`Validator/Showcase/LexerLeaf/Simple/TokenStores.lean`, and `savedBase` in
`Validator/Showcase/LexerCore/Contracts.lean`. Item 6 prints their names and
current file hashes. It also identifies the surface meaning, joint/root
boundary, source export, independent checker and complete source-package
inventory. The Rust front-end files remain listed under a not-trusted
heading. Python's runtime/standard library, filesystem I/O and Lean export
execution are explicitly outside the kernel theorem.

[observed] The resumed combined headline build passed **7,614 jobs** at
**2026-10-28T08:11:31Z** (`date -u`), with a guarded peak of
**24,599,953,408 bytes**. The package's default `lake build` passed
**7,619 jobs** at **2026-10-28T08:13:31Z**. `S6Final.Axioms` reports exactly
the standard three axioms for all seven headlines, **zero admissions**,
**57,440 reachable declarations**, **11,165 owned declarations** and
**4,895 scanned Lean sources**, with no project execution overrides. The
statement pin regressions reject added premises, a missing generic image
binder, a changed frozen program and image aliases. The audit build's guarded
peak was **4,675,715,072 bytes**. These are local check measurements, not
official benchmark timings.

[observed] The first S3 refresh passed its image audit and bounded replay,
the S6 Lean audit, and the independent source self-test, then failed the new
Rust receipt validator at **2026-10-28T08:19:04Z**: its expected generic
statement used source declaration parameters, while Lean's `#check` printed
the exact type in `forall`/arrow form. The correction changes only the expected
text to that actual output; exact comparison and the Lean expression pins
remain in force. Rust tamper coverage also exercises a changed program,
an added premise and a missing image binder. No theorem was changed and
no check was relaxed.

[observed] The retry completed at **2026-10-28T08:24:36Z** (`date -u`),
creating the shared S6 receipt and rendering item 6 for S3. It binds **seven
statements**, **4,924 exact file hashes**, **23/23 source round trips** and
**104/104 normalization/mutation regressions**, including the freshly rebuilt
Lean comment-decoy attack and rejected wrong-kind certificate. Full source
test output and retained fixture paths are in the ignored audit logs.

[observed] Grok's stale `LexerCore/Composition.lean` header is corrected:
the printed summary axioms contain only the standard three, with no remaining
split-lemma admission. The edit changes only its comment. All five affected
images were refreshed through `laser audit IMAGE --refresh --human`, then
checked through `--check --human`. Each fresh path removed the selected
package's `SourceAudit.trace` before rebuilding and running its receipt.
Comparison with `971912b8` at **2026-10-28T09:07:05Z** confirms that each
literal receipt changes only `Composition.lean`'s source hash; each image
audit receipt changes only `literalReceiptSha256` and `capturedUtc`. Source
inventories, image words, statements, axiom reports and declaration/admission
counts are unchanged. Refresh was mechanical; the comment correction stays.

[observed] Completion checkpoints from `date -u`, all on 2026-10-28:

| Image | `--refresh --human` passed (UTC) | `--check --human` passed (UTC) |
|---|---|---|
| S3 | 08:24:36 | 08:29:04 |
| homes | 08:35:03 | 08:39:04 |
| recipe | 08:43:34 | 08:48:02 |
| V2-lite | 08:54:04 | 08:58:02 |
| V2 | 09:02:04 | 09:06:24 |

[observed] All five default `laser audit IMAGE --human` commands passed.
`showcase/lexer/AUDIT.md` was regenerated from the exact V2 stdout at
**2026-10-28T09:07:07Z** (`date -u`), following its header command. Item 6
prints the generic theorem, selected instantiation, complete trusted meaning
and source-binding inventory, both review inputs, and a separate not-trusted
front-end heading. `RESULT.md` describes that source-to-image boundary and
the measured S6 audit counts. No official timing or held-out input was used
for tuning in this lane.

[observed] Final command results:

| Command | Result |
|---|---|
| `cargo build --workspace` | Pass; rebuilt after the exact statement-text correction. |
| `RUST_TEST_THREADS=1 LEAN_NUM_THREADS=1 cargo test -p laser-cli` | Pass, **249 passed / 0 failed / 2 existing ignored**. Includes item-6 rendering and S6 receipt tampering, including program/premise/binder mutations. |
| `laser audit IMAGE --human` for all five CLI images | **5/5 pass**, no Lean rerun in default mode. |
| `laser audit IMAGE --refresh --human`, then `--check --human`, for all five CLI images | **5/5 refreshes and 5/5 fresh checks pass**, including the required macOS S3/V2 checks; exact statements, standard axioms, zero admissions, bounded image replay and source self-test. |
| `LEAN_NUM_THREADS=1 lake --no-cache build` in `validator-s6final/` | Pass, **7,619 jobs**, including `S6Final.Axioms`; direct admission and statement captures also pass in every final fresh run. |
| `python3 validator-s6/check_source.py --self-test` | Standalone final run passes, **23/23** source round trips and **104/104** regressions; verified at **2026-10-28T09:11:23Z** (`date -u`). |
| Scope, source caps and legacy receipt comparison | Pass; no frozen IR, source `.lsr`, joint/entry interface or existing theorem statement changes; every new/audit source is below 1,500 lines; legacy receipt updates are mechanical. |

[observed] The two existing ignored CLI tests are the optional fragment
producer comparison requiring the built relation module and a manual warm
performance measurement. This lane changes neither ignore. Full-closure
S6 kernel replay and an inline deployment receipt are not claimed by this
integration; the six source instantiations and five existing CLI image audits
are complete. All Lean work was serial, under the lane's memory limit;
no memory stop, cache clean, subagent, remote command or Git index mutation
was used in the resumed work.

[observed] `npm run check` passed in **6.24 seconds**: all seven budget
categories, **22/22 caps regressions**, issue formatting and **130 LLP docs /
5,819 references / zero errors or unchecked references**. The gate reads
tracked files; the new shared S6 JSON receipt is intentionally untracked
because this lane must not stage files. The orchestrator must include it and
rerun the gate after staging. No required implementation or verification work
remains in this lane.

[observed] UTC milestone checkpoints from `date -u`, on 2026-10-28:

| Milestone | UTC |
|---|---|
| Original lane start | 05:11:15 |
| Resumed lane start | 07:23:07 |
| M1: default package build and complete axiom/admission audit | 08:13:31 |
| M2: shared receipt and item-6 rendering | 08:24:36 |
| M3: all image refreshes/checks and mechanical comparison | 09:07:05 |
| M4: generated V2 output | 09:07:07 |
| M5: repository gate checked, after CLI tests and source self-test | 09:12:31 |

[observed] Integration notes finalized at **2026-10-28T09:13:28Z** (`date -u`).
