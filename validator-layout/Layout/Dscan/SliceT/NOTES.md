# Slice T: universal exact history typing

[observed] Lane `sc-lay-T`, Studio B, 2026-11-01. Start clock:
**17:01:33 UTC** (`date -u`). Handoff notes recorded at
**17:12:08 UTC**; elapsed **635 seconds = 10.58 minutes**.
The supplied stop time is 21:01 UTC.

[observed] Complete exported theorem, with exactly the frozen type:

```lean
theorem Layout.Dscan.SliceT.proof : Layout.Dscan.TypingSlice
```

[observed] `#print axioms proof` reports exactly `propext`,
`Classical.choice`, and `Quot.sound`. No extra hypotheses, custom axioms,
admissions, or non-kernel decision procedures occur in the new sources.
To assemble the frozen bundle, supply `typing := Layout.Dscan.SliceT.proof`.

## Files and reusable lemmas

[observed] All deliverables are new files in this directory:

- `Static.lean`: 70 chunk certificates cover all 4,423 prefix words through
  `SDscan.WordTransport.wordAt 4`. `checked` bundles the four frozen checks
  and an additional exact transfer check. `base_checked` proves acceptance
  under `entryEnv` and the literal resulting environment. Four kernel pins
  identify words 2337–2340.
- `Checks.lean`: `pair_word` binds chunk getters to actual members of
  `TypingChecks.decodedWords`. `original_local_forms`, `original_only_adr`,
  `original_critical_predecessors`, and `original_link_writers` prove the
  four original Boolean expressions equal `true`. Each uses only
  `propext` and `Quot.sound`.
- `History.lean`: `history` computes the environment by actual prefix decode
  and `siteAfter`. `history_after` exposes its exact update. `decode_at`
  and `current_word` connect reached states to chunk-checked instructions.
  `advance_history` proves acceptance and the next history invariant.
- `Proof.lean`: `history_at_prefix` proves the invariant for every supplied
  old-run prefix; `terminal_entry` proves the completed history is exactly
  `entryEnv`; `proof` packages the frozen `Typing` structure and prints its
  axioms. It imports the four-check module as part of the final build.
- `NOTES.md`: this handoff.

## Proof route

[observed] The exact history is either `entryEnv`, or `poolEnv` (only x1 is
changed to `.pool`) while the PC is word 2338, 2339, or 2340. The base
transfer certificate checks every decoded prefix word: ordinary execution
preserves `entryEnv`, while ADR at 2337 produces `poolEnv`. Actual execution
from that ADR reaches 2338; its indexed load preserves the pool tag;
2339 branches to 2340; the move there restores `entryEnv`.

[observed] At the join, an arriving history can retain either data or pool
in x1. Both exact histories pass the classifier, and both are reset by the
move. The proof never assigns `.dead` to the actual history and never
coerces an environment to satisfy `Typing.step`. Its equality is literally
`history (k+1) = siteAfter (history k) i`.

[observed] This one-way invariant needs no RET-origin induction: entering a
critical word with a data-tagged x1 also passes the exact classifier.
The original predecessor checks, including BL continuations, are nevertheless
all kernel-proved in `Checks.lean`. The main invariant tracks where a pool
history can go, rather than requiring pool at every visit to a critical PC.

[observed] Existing `OldExecution.code_offset` supplies bounded prefix
coordinates. `SafetyFrames.placed_prefix_of_entry` derives evolving image
placement from the supplied old safety and entry. The narrow getter module
`SDscan.Split.Line.WordGet` binds those reads to the finite checks. No
closed audit umbrella, other open slice, or new global execution premise
is used.

[observed] At completion, the three possible pool PCs are inside the old
image, while normal return equals the original external LR, which the old
entry places outside the image. Therefore the terminal history is exactly
`entryEnv`; `entry_exit` checks all required observable and saved tags.

## Governing context

[observed] Read `SPLIT.md` in full, the four frozen modules, the T checks,
and `SPIKE-PSTORE.md`. Applied `llp-orient` and `style`; foundation is empty,
and the root/current documents remain Draft. The relevant implemented
boundary is LLP 0002.003#31-the-theorem-and-its-trusted-base and
LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary, with the existing
dscan result at LLP 0002.003.001#714-the-direct-scan-image-proved.
No LLP changes or process additions are needed; hand-off: none.

## Verification

[observed] All Lean commands ran inside `validator-layout/`, serially,
with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`, through the requested guard, using
`lake --offline env lean -M 30000 -j 1 -o <module.olean> <module.lean>`.
Successful logs are `raw/T-static-kernel.log` (174.6 seconds, 3.87 GB peak),
`raw/T-history-v2.log` (2.2 seconds, 3.12 GB), `raw/T-checks-v3.log`
(2.3 seconds, 3.13 GB), and `raw/T-proof-final.log` (2.1 seconds, 3.07 GB).
The final Proof output was removed and rebuilt cleanly after adding its
Checks import. All four modules pass with no warnings or errors.

[observed] Development logs preserve the initial elaboration failures;
those were corrected before the successful builds. The four frozen module
SHA-256 values still match `SPLIT.md`. `git status --short` shows only
this new directory. No commits, staging, agents, clones, network, remote
commands, stash, package rebuild, or repository gate were performed.
