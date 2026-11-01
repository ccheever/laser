# Slice R

- [observed] Start: 2026-11-01 17:01:39 UTC, checked with `date -u`.
  Deadline: 2026-11-01 20:01:00 UTC. Work is confined to new files here;
  no commits, agents, network, remote commands, or repository gate.
- [observed] Read SPLIT.md in full, then frozen Checker, Relation, Slices,
  and Assembly. Target: `StepSlice .address`.
- [observed] Read `llp-orient` and `style`, repository rules/scope fence,
  root LLP and foundation/current links. Foundation is empty. Governing
  boundary: LLP 0002.003 §3.1/§3.3 and LLP 0002.003.001 §7.14.
- [inferred] R needs no proof from another lane: the frozen proposition takes
  `AdapterSlice` and `AccessPolicy` as arguments. Block extraction must use
  B's supplied `BlockFacts`, without assuming the pilot's full checker.
- [observed] The existing P-store census reports zero literal loads; the
  T census reports one ADR, word 2337, `adr x1,+14760`. `Words.lean` is
  checking this exact address classification with kernel chunk reductions.
- [inferred] Once the census is proved, the literal and ADRP cases close by
  contradiction against the actual old words. Retained ADRs use the pilot's
  checked target rule, translated from the suffix origin to the named pool.
  An inserted terminator must emit `[ADR; B]` and certify both instructions.

## Closed result

- [observed] First accepted complete proof: 17:13:27 UTC, 11 minutes
  48 seconds after start. `Proof.lean` exports exactly:

  ```lean
  theorem Layout.Dscan.SliceR.proof : Layout.Dscan.StepSlice .address
  ```

- [observed] Its axiom inventory is exactly `propext`, `Classical.choice`,
  and `Quot.sound`. No extra hypotheses, admissions, custom axioms,
  `native_decide`, or `bv_decide` occur in the new Lean sources.
- [observed] `address_form` kernel-proves that any decoded address-class
  instruction in the 4,423-word old prefix is word 2337 and exactly
  `.adr false 1 14760`. Consequently old literal and ADRP cases are excluded
  by actual words. The frozen `AccessPolicy` premise remains unchanged;
  this proof needs no memory-access guard because ADR and B read no data.
- [observed] The target word is extracted with `instruction_adr` and fetched
  from `Related.newPlaced`. `dataTarget_guard` supplies suffix-relative
  coordinates. `shifted_pool` translates both origins by 6,416 bytes to
  `Pairing.oldPool` and `Pairing.newPool` at arbitrary image bases.
- [observed] `address_continuation` consumes `BlockFacts.bodyNext`,
  `unchanged`, and `inserted`; complemented/deleted address terminators
  contradict their checked old instruction. The inserted case returns
  `[ADR; B]`, with actual decode, no data accesses, code-PC validity and
  reserved-register preservation at both instructions.
- [observed] `adr_state` retains the exact dynamic `Typing.step` update,
  the live-link memory relation, SP, flags, and full vectors. `related_adr`
  retains fixed/pool ghosts, both entry snapshots and placements. The bounded
  next old coordinate is byte `4*2338`. `adr_before` excludes an address
  instruction completing the run: that successor lies inside the old image,
  while the fixed normal-return address lies outside it.

## Files and reusable lemmas

- [observed] `Words.lean`: 70 separate kernel chunk checks, joined as
  `address_chunks`; approximately 89 seconds and 3.73 GB in development.
- [observed] `Form.lean`: symbolic `decode_getter` and exact `address_form`.
  The symbolic-stage bridge plus local opacity of `SDscan.imageAt` prevents
  specialization from needlessly expanding the image's original compiler.
- [observed] `Control.lean`: `checked_sizes`, `address_instruction`,
  `address_continuation`, `address_bound`, `code_pc`, and `shifted_pool`.
- [observed] `StepFacts.lean`: ghost execution, reserved instructions,
  actual old successor, strict interiority, and complete relation transport.
- [observed] `Proof.lean`: the frozen universal slice and its axiom print.
- [observed] All Lean commands run inside `validator-layout/`, serially,
  with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`, offline Lake, the required
  `lean-guard.py`, `-M 30000 -j 1`, and explicit per-module output paths.
  Logs are `raw/R-*.log`. Failed development elaborations prove nothing;
  one diagnostic concrete-image expansion was interrupted and its temporary
  source removed. The successful final build is recorded separately below.

## Final verification and time

- [observed] Clean serial build passed all five modules after removing only
  SliceR's compiled outputs: Words **83.7 s / 3.73 GB**, Control
  **2.6 s / 3.01 GB**, Form **2.3 s / 3.11 GB**, StepFacts
  **2.2 s / 2.84 GB**, Proof **1.8 s / 3.09 GB**. Combined wrapper time:
  **92.6 seconds**. Logs: `raw/R-clean-words.log`,
  `raw/R-clean-control.log`, `raw/R-clean-form.log`,
  `raw/R-clean-stepfacts.log`, `raw/R-clean-proof.log`.
- [observed] The final proof axiom print is exactly
  `[propext, Classical.choice, Quot.sound]`; the clean logs have no errors
  or warnings. All five Lean sources are below 1,500 lines and contain no
  admissions or prohibited proof tactics. Whitespace checks pass.
- [observed] SHA-256s of frozen Checker, Relation, Slices and Assembly
  match SPLIT.md. Git reports only the six new SliceR files; no existing
  tracked source changed. No repository gate, staging or commit was run.
- [observed] Finished **2026-11-01 17:16:21 UTC**.
  Total elapsed **882 seconds = 14 minutes 42 seconds**.
  No open goal or remaining R blocker.
