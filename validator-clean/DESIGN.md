# Forwarding and dead-code cleanup

**Status:** Draft design; implementation in progress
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
