# Slice N: initial relation

[observed] The exported theorem is
`Layout.Dscan.SliceN.proof : Layout.Dscan.InitialSlice`, exactly the frozen
statement in `Layout/Dscan/Slices.lean`, with no additional hypotheses:

```lean
∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run),
    Related run typing 0 p.initial e.initial
```

[observed] `Proof.lean` imports only `Layout.Dscan.Slices` and
`Layout.SourceGuards`. It does not import an audit umbrella, a concrete
trace witness, or another slice's proof. The construction takes A's frozen
`Pairing` fields as arguments.

## Proof and reusable lemmas

[observed] All declarations below are in `Layout.Dscan.SliceN`:

- `link_bounds`: every actual saved-link offset plus eight fits in the S3
  private frame. This finite fact is checked by `decide +kernel` and has no
  axioms.
- `slots_uninitialized`: the pairing's exact slot list, old canonical
  initialization, frame no-wrap and `private_entry_uninitialized` make the
  first byte of each saved slot uninitialized.
- `positive_fuel`: an admitted old entry cannot already be a normal return,
  because its PC is inside the image and its external return is outside.
  Thus a completed old execution has positive fuel.
- `entry_pc`: acceptance supplies the bounded old code extent, old entry
  zero, and checked entry relocation; the two artifact entries supply their
  actual PCs at their respective bases.
- `proof`: `MemoryPolicy.live_initial` discharges saved-slot liveness using
  uninitialized ghosts. Pairing supplies kept bytes, translated pool bytes,
  all GP/SP/flag/vector equalities, ghost equalities and placements. The
  initial x30 pair satisfies the external-return alternative of `Resume`.
  Positive fuel discharges the terminal implication at cut zero.

## Governing context

[observed] Scope: only new files in `Layout/Dscan/SliceN/`. The root LLP was
read; `llp/foundation/` is empty and `llp/current/` contains Draft work.
The relevant context is LLP 0002.003#31-the-theorem-and-its-trusted-base,
LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary, and the implemented
old-image evidence in
LLP 0002.003.001#714-the-direct-scan-image-proved. `SPLIT.md` was read in full,
followed by the four frozen modules in the requested order.

[inferred] The entry proof must preserve the exact canonical entry, byte
initialization, full vector state, actual placements and bounded PC relation.
The frozen `Pairing` already exposes the required entry transport, so this
slice needs no change to those contracts or governing documents. No open
goal or design disagreement remains for N. Orientation hand-off: none.

## Verification and time

[observed] Start clock: **2026-11-01 17:01:36 UTC**. Proof and clean
verification completed by **17:03:40 UTC**; notes and handoff completed at
approximately **17:04 UTC**. Total lane time: approximately **3 minutes**.

[observed] Both guarded single-module compilations passed. The first took
11.7 seconds, peak RSS 2.87 GB. After removing only this new module's output,
the clean compilation took 1.8 seconds, peak RSS 2.84 GB:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
  raw/N-proof-clean.log lake --offline env lean -M 30000 -j 1 \
  -o .lake/build/lib/lean/Layout/Dscan/SliceN/Proof.olean \
  Layout/Dscan/SliceN/Proof.lean
```

[observed] `#print axioms proof` reports exactly `[propext, Quot.sound]`.
The other helper theorems use the same two axioms, except `link_bounds`,
which uses none. Logs: `raw/N-proof-01.log`, `raw/N-proof-clean.log`.

[observed] The four frozen module SHA-256 values match `SPLIT.md`.
No existing source file was edited. No commit, staging, agent, network,
remote command, stash, or repository-wide check was used.
