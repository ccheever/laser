# LLP 0039 — What does a verified K function promise?

**Type:** Research
**Status:** Draft
**Systems:** Language, Verification, Compiler, Pilot, Sunfish, Interop, Exact3, Ibex3, Exposé
**Author:** Codex, at Charlie Cheever’s request
**Date:** 2026-12-13
**Related:** [K systems goals](0034-k-systems-architecture.research.md), [verification design](0011.000-laser-v2-core-spec.spec.md), [soundness](0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md), [specification strength](0006.009-spec-strength-and-unobserved-surface.rfc.md), [writing K](0037-writing-k.research.md)

## The problem we can reproduce

[observed] The [physics initializer](../examples/island_roots.lsrk) should start each body in its own contact island. Its contract currently promises a count.

```text
@export_abi
fn roots(edit dst: Slice[u64]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  ensures result==dst.len
  for j in 0..<dst.len:
    dst[j]=as_u64(j)
  return dst.len
```

[observed] I changed only the body, kept the module name and header fixed and used a separate empty object cache for each variant. Each spec lock was identical. On arm64 macOS with Apple Clang 21, the emitted C ran with two initialized cells between two guards. All four executions returned success and preserved both guards.

| Body change | Lean check sites approved / total | Count clause | Verify and audit exits | Returned count | Final cells |
| --- | ---: | --- | --- | ---: | --- |
| Original | 1/1 | Proved | 0, 0 | 2 | 0, 1 |
| Store `as_u64(0)` | 1/1 | Proved | 0, 0 | 2 | 0, 0 |
| Omit loop | 0/0 | Proved | 0, 0 | 2 | 99, 99 |
| Return zero | 1/1 | Unproved | 1, 1 | 0 | 0, 1 |

[observed] Reproduce with those edits to separate copies named `roots.lsrk`. Use `laser spec-lock`, `laser verify` and `laser audit` with the file and `--json`, then `laser build roots.lsrk --lean --release --emit-abi out --json`. Compile `out/roots.c` with `clang -std=c11 -O3 -fno-strict-aliasing` and a driver passing the middle two words of `u64[4] = [88,99,99,77]` plus a disjoint count. The standalone ABI emission path succeeded even for the unproved return. This experiment does not characterize all entry modes. The local packet `Laser-K-Verification.u2NM6v/evidence` holds the runner, outputs, hashes and driver. Compiler SHA-256 begins `e1648cbe4cf7`, checker `3ee4a3157ed4`. The local compiler changed during the study. A frozen copy of `f3218a9e178a` with the same checker reproduced all four results. Compare `runs.Y4tFka` and `runs.xdxv8e`.

[observed] Two further controls on the frozen copy address specification drift and non-return. Returning zero under `result<=dst.len` changed the spec lock, passed verification and returned count zero. Replacing the body with `return dst.len/(dst.len-dst.len)` kept the original lock, failed the postcondition verdict, retained a check and returned status 3 without changing the cells. This particular rejection does not make a normal-return theorem a proof of progress.

[observed] The [current serializer](../crates/laser-verify/src/witness_stmt.rs#L169) turns a slice store into a bounds check and evaluates the value where needed. [CheckIr](../lean/LaserCheck/LaserCheck/Syntax.lean#L118) has no corresponding memory update. The [existing range theorem](../lean/LaserCheck/LaserCheck/OutputPrefix.lean) proves a property of an abstract writer separately. Neither associates the final cells with this checked execution. An annotation and a new diagnostic alone cannot close that gap.

[inferred] A compiler can correctly discharge every stated obligation while the function fails its purpose. Zero opportunities to check a write provide no evidence that a write occurred. A locked weak contract is still weak. The immediate target is to see the limits of the evaluated claims and detect these mistakes with a direct test. A checked element guarantee has to earn its additional cost.

[observed] On the frozen compiler, `build DIR --k-modules --lean --release --emit-abi OUT` on the same one-file module rejected the wrong count three times, including after a good build in the same cache. The original succeeded both cold and warm. The [single-module caller](../crates/laser-cli/src/build_cmd.rs#L450) uses `build_module_object_lean_with_prefix`, which supplies `false` for K mode. [Sunfish](../crates/laser-sunfish/src/lib.rs#L541) conditions clause checking on that mode. [The graph](../crates/laser-sunfish/src/program.rs) propagates K mode. The [documented distinction](../README.md#L532) between standalone compilation and checking postconditions means changing that behavior is a compatibility decision. The evidence shows inconsistent guarantees across commands, not a Lean soundness defect.

## How far the evidence goes

[observed] The [Lean theorem](../lean/LaserCheck/LaserCheck/ModuleSoundness.lean#L285) is about an execution of the checker representation given the entry assumptions and valid cutpoints. A trap with a site identifier cannot occur at an approved site. On normal return the certified clauses hold. [Opaque values](../lean/LaserCheck/LaserCheck/Semantics.lean) can vary across executions. This does not establish termination, absence of every kind of trap, correspondence of the source with that representation, or correctness of the generated binary. [Effect checking](../crates/laser-verify/src/contracts.rs) separately follows possible allocation through calls. [The native boundary](0034.008-validated-optimizations.rfc.md) includes code outside that theorem.

[observed] Scanning `examples/**/*.lsrk` and `*.lsrk.in` in this snapshot, including top-level files, finds 40 files, 139 lines beginning with `certify` after whitespace and three with `ensures`. The latter constrain counts in roots, graphemes and line breaking. This is a source inventory, biased by the example mix. A file count cannot estimate a percentage of verified software.

[observed] In [Exact3 layout](0035-exact3-release-port.research.md), search for “fully ticketed successor”. The proposed owner raised the number of approved sites from 280/436 to 285/439 while relying on the host to prevent spending a different traversal’s ticket. The [line experiment](0038-exact3-line-breaking.research.md#fast-transitions) showed a complementary opportunity. Two extracted models agreed on the output and all five carried locals for all six 32-bit inputs to a single step. Three altered transitions had counterexamples. This still trusts the extractor and the native bit-vector proof path. It leaves the loop, Rust host and Unicode behavior open.

[observed] [K compilation measurements](0034.004-k-frontend-and-incrementality.rfc.md#development-build-measurements) give seven-run medians of 16 ms for line verification and 322 ms for LayoutGraph. One [attribution trial](0034.004-k-frontend-and-incrementality.rfc.md#parallel-source-processing) spent 556 ms in batched replay including preparation and validation on 1,024 repeated modules with 24 workers on an M5 Ultra. These are distinct experiments. A later [proved parser change](0034.004-k-frontend-and-incrementality.rfc.md#single-pass-witness-reading) reached median 878 and 892 ms to runnable in two 30-pair synthetic trials, with 41 of 60 edits under a second. The leaf interval still crossed a second. None measures a typical edit to an Exact3 application.

## What to borrow

[observed] The [existing array study](0013.002-octagons-flux-and-decidable-arrays.research.md), [translation study](0013.003-pcc-translation-validation-and-alive2.research.md) and [agent study](0013.007-agent-tooling-smt-stability-and-llm-verification.research.md) predate these K examples. The following ideas are candidates for experiments, with no dependency on another toolchain in ordinary K builds.

| Source | Observed approach | Proposed K test |
| --- | --- | --- |
| [Flux](https://flux-rs.github.io/flux/) and [Wuffs](https://github.com/google/wuffs/blob/main/README.md) | Refined types and deliberately restricted operations admit compile-time checks | Infer which live slice an index belongs to. Test invalidation after edits before adding type syntax. |
| [SPARK](https://docs.adacore.com/R/docs/gnat-25.1/spark2014/html/spark2014_ug/en/usage_scenarios.html) | Separate absence of runtime errors from selected integrity and functional requirements | Show exactly which obligations are proved, observed or assumed. |
| [Verus](https://verus-lang.github.io/paper-sosp24-artifact/assets/paper-20240921-162720-b7db935.pdf) | Linear ghost resources support systems reasoning. The page-table case reports 13.3 lines of proof per implementation line. | Give a queue an abstract sequence and unique rights to consume items. Count proof maintenance as well as runtime. |
| [Dafny](https://dafny.org/latest/VerificationOptimization/VerificationOptimization) | Isolate obligations and perturb the prover to expose fragile proofs | Repeat checks under irrelevant renamings and independent declaration reordering. |
| [Low*](https://fstarlang.github.io/lowstar/html/Introduction.html) and [Jasmin](https://jasmin-lang.readthedocs.io/en/v2026.09.0/about.html) | Erasure and carefully modeled low-level operations | Compare spec and optimized K, then track exactly which native steps preserve the result. |
| [CompCert](https://compcert.org/man/manual001.html) and [seL4](https://sel4.systems/Verification/assumptions.html) | Explicit endpoints for compiler proofs and explicit machine assumptions | For Exposé, identify the first unproved step between a buffer handoff and the instructions which implement it. |

## What might be possible

[observed] An algorithm deciding reachability for every unbounded program would decide [halting](https://www.cs.cornell.edu/courses/cs212/2000sp/notes/lectures/l28-computability.htm). A fixed finite model permits exhaustive analysis in principle but has a [state explosion problem](https://www.cs.cmu.edu/~aldrich/courses/654-sp05/handouts/model-checking-intro.pdf). A human can give a program an incomplete or mistaken requirement. No proof of that requirement settles the intended behavior.

[inferred] Account for a predeclared finite set of obligations. For example, count each exported operation on a particular queue and each specified transition including refusal. Show coverage per property and call boundary. Keep separate totals for emitted sites, independently replayed clauses, residual runtime checks, trusted effects, owner assumptions, unknowns and named gaps. No counter can enumerate all missing requirements. Keep an empty denominator empty. A cross-project percentage like “95% verified” would obscure these distinctions.

[inferred] Make common proofs cheap through a small repertoire of loops, views, state transitions and compositional contracts. Let expensive search propose a certificate once. Recheck it with an independent bounded checker. Some certificates will themselves be large. A fast path must never need to guess whether the old proof still applies. Use each workload’s unchanged baseline first. Track 50 ms as a local edit aspiration on small modules and the existing [subsecond application protocol](0034.009-execution-tiers.rfc.md#measurement-protocol) for edit-to-runnable. Track failures and first useful diagnostic alongside success, CPU, peak memory across processes, evidence bytes and changed dependencies. Treat the budgets as hypotheses.

[inferred] The decisive ergonomics test is whether a second programmer or agent can make an ordinary change without understanding the proof machinery. For any later proof ergonomics trial, compare against unchanged K plus a direct test, a simpler implementation and an explicit contract. Count new annotations, proof lines, attempts, elapsed time, changes to unrelated proofs, false alarms and surviving mistakes. Include the effort spent on failed attempts. Include edits that deliberately break the intended property.

## Experiments worth ordering

[inferred] Characterize the standalone and graph paths. Start with per-invocation claim labels and direct tests in parallel. Compare the current labeled behavior with a separate strict compiler variant only after those land. Use the result to decide whether to change the documented default. Keep the existing opt-out explicitly unverified. Defer element reasoning until the conditions below hold.

[inferred] Proceed to an array experiment only if the cheaper controls leave a specific caller obligation unresolved. First establish count and final values on normal return for the actual encoded operations, with unchanged initialized cells outside the destination range. Require a successful execution control and explicit non-vacuity checks. A separate completion argument would be needed for guaranteed progress. Drop trace coverage. Even perfect final values cannot license reading uninitialized storage. Report every trusted translation and check emitted C independently.

[observed] In Exact3 `e5faed75dac41819e83451a042d71dde3277caed`, `game/physics/2d/src/solver.rs` lines 327–329 and 530–540 use identity parents before the first union and follow parent indices. A zero fill merges unrelated components while satisfying a mere in-range requirement. This is a concrete need for identity. The current Rust caller does not consume a formal K guarantee.

[inferred] Specify the consumer and second producer before changing the checker. Freeze it and the tests before evaluating that producer. The original candidate was a group of grapheme offsets. The real adapter uses spare vector capacity, so the initialized-slice model excludes it. Withdraw that experiment. Require a real initialized consumer before considering a replacement.

## Cost and withdrawal

[inferred] For the current assignments, pin the unmodified compiler and each variant, checker, inputs, hardware, commands and cache conditions. Compare changed outcomes, executable bytes and raw cold and warm timings. The statistical screen, second-author exercise and Rust timings below do not apply to the reporting, behavioral tests or strict mechanism trial. No performance advantage is claimed for roots. If an optimization later proposes using a proved fact, seek a measured redundant check across a real call boundary. Identity after initialization does not imply in-range parents after arbitrary mutations.

[inferred] Only for a future writer proof study, include two independently attempted changes after freezing examples and rules, one by a second author who did not implement the checker. Ask for an output-preserving refactor, then a deliberate behavior change with a separately reviewed specification. Require no changes to unrelated proofs, at most one manual invariant per loop, zero manual lemmas per call site and no prover-specific edits by the second author. Record time and attempts including failed edits. If harmless renaming or reordering changes a verdict, revise before expansion. Limit the routine second-author feasibility check to 30 minutes per edit and use it only if the writer study proceeds.

[inferred] For feasibility, compare cold and warm runs of unchanged and modified tools. Count failed and successful attempts, annotations, surviving known mistakes and verification time. Price checker development, proof maintenance and specification review separately. The two-author exercise can show a failure, never a general productivity gain. Reserve the following stop rules for decisions about keeping a change on a real edit workload. Use [the paired protocol](0034.009-execution-tiers.rfc.md#measurement-protocol) with at least 30 independent changed inputs per decision class. Require a 95% upper bound on the median added verify time below the larger of 5 ms or 10% of that workload’s baseline for existing code. For newly specified small writers use a provisional 50 ms median warm verification ceiling including replay, with the upper bound under it. Check success and failure separately. Publish raw pairs, noise controls and memory including children. A small or noisy trial can reject a direction or remain inconclusive. Keep uncertain experiments off by default.

[inferred] A proof earns its cost through a reusable universal guarantee required by the caller or a demonstrated gain over direct tests. If the label and tests catch the same mistakes for less work and the caller has no such use, retain the cheaper solution. Require a strict refusal of a known false claim. Mark missing evidence unknown. An accepted false claim within its stated model ends the experiment until the cause is corrected and the entire set rerun.

[inferred] For an actual executable optimization or substitution, compare against safe optimized Rust using `iter_mut().enumerate()`, optimized matched arithmetic and shipping Rust where different. Preserve capacity, initialized storage, failure order, fuel obligations, entry validation, allocation and boundary costs. Inspect the optimized code. Roots may have no residual bounds cost in either implementation. Measure only real opportunities such as a repeated caller check justified by a proved fact. No alias hint, skipped initialization, changed trap order or removed host validation on this evidence. Report idiomatic and fuel-matched Rust separately. A tool-only change should leave executable work identical. Any change to that work needs paired section and integrated cost, ownership and correctness evidence before a substitution.

## Memory model and cost before extending K

[observed] The compiler currently forgets stored values in the checking representation. The existing standalone writer proof is 98 lines. The current syntax, semantics, checker, statement, big-step and module soundness files alone have 3,037 lines. Size is a comparison of surfaces, not an effort estimate.

[inferred] Consider a closed projection with exactly one initialized, exclusively borrowed slice, mathematical entry and exit arrays, an immutable length, a checked scalar loop and explicit stores. Keep count, store index and value, execution order and range in the projection. Require an independently specified expected function, plus equality to the entry array outside the designated range. Reject unmodeled statements, mutations, aliasing or calls. The proof must have a checked connection to the encoded writer. A detached theorem about an ideal loop cannot earn a K verdict. No new masks, unchecked host conversions or changes to runtime behavior.

[inferred] The experiment is currently blocked by the missing K consumers. If unlocked, price this as a throwaway feasibility study capped at eight engineer-hours to price or refute the feasibility of one small checker rule family with one induction principle and two producer fixtures. Stop after two hours unless the statement and extraction look viable. A proof implementation would need a separate budget. Record engineering time, declarations, proof lines, evidence size and changes to shared logic. Stop and revisit cost before editing the general theorem, adding a solver or extending the model to arbitrary heap mutation. Compare with a direct property test. Only an unsatisfied downstream obligation and an affordable semantic link can unlock that investment.

## Conditional questions

[inferred] Revisit indexed facts only after a residual check is observed across a real boundary. Measure proof preparation reuse separately from search if it remains material after current incremental work. Neither should delay the initial sequence. A complete line-loop relation requires a checked representation and two fixed reference implementations. Delay implementation until the writer transfer and author-cost tests succeed. Withdraw general ghost-state syntax, a new solver, automated proof agents, machine-code proof and concurrent device modeling from this program. Preserve the layout counterexample and the separate [Exposé research](0034.011-expose-kernel.research.md). Those remain motivations for future work with their own workloads. A page-table ratio alone cannot predict queue costs.

[confirmed] Charlie Cheever, 2026-12-13, asked for a fresh assessment after implementation of each change, with revision or withdrawal where warranted.

[inferred] Predeclare the smallest claim, control, failure examples and cost limit. After each implementation record the actual change, counterevidence, before/after data and scope of trust in its RFC. Keep it experimental while evidence is uncertain. Revise a specific failure and rerun on the held-out workload, or withdraw and remove the experiment if the simpler control delivers the same benefit. Preserve negative findings. Do not equate implementation with adoption. Keep the existing Rust replacement and post-port review rules. No new blocking gate, solver dependency, native backend, production migration or ratification follows from this study.

## Proposed sequence

[inferred] A negative result can end the chain. Each step needs a decision of its own.

| Stage | Decision | Timing |
| --- | --- | --- |
| [0039.001](0039.001-claim-evidence.rfc.md) | Show the consumer the actual verdict and scope | First, per invocation only |
| [0039.002](0039.002-missing-results.rfc.md) | Detect wrong output values and compare with audit | First, independent direct tests |
| [0039.000](0039.000-portable-claims.rfc.md) | Compare strict single-file enforcement against labeled behavior | After both, in an isolated trial |
| [0039.003](0039.003-writer-values.rfc.md) | Check a bounded loop region’s final cells | On hold until real K consumers and compatible memory premises exist |
| [0039.004](0039.004-writer-transfer.rfc.md) | Test the same reasoning in a second loop region | Withdraw the standalone trial. Preserve the failed premise as a negative example |

[inferred] For each change record the baseline, intended win, controls, negative examples, actual diff, commands, costs, trust changes, evidence against, decision and next action in the existing document. A rejected trial should leave its reproducible evidence and an explanation of what would change the decision. Any retained product behavior still needs ordinary implementation review.

## Results on 2026-12-13

[observed] The [labels](0039.001-claim-evidence.rfc.md#standalone-trial-and-decision) distinguish emission from a checked promise. [Direct tests](0039.002-missing-results.rfc.md#decision-after-replay) caught wrong final cells and two queue changes the older tests missed. In the [isolated compiler](0039.000-portable-claims.rfc.md#isolated-trial-on-2026-12-13), enforcing declared results preserved all 36 standalone example builds and rejected seven additional cases. Two tests explicitly depend on the old behavior. The entry audit still missed mutually exclusive remainder conditions.

[inferred] Keep the labels and direct regressions. Leave the production emission policy unchanged pending a compatibility decision. Keep 0039.003 on hold for an actual consumer and second initialized writer. The spare-capacity premise still rules out 0039.004 as a standalone experiment.

## Panel dispositions

[observed] The two research passes by [Astra](reviews/0039-research.astra.md), [Fable](reviews/0039-research.fable.md) and [Neon](reviews/0039-research.neon.md) converged on the difference between passing emission and proving claims. All called for stronger controls, a smaller first trial and a real consumer before expanding proof machinery. Rechecking the source showed where the store value disappears. Replaying the same file in the directory build exposed the distinct enforcement paths. The normal-return theorem stays separate from completion and actual writes.

[observed] The same three models reviewed all five RFCs together twice. See [Astra](reviews/0039-rfcs.astra.md), [Fable](reviews/0039-rfcs.fable.md) and [Neon](reviews/0039-rfcs.neon.md). The second pass left two genuine choices. Fable proposed evaluating standalone clauses for reporting. Astra and Neon accepted an explicit unevaluated outcome. Astra favored retaining the transfer idea on hold. Fable and Neon recommended withdrawing it as a standalone proposal.

[inferred] Use “not evaluated” when the invocation has no clause verdict. It preserves the original policy as an experimental control and avoids extra work. List the actual clauses with a static, qualified scope note. Withdraw durable artifact binding and the separate lint. Directly test outputs. Leave strict enforcement in a separate binary until compatibility is understood. The transfer example violates the memory premise, so withdraw it as an independent implementation. Keep its negative evidence and number. The normal-return proof itself stays deferred. The two review rounds per stage are complete. These are author recommendations, not ratification.

## Reproduction details

[observed] The repeat used compiler SHA-256 `f3218a9e178a2b43004475999a89f12e846fc8e416a8b519beb59726ede85b53` and checker `3ee4a3157ed4e4ef55e887bace416c1c9d95470709f442dc91e412eac80c5800`. Source SHA-256 `04b3717e5305612a8440ad136ee07dde4652c3b71f333744dc49ca44821c34cd` identifies the [original fixture](../examples/island_roots.lsrk). Keep all declaration lines identical. For constant fill replace only `as_u64(j)` with `as_u64(0)`. For no loop remove both loop lines. For wrong count replace only `return dst.len` with `return 0`. These four variants are independent. Use an empty `LASER_CACHE_DIR` per input. Log exit codes and continue from a failed audit to a fresh emission attempt, never to a prior output. Use the following driver with `-Iout` alongside the emitted C. Inspect the printed count and values independently. The driver’s exit code checks status and guards only.

```c
#include "roots.h"
#include <stdio.h>
#include <inttypes.h>
int main(void) {
    uint64_t a[4] = {88, 99, 99, 77};
    uint32_t n = 42;
    uint32_t rc = laser_roots((LaserMutSliceU64){a+1, 2}, &n);
    printf("status=%u count=%u values=[%" PRIu64 ",%" PRIu64 "] guards=[%" PRIu64 ",%" PRIu64 "]\n",rc,n,a[1],a[2],a[0],a[3]);
    return rc || a[0]!=88 || a[3]!=77;
}
```

[observed] Apple’s system archiver refused the compiler’s `rcsD` flag on a preliminary static-library attempt. These results use emitted C only. No archive success, Rust speedup, full proof or binary reproducibility claim follows.
