# Slice G

[observed] Started 2026-11-01 17:01:45 UTC; hard stop 21:01 UTC.

[observed] Scope: the literal v2 `InstanceStatement words map`, followed by
`Slices → Refines lexerS3 candidate.image.toArtifact`. No sibling slice is
assumed proved and no existing source is edited.

[observed] Read SPLIT.md in full, the frozen Checker/Relation/Slices/Assembly,
SPIKE-PSTORE.md, repository rules/scope, and the llp-orient and style skills.
Foundation is empty. The governing constraints are LLP 0002.003 §3.1/§3.3
and LLP 0002.003.001 §7.14. No design change or LLP update is needed.

[inferred] Route: literal word chunks; getter equality to the actual arrays;
separate local block reductions, partition/permutation reductions, suffix
equality and declaration alignment; compose using the frozen checker.

[observed] Handoff payload SHA-256 (little-endian 32-bit words):
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`.
5,948 words, code prefix 4,266, 940 blocks.


[observed] The complete v2 literal appears in `Words.lean` as 93 chunks
(92 × 64 words, final 60). `Map.lean` quotes every normative block, order,
position and scalar field. `ByteBinding.py` independently checks both literals
against the handoff, recomputes its file hashes and its little-endian payload
hash, compares the old export's hash and the unchanged suffix, and audits
all exported artifact metadata. This is an offline byte-binding audit,
not a kernel SHA-256 implementation.

[observed] `Getters.old_read` and `Getters.new_read` (3.1 s, peak 3.20 GB)
connect chunk reads to the frozen `oldWords` and new literal `words` arrays.
The narrow existing `SDscan.Split.InlineIdent.Replay.WordLookup` module
supplies the old full-image getter and the generic flattening lemma.
`FastCheck` parameterizes the local checker by reads and lengths;
`block_array` and `opaque_array` are definitional equalities, and `views_eq`
proves the views equal. `accepted_eq` (5.7 s, 3.37 GB) therefore preserves
the actual checker predicate; no alternative acceptance rule is assumed.

[observed] Representative blocks 0, 43 (the 74-word maximum), 927, 932 and
939 all kernel-check (25.3 s combined, 11.92 GB peak). The two opaque blocks
927 and 932 are included. The first 32-block module passes (51.6 s,
17.79 GB peak). Each block gets its own `decide +kernel` theorem; the
`Ranges`/`Finite` lemmas combine proofs without evaluating the conjunction
again. There is no whole-image `decide` theorem in this lane.

[observed] Development corrections: a list-to-array getter coercion needed
explicit unfolding of `oldImage`/`dscanImage`; fixed before checking.
An initial simplifier-based local-checker equivalence was interrupted
before completion and replaced by the proved read/size view equality.
The first partition attempt reached an elaborator heartbeat timeout in its
concrete `change` for the permutation (177.1 s, peak 17.69 GB); it did not
prove the partition. Symbolic assembly lemmas replace that `change`.
Failed logs are retained under ignored `raw/G-*.log`; no failed declaration
is counted as proved.


[observed] The partition is closed: both old/new chains, positivity, both
inverse-permutation directions and nonemptiness. Successful guarded build:
102.2 s, peak 17.76 GB. `partitions_checked` uses only `propext`.
The complete suffix is also closed: 27 small chunk-getter reductions cover
all 1,682 suffix words; `suffix_eq` then proves equality of the actual
frozen list drops. Successful build: 26.3 s, peak 4.03 GB; axioms
`propext`, `Quot.sound`.

[observed] The first clean serial build started at 17:23:45 UTC. It removes
only the selected new module outputs in this lane's build directory.
`Build.py` records one guard PID/command/status/time at a time in
`raw/G-build.json`; all Lean commands have `LAKE_JOBS=1`,
`LEAN_NUM_THREADS=1`, `-M 30000`, `-j 1`, `lake --offline env lean`, and the
required `lean-guard.py` wrapper. It stops launching by 21:00 UTC and
terminates its recorded guard if that time is reached.

[observed] Delivery inventory (all under this directory):

- `Words.lean`, `Map.lean`: exact literal checker inputs.
- `Getters.lean`: equality between chunk getters and frozen array getters.
- `FastCheck.lean`: read/size parameterization, proved equal to local rules.
- `Finite.lean`, `Ranges.lean`: logical finite-certificate assembly.
- `Assemble.lean`: symbolic partition/structural/checker assembly lemmas.
- `PartitionChecks.lean`: complete checked partition and permutation.
- `Blocks00.lean` through `Blocks29.lean`: all 940 individual kernel checks.
- `Blocks.lean`: logical collection of the per-block theorems.
- `Suffix.lean`: complete suffix equality, including gaps and padding.
- `Proof.lean`: exact `InstanceStatement` and conditional canonical refinement.
- `ByteBinding.py`, `byte-binding.json`: reproducible offline binding audit.
- `Build.py`: serial guarded build driver with the lane stop time.
- `NOTES.md`: rationale, measurement and handoff (this file).

[observed] The temporary representative-probe source was removed after
its successful checks; its ignored raw log remains. No audit umbrella,
other lane's proof, or extra semantic premise is imported. No existing
source file has changed. No commit, agent, network, remote command, stash,
or `npm run check` is part of this lane.


[observed] Performance staging at 17:47–18:01 UTC: the first route closed
blocks 0–511, but kernel checking grew from about one second to about ten
seconds per block as repeated certificate searches became longer. Timing
on `Blocks13` attributed 233 of 234.6 seconds to kernel type checking;
explicit finite-composition indices did not remove that cost. Quoting and
kernel-pinning the old chunk table (`PinnedOld.lean`) and separating each
literal block record from its array lookup also left that search cost.
The successful old-table pin plus a late-block probe took 47.9 s and
17.13 GB peak; all used only standard axioms.

[inferred] The successful final stage caches certificate searches using a
balanced numeric hint (`Hint.lean`). `MapLookup.cachedLeader_eq` checks a
hinted block's actual membership and leader coordinate; `cachedRelocate_eq`
uses `chain_unique` and the checked old partition to prove the hinted
containing block is the original search result. Every missed/invalid hint
falls back to the original function, so neither completeness nor correctness
of the hint is an extra assumption. The lemmas quantify arbitrary hints.

[observed] `Searched.block_real` is a definitional equality with the existing
local checker. `quickMap_eq` and `searched_eq` prove the accelerated local
acceptance equal to the frozen checker. Their axioms are exactly `propext`,
`Quot.sound`. A fresh kernel proof at block 900, including these adapter
lemmas, passed in 2.6 s / 3.32 GB. The probe sources were then removed;
their successful raw logs remain. All 30 block modules now use this proved
equality, with the same exported `accepted blocks[index]! = true` types.

[observed] Final clean build of **45** modules started at **18:01:26 UTC**.
Additional delivery files are `PinnedOld.lean`, `MapLookup.lean`, `Hint.lean`,
and `Searched.lean`. The byte audit checks the pinned old literal too.
The final build supersedes the interrupted earlier partial build; no
interrupted module is counted as passed.


[observed] **Closed**, final handoff recorded at **2026-11-01 18:13:15 UTC**.
The clean build passed **45/45 modules** in **664.01 s**
(11.07 min), peak measured process RSS
**17.76 GB**. Final `Proof.lean` took 2.72 s, peak 3.25 GB.
All 940 local checks, the full old/new partition and permutation, all 1,682
suffix words, entry relocation and declaration alignment are kernel proved.
Every final build log has zero errors and zero `sorryAx` reports.

[observed] Exact exported statements, with no extra instance hypotheses:

```lean
Layout.Dscan.SliceG.proof :
  Layout.Dscan.InstanceStatement Layout.Dscan.SliceG.words Layout.Dscan.SliceG.map

Layout.Dscan.SliceG.candidate_checked :
  Layout.Dscan.check Layout.Dscan.SliceG.candidate = true

Layout.Dscan.SliceG.lexer_layout_refines :
  Layout.Dscan.Slices →
    Validator.Showcase.FragmentV1.Refines
      Validator.Showcase.FragmentV1.lexerS3
      (Layout.Dscan.Candidate.image
        ⟨Layout.Dscan.SliceG.words, Layout.Dscan.SliceG.map⟩).toArtifact
```

[observed] `Proof.lean` checks these types and prints the axiom inventories:

| Theorem | Axioms |
|---|---|
| `proof`, `candidate_checked` | `propext`, `Quot.sound` |
| `lexer_layout_refines` | `propext`, `Classical.choice`, `Quot.sound` |

[observed] Refinement is conditional on the **exact frozen `Slices`** bundle.
No sibling universal slice is proved or added as an instance-check premise.
The hint tables are implementation accelerators with proved fallback
correctness; they add no trusted data to the checker or headline.

[observed] Final literal binding: payload SHA-256
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`;
words-file SHA-256
`1f16f03bffc66c142300b1e9a8188cef184c94871cd3141fd47d2807b1e1ce9e`;
map-file SHA-256
`b82d61af4b250f7c79763c89cd19ec3c832b5d4c12c5bc270877486ed1ef5e26`.
`ByteBinding.py` reproduces the equality checks and the complete audit JSON,
including frozen statement hashes and pinned-old literal binding.

[observed] Inclusive lane time: **4291 seconds = 71.52 minutes =
1.1919 lane-hours**, from 17:01:45 UTC. The final source inventory is
45 Lean files, two Python helpers, one byte-binding JSON and this note
(**49 files**), all under `Layout/Dscan/SliceG/`; every file is ≤1,500 lines.
The largest source remains `Map.lean` (1,068 lines). There is no open goal
for this lane, and no Lean process remains running. No commit was made.
