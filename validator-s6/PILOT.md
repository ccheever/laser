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
checker passes 8/8 comparisons and 15/15 normalization/mutation regressions.

[observed] This does **not** remove the front end from the whole lexer's trusted
base. The other sixteen functions and the whole-program composition are absent;
no existing audit, specification, IR, package, or proof was edited. All files are
new under `validator-s6/`; nothing was staged or committed.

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

[inferred] **Annotation policy:** retain and print `invariant`/`decreases`, but
erase them from source runtime execution. They are proof annotations; their
successful IR checking is already included in the existing `Checked` segments.
This avoids turning a failed proof annotation into a source runtime trap and
permits completion to transfer from the more demanding IR. No correspondence is
claimed for IR `annotationFailure`. This is a pilot policy, not a ratified change
to general Pilot behavior.

[observed] Arithmetic checks precede representation truncation. `size` addition
uses `2^53-1`; u32 conversion uses `2^32-1`; u32 left shift checks count and the
mathematical shifted value. The positive i53 literal `8` is the only signed
operand used. Negative i53 arithmetic, complement/sign extension, arbitrary
signed shifts and other integer types are outside this semantics's supported
pilot terms. `at` checks its length condition before loading. Stores reserve and
check the target before evaluating a potentially trapping RHS.

[inferred] **Source correspondence policy:** the printer operates on the source
AST, never on the IR. The Python checker extracts the exact definitions from the
checked-in files by unique declaration IDs and balanced braces. It compares
lexical tokens while preserving newline boundaries, including those terminating
statements. It discards horizontal ASCII spacing, blank lines and `//` comments;
the enclosing `#[id]` line is excluded. It preserves parentheses, operators,
attribute tokens, names and numbers, and rejects unsupported lexical characters.
Ignoring indentation is safe for these explicitly braced definitions. Ignoring
all whitespace would be unsafe: Laser newlines terminate statements
(`crates/laser-syntax/src/parser.rs:20`, `parser/expr.rs:673`); the initial checker
was corrected during the audit. The checker never calls that parser, `laser fmt`,
sema, the producer or a decompiler.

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

[observed] The new package has 20 Lean files, 1,896 Lean lines, and a 184-line
Python checker, as counted at the audit checkpoint. Largest source file: 230
lines. Build configuration adds `lakefile.toml`, `lake-manifest.json`, the matching
`lean-toolchain`, and `.gitignore`. There are no external packages beyond the
path dependency on `../validator` and no Rust crate.

| File | Lines |
|---|---:|
| `S6/SurfaceSyntax.lean` | 143 |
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
| `S6/SurfaceTests.lean` | 96 |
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

[inferred] Budget **50–105 lane-hours total**, including this pilot, for all
eighteen frozen functions, the source-to-words theorem and the audit change.
This is a cost estimate, not a commitment or an implementer assignment. The
following additional-work ranges sum to 48–102 hours; the pilot and rounding give
the stated total.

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

[inferred] This looks **closer to Grok's 35–80 than Astra's 120–220**, while
justifying an upper bound above Grok's. The measured counterweight to the larger
estimate is that independent source meaning, byte correspondence, finite-loop
completion and a record-writing helper all closed in under one lane-hour before
audit hardening, using existing IR facts. There was no need to bring the
stage-0 loan/store semantics or a new front end into the trusted base.

[inferred] The low end assumes scoped source calls and effect histories factor
cleanly, arithmetic rules are extended once, and existing IR certificates remain
usable. The high end prices repeated concrete preparation work, richer histories
for rollback/early exits and inout roots, precise source schema/binding coverage,
and audit/replay repairs. The two root functions dominate; do **not** multiply
34m40s by nine to budget S6. If their joint effect histories have to be rebuilt
per branch instead of composed, 120+ hours becomes credible. This pilot has not
settled that risk. A universal producer theorem, lanes, ISA changes and other
showcases remain outside this estimate.

## Verification and handoff

[observed] Commands run during development included `lake build` and targeted
`lake build S6.<module>` calls for each module in the file table, plus
`lake env lean S6/SurfaceLemmas.lean` and `lake env lean S6/SurfaceTraps.lean`
for focused proof diagnostics. Intermediate elaboration/simplifier failures were
corrected; no failing or admitted theorem is retained. One mistaken `lake build S6.IdentRefinement` call
from the repository root failed because there is no root Lake configuration;
all successful Lean checks used `validator-s6/`. The first relative-path file
write also failed before creating its file and was rerun in the correct directory.

[observed] Final verification results and M4 timestamp are recorded below after
the final commands. `npm run check` sees tracked files only. The lane instruction
forbids staging, so its result cannot certify these new untracked files; the
orchestrator must rerun it after adding them. New source file sizes and the
kernel/source checks were checked directly. No benchmark corpus or held-out input
was inspected, and no global process, dependency, check or tracker was added.

| Command | Final result |
|---|---|
| `python3 validator-s6/check_source.py --self-test` | Exit 0; 8/8 source comparisons, 15/15 normalization/mutation regressions. |
| `lake build S6.SurfaceTests` (package cwd) | Exit 0; all 12 kernel regression examples checked, including three executions of the frozen emit IR. |
| Serial targeted rebuilds, then `lake build` | 7/7 final builds passed; default build exited 0 (619 build jobs, mostly cached dependencies). Earlier 10/10 serial module builds also passed. |
| `env LEAN_NUM_THREADS=1 lake env lean S6/Axioms.lean` | Exit 0; 15 axiom reports. Both headlines have exactly the three permitted axioms; all other reports use subsets. |
| `/usr/bin/time -l env LEAN_NUM_THREADS=1 lake env lean S6/Axioms.lean` | Lean printed the correct reports, but the wrapper exited 1 because sandboxed `sysctl kern.clockrate` was denied. The direct Lean command above was rerun successfully. No peak-memory number is claimed. |
| `npm run check` (repository cwd) | Exit 0 in 10.36s; budgets pass, 22/22 caps tests, issue format passes, 129 LLP docs / 4,663 refs / 7,367 files, zero reference/metadata errors. |
| `git diff --check` and `git status --short` | Whitespace check passes; only `?? validator-s6/` is reported. As with caps, tracked-only checking does not inspect the new files. |
| Direct Python size/admission sanity check | 20 Lean files, 1,896 lines, largest 230; 12 examples; no `sorry`, added `axiom` or `native_decide` constructs after excluding comments/strings. The kernel axiom reports, not this text scan, are the proof-dependency evidence. |

[observed] One schema-mutation self-test initially changed `LexOut.ntok` rather
than `State.ntok`; it correctly did not affect the eight selected definitions.
The test was corrected to target the State declaration explicitly. The final
15 regressions include rejection of both a State field-type change and a Token
field-name change. An initial admission sanity scan also matched the word
“axiom” in a comment; the corrected lexical scan passes. Neither diagnostic
required weakening a source correspondence assertion.

[observed] All proof changes and the final checker were built/run before M4.
M4 was reached 1h00m16s after start, well inside the nine-hour bound. Final report
edits only record these measurements. No whole-closure `leanchecker --fresh`
replay was requested or run; the imported validator objects remain the existing
checked dependency artifacts, as with an ordinary Lake build.
