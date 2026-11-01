# Slice S: source transport

[observed] `Layout.Dscan.SliceS.proof : Layout.Dscan.SourceSlice` proves
exactly the frozen proposition consumed by `Slices.source`, with no extra
hypotheses. Its axiom inventory is `propext`, `Classical.choice`, `Quot.sound`.

[observed] Files: `Entry.lean`, `Replay.lean`, `Proof.lean`, and this note.
No existing source file was changed. The four frozen statement/assembly
SHA-256 values still match `SPLIT.md`.

[observed] Reusable local lemmas:

- `ordinary_equal` extracts all ordinary entry fields from fixed-region
  equality, including the natural-number length and token capacity.
- `paired_pools` derives both exact threshold-region lists from the artifact
  entry metadata and the checked old code extent.
- `source_bytes`, `entry_buffers`, and `entry_config` connect the paired
  machine-entry facts to the actual source memories and root configurations.
- `entry_heap`, `entry_related`, and `entry_facts` instantiate
  `SClean.RelocatedHeap.Related`, `SClean.IRRelation.Related`, and
  `SClean.IREnvironment.Facts` at those source entries.
- `observe_checked_equal` identifies observations for equal ordinary inputs.
- `replay` invokes `SClean.IRReplay.returned` and
  `SClean.ObserveRegions.checked` to retain the same observation. The replay
  establishes target `AccessSafe` and `ImmutablePreserved` directly.

[observed] The clean build removed only this lane's three compiled outputs,
then compiled Entry, Replay, and Proof serially inside `validator-layout/`.
Every invocation used `LAKE_JOBS=1 LEAN_NUM_THREADS=1`, the required guard,
`lake --offline env lean -M 30000 -j 1`, and an explicit output path.
Logs: `raw/S-entry-clean.log`, `raw/S-replay-clean.log`, and
`raw/S-proof-clean.log`. All three passed without diagnostics other than the
requested axiom reports. The guard reported 6.2 seconds total and a maximum
process RSS of 2.96 GB. `git diff --check` passed. No repository-wide check
was run, as requested.

[observed] Orientation used `llp-orient`; foundation is empty and the root
remains Draft. Governing references are LLP 0002.003 §3.1 and §3.3 and the
implemented dscan evidence in LLP 0002.003.001 §7.14. Scope is only the frozen
source slice. No design change, document reconciliation, or hand-off is needed.

[observed] Clock checked before work: 2026-11-01 17:01:32 UTC. Proof clean
build and frozen-file verification were complete at 17:05:49 UTC; final file
checks completed at 17:06:13 UTC. Total lane time: approximately five minutes.
No commit, agent, network access, remote command, clone, or stash was used.
