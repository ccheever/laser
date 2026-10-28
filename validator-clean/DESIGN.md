# Forwarding and dead-code cleanup

**Status:** Draft design; time box ended with proof incomplete
**Author:** Codex, lane sc-promote2b
**Date:** 2026-10-28 UTC

[inferred] This implements the orchestrator's funded route (b), stage 2b.
Its attributed human direction is supplied in the lane brief; architectural
choices here are this lane's inferences. Layout is deferred. Neither the
producer nor the proof invokes the block-layout pass.

## Context and constraints

[observed] Foundation is empty; LLP 0000 is Draft. The governing implemented
boundary is [LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary):
actual encoded execution, universal entries, initialized accesses, complete
placement, observations and ABI. [§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers)
allows untrusted producers with checked outputs; [§3.6](../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline)
separates development inputs from held-out measurements. The proof scope and
method also follow [LLP 0002.003.001 §7.7](../llp/0002.003.001-s4-search-record.research.md#77-route-b-layer-1-proved).
No new LLP or process gate is needed. Hand-off: none.

[observed] The base is the unconditional promotion-only theorem in
`validator-promote/SPromote/Headline.lean:23`; the full promotion architecture
and checks are recorded in its DESIGN.md and PROMOTE.md. The cleanup producer
in `validator-promote/screen.py:38` runs the unchanged forwarding and dead
passes until convergence, capped at twelve iterations. Its clean branch
never invokes layout. The requested complete image has 6,105 words / 6,027
code words, SHA-256
`99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c`.

## Architecture

[inferred] Validate **promoted image to cleaned image as a separate step**,
then compose with `SPromote.lexer_promoted_refines`. Extending inline-to-target
validation would entangle allocator placement with a second register-value
relation and duplicate already closed scope adapters. Separate validation
also makes certificate failure and reuse for later recipes explicit.

[inferred] The untrusted Python proposal supplies the original-position map,
blocks, proposed symbolic register facts and liveness demands. Lean re-derives
instruction decoding, exact map widths and branch displacements from literal
words; no Python Boolean or per-site equality is a theorem hypothesis.
A generic forward simulation permits zero target steps for a dead source
instruction and relates live values rather than every physical register.
Forwarding is justified by checked symbolic values, and deleted writes by
checked successor liveness. Public memory, initialized bytes, reserved state
and the final observed registers are retained. Calls and saved link words
carry origins through the position map, rather than bitwise address equality.
Pending private writes may be removed only with a checked overwrite before
an aliasing access; discarded loads still rely on the source safety proof.

[inferred] Start with the **entire prescribed cleanup**, with no narrowed
image. Generic semantic rules and bounded literal checker blocks are preferred
to separate instruction proofs for every site. Exact byte identity is an IO
provenance check alongside the kernel's image/decoder/placement proofs, not
an axiom supplied by that IO check.

[inferred] One adapter requires particular care: the cleaned image is 11,832
bytes shorter. The promotion proof overlays its smaller source inside its
larger target, keeping pool addresses equal. That argument cannot be reused
in reverse for arbitrary target callers. The cleanup composition must justify
source entry placement or use a code-independent execution adapter with
explicit pool/frame address origins. A conditional trace theorem alone does
not discharge this obligation and will not be reported as the headline.

## Reuse map

[observed] File/line locations refer to the unchanged base at lane start:

| Interface | Use |
|---|---|
| `validator-promote/SPromote/Headline.lean:23` | Closed `lexer_promoted_refines`; frozen source composition. |
| `validator-promote/SPromote/Boundary.lean:21` | Model for live values, public bytes, initialized bytes and link origins. |
| `validator-promote/SPromote/PureSound.lean:14` | Sound scalar read dependencies and register/flag congruence. |
| `validator-promote/SPromote/SummarySound.lean:76` | Actual instruction write frames, excluding writeback. |
| `validator-promote/SPromote/PublicSegments.lean:18` | Scope-carrying paths, append and erasure. |
| `validator-promote/SPromote/LinearUpgrade.lean:37` | Recover linear recipe safety while retaining scope. |
| `validator-promote/SPromote/ScopedStatementRows.lean:25` | Closed shared source scope adapters. |
| `validator-promote/SPromote/Trace.lean:21` | Pattern for finite source-path simulation with zero/multiple target steps. |
| `validator-promote/SPromote/PathCompletion.lean:26` | Pattern for safe located path to actual encoded completion. |
| `validator-promote/SPromote/Observation.lean:17` | Checked observation congruence on output bytes and initialized ghosts. |
| `validator-promote/SPromote/CompletionUnique.lean` | Determinism of completed runs; ABI for all completed target runs. |
| `validator-promote/SPromote/ImageCheck.lean:16` | Complete byte comparison and SHA pin. |
| `validator-promote/SPromote/Audit.lean:58` | Exact owned admission/axiom/override/source audit. |
| `validator/Validator/Showcase/FragmentV1Machine.lean:671` | Frozen `Refines` statement, including all safety/coverage obligations. |

[inferred] No existing package helper is currently needed. All new Lean,
certificate tooling, reports and configuration stay in `validator-clean/`.
The frozen IR and every existing proved module remain unchanged.

## Exact target and checks

```lean
SClean.lexer_clean_refines :
  Validator.Showcase.FragmentV1.Refines
    Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact
```

[inferred] This must have no hypotheses. `StatementPins.lean` will elaborate
that fully qualified type, not merely check the declaration name. The exact
owned-declaration audit must report zero admissions, reject added axioms and
project execution overrides, and admit only `propext`, `Classical.choice`,
`Quot.sound` in theorem dependencies. `ImageCheck` compares every code, pool
and padding byte with the pinned timed image. A missing headline must be
reported explicitly, even if every supporting theorem passes.

## Milestones and time allocation

[observed] Start `date -u`: **2026-10-28T11:36:51Z**. Ten wall-clock hours end
at **21:36:51Z**, before the absolute **22:00:00Z** deadline.

[inferred] These allocations are estimates, not completion claims:

| Milestone | Hours | Deliverable |
|---|---:|---|
| M0 | 0.5–1.0 | This design, base inspection, literal target and certificate plan. |
| M1 | 2.0 | Generic symbolic/liveness checker and local semantic soundness. |
| M2 | 3.0 | Complete concrete cleanup certificate, actual machine/control/safety simulation. |
| M3 | 2.5 | Entry/pool relocation, exact-image placement and unconditional source composition. |
| M4 | 0.5–1.0 | Full build, axiom/type/admission/image checks, dev/golden equality, hash bundle, report. |

[inferred] A failed formulation triggers another formulation within the box.
Only the closed headline followed by M4, or a kernel refutation of a genuinely
needed interface, permits an early stop. At the deadline report the exact
remaining obligation and one estimate; supporting lemmas are not the result.

## M0 bounded-subset measurement

[observed] At **12:23:48 UTC**, one existing `optimize.forward` pass followed
by retaining only its non-erasing ALU rewrites produced an additive diagnostic
image, `raw/clean/forward-alu.bin`. It has 860 changed ALU sites, 9,063 total /
8,985 code words, SHA-256
`1cbb48926222186a2424773021c7aab884e96e2a1a6fc7aeeb90e9327627029e`.
The original instruction positions, branches, memory operations and canonical
pool offsets are retained. No new allocator, search or block layout was used.
Source: `raw/clean/measure-subset.py`, `forward-alu-proposal.json`,
`forward-alu-image.json`, `subset-measurement.log`.

[observed] Five ordinary/counter variants passed 343 span comparisons each
(310 dev files, concatenation, 32 goldens) and 32 expected goldens each. The
single rotating nine-round unofficial session measured promotion-only at
6.981958 ms, ALU forwarding at 6.726583 ms, and full cleanup at 5.746750 ms.
The bounded subset saves 3.6576% against promotion-only but costs 17.0503%
against the requested cleanup. These are shared Studio B measurements, not
Studio A results. Source: `raw/clean/timing-1.jsonl`.

[inferred] Retain the full 6,105-word target. The diagnostic prices a fallback;
it does not rename the headline's image or claim that dead-code cleanup has
been proved. The full-image map, decoder and placement checks already pass.

## Implemented architecture checkpoint

[observed] The fresh reference entry, complete frozen-IR pool relocation and
safe replay, actual source path, clean placement and conditional exact
`Refines` composition are now checked. All 901 value/flow blocks and the
two-sided source/target demands have total kernel-derived interfaces.
Sources: `SClean/IRComplete.lean`, `ReferencePath.lean`, `CertificateSound.lean`,
`TableFold.lean`, `TableStability.lean`, `raw/clean/verification-commands.tsv`.

[inferred] The final `Refines` statement of promotion alone hides useful
footprint evidence. Additive modules `PromotionScopeMain`, `PromotionScopeChunk`,
`PromotionTrace`, `PromotionCompletion`, and `PromotionWitness` strengthen the
existing proof inside this new package, retaining its actual classified
promoted path. `ReferenceScopedPath.paired` combines that path with the fresh
reference and matching clean-input IR completion. This preserves the chosen
separate-step architecture and reuses the original closed scope adapters and
LinearUpgrade without editing any base package.

[observed] The exact remaining composition interface is now also exposed as
`SClean.ScopedCleanupPathLift`; `lexer_clean_refines_of_scoped_path_lift`
closes the original `Refines` statement from it. This interface itself is open.
Classified access scope protects saved-link words through indirect stores,
but does not identify every ordinary read's named region or prove the pool
offset bound. `ThresholdGuard` pins and interprets the actual `x9 < 309` guard;
the complete simulation still must carry that bound into the pool-load block.
Sources: `SClean/ScopedPathLift.lean`, `ClassifiedOrigins.lean`,
`ThresholdGuard.lean`, `PoolLoadSafety.lean` and the successful command ledger.

[inferred] A shared fresh load name cannot justify its own read equality.
The additional `BorrowedReadCheck` checks address-taken private word names at
actual finite-table prefixes. Its generic consumer and bounded kernel
certificate supplement the earlier joint output checks; neither check alone
is a machine simulation. The final report records their actual build status.

## Continuation after the time box

[inferred] The shortest next assembly follows the existing interfaces:

1. At each block entry, build the joint valuation using
   `ValueInterpretation.initial`, finite snapshot interpretation and the live
   equality in `Boundary.Related`. Keep the source and target demand domains
   separate; do not reinstate equality of all private words.
2. Instantiate `TableFold` with a relation carrying the actual row states,
   table interpretation, `TableStability`, concrete memory/initialization,
   pool meanings and link origins. Ordinary, control, ADR, calls and unknown
   memory already have local ISA rules. `BorrowedReadTrace.checked_prefix`
   supplies real private-read equality facts on that exact table run.
3. Strengthen the read provenance/range argument. Classified promoted scope
   protects saved links and excludes code accesses; it is not named-region
   evidence for every read. `ThresholdContinuation.bound` closes the local
   guarded index segment, but the block invariant must carry it globally.
   `PoolRead` and `PoolLoadSafety` consume the resulting bound.
4. At block exits, use the checked graph, successor demands and origin edges
   to restart the next block valuation. `MappedControl` and `ReturnSelection`
   handle actual control PCs. At the root return, combine demanded x0–x2 and
   x19–x28, `ReservedPath`, `EndpointABI`, and `EndpointObservation`.
5. Close `ScopedCleanupPathLift`, then introduce the exact unconditional
   `lexer_clean_refines` through its existing conditional theorem. Re-run the
   strict type pin, headline axioms, owned audit and exact-byte ImageCheck.

[inferred] A finite source-path induction can either retain a block-local
offset/table/valuation in its index, or consume a nonempty block segment at a
time. The former fits the existing single-step `Simulation.path`; the latter
needs a source-path decomposition lemma and a decreasing remaining length.
Neither formulation is currently proved for the concrete cleanup graph.
No needed interface has been kernel-refuted. Remaining cleanup estimate:
20 hours; subsequent recipes 40 hours and integration 12 hours, after cleanup.
