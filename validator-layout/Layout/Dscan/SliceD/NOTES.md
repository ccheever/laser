# Slice D

[observed] The exported theorem is
`Layout.Dscan.SliceD.proof : Layout.Dscan.StepSlice .data` in `Proof.lean`.
It has exactly the frozen type, including the definition's `AdapterSlice`
and `AccessPolicy` premises. Its printed axioms are `propext`,
`Classical.choice`, and `Quot.sound`.

[observed] All deliverables are new files in `Layout/Dscan/SliceD/`.
No existing source, frozen statement, pilot module, or proved package was
edited. No commit, staging, agent, network access, remote command, stash,
or `npm run check` was used.

## Governing context

[observed] `llp-orient` and `style` were read. Foundation is empty; the root
and relevant current LLPs are Draft. The governing proof boundaries are
LLP 0002.003 §3.1 and §3.3. The existing dscan proof and its reuse pattern
are recorded in LLP 0002.003.001 §7.14. This slice implements the statement
already frozen in `Slices.lean`; it changes no design or statement.

## Reusable facts

- [observed] [Rules.lean](Rules.lean): `data_state` adapts `live_rule_sound` and the indexed
  data/pool laws to the exact `Word.exec` ghost update. Q loads/stores and
  full vector equality are retained.
- [observed] [Regions.lean](Regions.lean): `fixed_access` transfers fixed-region permission and
  initialization; [Regions.lean](Regions.lean): `pool_access` transfers bounded threshold-pool
  reads. All declarations share the namespace
  `Layout.Dscan.SliceD`.
- [observed] [Memory.lean](Memory.lean): `data_safe_stores` supplies target access safety and
  equal store footprints for every typed data instruction.
- [observed] [Frames.lean](Frames.lean): `placed_exec` preserves placed image bytes from local
  access safety. [Frames.lean](Frames.lean): `data_ghosts` preserves fixed ghosts and translated
  pool ghosts, including across saved-link stores.
- [observed] [Blocks.lean](Blocks.lean): `data_block` consumes B's frozen `BlockFacts`, obtains
  the identical decoded data word, rejects complement/deletion at a data
  terminator, and returns the ordinary successor or inserted-jump facts.
- [observed] [Next.lean](Next.lean): `data_next_bounds` uses the actual old completed run to
  prove that a data step has a bounded nonterminal successor.
- [observed] [Reserved.lean](Reserved.lean): `old_reserved` reuses the checked stage-3 demand and
  reserved censuses. A getter-based kernel check covers only the final
  Line edit's 17 changed words.
- [observed] [Proof.lean](Proof.lean): `proof` emits `[i]` or `[i, B]`. Each list carries its
  own decode, access safety, valid code PCs, reserved-register facts, and
  the complete restored `Related` invariant.

## Verification and time

[observed] Start: **2026-11-01 17:01:38 UTC**, checked with `date -u`.
The clean proof build completed before **17:24:11 UTC**: about **23 minutes**
through proof completion. Handoff checks finished at **17:25:00 UTC**;
total time through that check was **23 minutes 22 seconds**.

[observed] The final clean serial rebuild removed only this slice's eight
generated `.olean` files, then compiled `Rules`, `Regions`, `Memory`,
`Frames`, `Blocks`, `Next`, `Reserved`, and `Proof`, in that order. All eight
passed with zero errors and zero warnings. Logs are
`raw/D-clean-<Module>.log`; the final axiom inventory is in
`raw/D-clean-Proof.log`. The largest final process peak reported by the
guard was **3.37 GB**. One earlier development attempt was stopped by the
memory guard at **32.17 GB** (`raw/D-rules-3.log`); the final proof does not
use that attempt.

[observed] Every compilation ran inside `validator-layout/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, one Lean process at a time, and this
command form:

```sh
python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/D-clean-Proof.log \
  lake --offline env lean -M 30000 -j 1 \
  -o .lake/build/lib/lean/Layout/Dscan/SliceD/Proof.olean \
  Layout/Dscan/SliceD/Proof.lean
```

[observed] No slice obligation remains open. Assembly and the other slice
proofs remain the orchestrator's work; D imports only their frozen interfaces.
