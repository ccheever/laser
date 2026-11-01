# Slice M: checked artifact metadata

[observed] Work started at **2026-11-01 17:01:31 UTC** (`date -u`).
The assigned cutoff is **20:01 UTC**. Work is confined to new files in
`Layout/Dscan/SliceM/`; no existing source or frozen statement was edited.

[observed] The exported theorem is
`Layout.Dscan.SliceM.proof : Layout.Dscan.MetadataSlice`, exactly the frozen
statement in `Layout/Dscan/Slices.lean`, with no additional hypotheses.
`Layout.Dscan.SliceM.metadata` has the same type.

[observed] The proof's reported axioms are **`propext`, `Classical.choice`,
`Quot.sound`**. It uses no added axioms, admitted proofs, native decision
procedure, or bitvector decision tactic.

[observed] Governing context was read using `llp-orient`, along with `style`,
the full `SPLIT.md`, and the four frozen modules. Foundation is empty.
The applicable boundaries are LLP 0002.003 §3.1 and §3.3, with the implemented
old image recorded in LLP 0002.003.001 §7.14. No design change or LLP update
is needed; this implements the frozen M proposition.

[observed] Files and reusable results:

- `Facts.lean`: `facts` extracts the exact holes-aware check. `suffix_length`
  and `suffix_word` expose the unchanged suffix. `entry_bound` proves the new
  entry is strictly inside the new code prefix, using the checked partition
  and relocation. The kernel-checked first old word decodes as a store;
  therefore a deleted singleton cannot erase the entry. Opaque blocks must
  remain unchanged, so they cannot erase it either. No full pilot
  `Layout.check` premise is introduced.
- `Pools.lean`: `moved_byte` transports each byte from its exact suffix word
  and byte lane. `moved_pools` transports declaration names, lengths, data,
  and extents, taking alignment from the declaration-specific check.
  `pool_placement` transports pool bounds and pairwise disjointness using
  `SDscan.static 4`. Pool byte counts are preserved; padding is not added to
  a pool.
- `Proof.lean`: `bitmap` proves the constructed prefix bitmap law;
  `metadata` assembles all `Compatible` conjuncts and placement laws;
  `proof` exports the required type and prints its axioms. Coverage remains
  the assembly's existing application of `universal_coverage`.

[observed] Imports use the local checker and partition modules, the existing
`SDscan.Image` dependency, and the frozen `Slices` module needed to name the
target. No audit umbrella or sibling slice proof is imported.

[observed] Verification runs only inside `validator-layout/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, `lake --offline env lean -M 30000 -j 1`,
and the required `lean-guard.py` wrapper. Final verification removes only
the three slice-local `.olean` files, then rebuilds `Facts`, `Pools`, and
`Proof` serially. Logs are `raw/M-final-Facts.log`,
`raw/M-final-Pools.log`, and `raw/M-final-Proof.log`.

[observed] The final clean build passed **3/3 modules**, without errors or
warnings, by **17:08:20 UTC**: **6 minutes 49 seconds** after work began.
The guarded compiler runs took **7.9 seconds** total, with maximum reported
process RSS **2.99 GB**. The final `Proof` log reports exactly the three
standard axioms above. Total lane time, including handoff, is about
**7 minutes**.

[observed] No commit, agent, network access, remote command, clone, stash,
or repository-wide gate was used.
