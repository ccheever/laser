# Slice B: shared block adapter

[observed] Lane `sc-lay-B`, Studio B, 2026-11-01. Started with `date -u`
at **17:01:38 UTC**. Completed in approximately **24 minutes**, including
the clean rebuild and this handoff. No commit was made.

## Result

[observed] `Layout.Dscan.SliceB.proof : Layout.Dscan.AdapterSlice` proves
exactly the frozen statement, without additional hypotheses. Its printed
axioms are **`propext`, `Quot.sound`**. The statement bundle is unchanged.

[observed] `Proof.lean` imports the per-block and body-word exports. All
declarations below are in namespace `Layout.Dscan.SliceB`:

- [observed] `block_facts`: any decoded word at a bounded local offset in
  a member block gives `BlockFacts c b`, under `Dscan.check c = true`.
- [observed] `block_facts_of_terminator`: the requested per-block form,
  with premise
  `∃ i, oldWords[b.oldStart+b.words-1]?.bind decode = some i`.
- [observed] `body_word_facts`: at `k+1 < b.words`, returns a decoded old
  instruction, the corresponding local `instruction` check, and the fact
  that it is ordinary, non-page ADR, or a literal load.
- [observed] `body_instruction`: projects that body-word instruction check.
- [observed] `relocate_in_block`, `block_bounds`, `old_cover`,
  `nonopaque_of_decoded`, `local_checked`, and `decoded_of_placed` expose
  the structural and actual-fetch adapters separately.

[observed] The two per-block exports and `body_word_facts` also print
exactly `propext`, `Quot.sound`.

## Files and proof route

- [observed] `Structure.lean`: holes-aware checker extraction, shared
  partition bounds and coverage, relocation by chain uniqueness, and
  opaque-block exclusion by a decoded word. Imports only the dscan checker
  and the pilot partition library.
- [observed] `Blocks.lean`: local terminator/edit facts and construction of
  every `BlockFacts` field, followed by both per-block exports.
- [observed] `Bodies.lean`: optional body-word facts, importing only the
  frozen slice definitions.
- [observed] `Proof.lean`: extracts an aligned bounded old offset from
  `CodeRel`, selects its block, fixes the new coordinate using relocation,
  obtains the decoded array word from actual placement/fetch, and applies
  the per-block theorem. It exports and prints the axioms of `proof`.

[observed] No lemma requiring the pilot's full `Layout.check` is used.
The shared `partitions_facts`, `chain_covers`, `chain_bounds`,
`chain_unique`, and `physical_members` are reused directly. The local
relocation proof follows the pilot's `relocate_word` pattern with the actual
holes-aware checker premises. No execution policy or sibling proof is used.

[observed] The only lengthy development detour was the unchanged-return
matcher. Ordinary simplification of its literal-register branch repeatedly
hit recursion/heartbeat limits. The final small conversion explicitly
exposes the generated matcher and rewrites its negative equality branch,
leaving the `Decidable` instance argument open to match the compiler's stored
instance. It needs no finite census or increased heartbeat budget.

## Verification

[observed] Deleted this lane's four `.olean` outputs, then rebuilt
`Structure`, `Blocks`, `Bodies`, and `Proof` serially inside
`validator-layout/`. Each command had this form, after creating its output
directory:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
  raw/B-clean-Proof.log lake --offline env lean -M 30000 -j 1 \
  -o .lake/build/lib/lean/Layout/Dscan/SliceB/Proof.olean \
  Layout/Dscan/SliceB/Proof.lean
```

[observed] Clean logs are `raw/B-clean-Structure.log`,
`raw/B-clean-Blocks.log`, `raw/B-clean-Bodies.log`, and
`raw/B-clean-Proof.log`. All four pass without warnings or errors. Combined
wrapper-reported time is **7.3 seconds**; maximum reported peak is **2.88 GB**.
Every Lean/Lake invocation used the guard and single-thread environment;
development logs are under `raw/B-*.log`.

[observed] All four Lean files are below 1,500 lines. Source inspection
finds no proof placeholders, extra axioms, native decision procedures, or
trailing whitespace. Only new files under `Layout/Dscan/SliceB/` are
deliverables. No existing source, frozen statement, pilot, or dscan proof
file was edited. No agents, network, remote commands, clone, stash, commit,
or `npm run check` were used.

## Governing context

[observed] Read the rules, scope fence, `SPLIT.md` in full, then the four
frozen modules in their requested order. Applied `llp-orient` and `style`.
Foundation is empty; the root and current design documents remain Draft.
The governing proof boundary is LLP 0002.003 §3.1/§3.3, producer checking is
§3.4, and the old image's implemented evidence is LLP 0002.003.001 §7.14.
The work proves the frozen adapter and makes no design change. No LLP
handoff or corpus update is needed.
