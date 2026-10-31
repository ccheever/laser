# [observed] Slice O — offset checks

[observed] `Lz4W.Paths.O.offsetCheck : Lz4W.Split.OffsetCheck` is proved with
exactly the frozen type and no additional hypotheses. `O.lean` imports the
proof and prints all 45 local theorem axiom inventories. `Lz4W.lean` imports
the umbrella. No other lane's frozen statement is proved here.

[observed] The proof covers these actual machine paths from word 108:

| Condition | Destination | Steps |
|---|---|---:|
| Fewer than two source bytes | Refusal and RET | 5 |
| Zero or prehistory offset | Refusal and RET | 10 |
| Valid offset, low nibble 15 | Match-length cut, word 123 | 13 |
| Valid offset, nonextended length at most cap | Match-copy cut, word 136 | 15 |
| Valid offset, nonextended length above cap | Words 136–138, refusal and RET | 20 |

[inferred] The last row is the cap ≤17 corner: a nonextended match length is
at most 18. That path proves that the abstract readLength refuses, executes
the physical remaining-capacity guard, and uses the checked common RET path.
The proof does not change the frozen invariant or leave this case to T.

[observed] Departures preserve the source, output history, memory and ABI
frames, the complete remaining answer, and the common credit. They supply
actual `Abstract.Steps`. Early refusal proves the remaining answer is none
and supplies the complete `Exit`; it need not execute postponed abstract
extension reads. x5 names the current match start on both match departures;
x10 is not assumed live at word 136.

[observed] Reusable helper candidates, all local to `Lz4W.Paths.O`:

- [observed] `OMachine.lean`: `execute`, `listed`, `checked`, and
  `segment_of_checked` compose a finite list of actual image instructions
  into a safe `Segment`, deriving subsequent image placement from its frame.
  `sub_result`, `cmp_eq`, `cmp_z`, `cmp_lo`, `cmp_ls`, `cmp_hi`, and the
  scalar execution rules expose ordinary word arithmetic and flags.
  `ptr_sub_ptr` and `ptr_sub` discharge pointer differences without wrap.
- [observed] `OBytes.lean`: `bytes_get_nat` connects a frozen byte snapshot to
  memory; `offset_load_nat` proves the two-byte little-endian LDRH value.
- [observed] `OAbstract.lean`: `resume_offset_step` and `resume_length_step`
  preserve the continuation; the three refusal lemmas establish none for
  missing offsets, invalid offsets, and lengths above cap.
  `exit_after_refusal` combines a store-free prefix with `refusal_exit_at`
  after establishing its remaining answer and budget.
- [observed] `OWords.lean`: the five `*_execute` summaries and five
  `*_segment` lemmas cover input, offset, departure, short-length, and
  capacity paths. Both low-nibble mask lemmas are available independently.

[observed] Orientation scope is this bounded word slice. Foundation is empty
and the root LLP is Draft. Governing rationale is LLP 0002.003.003 §2–3;
the frozen `Statement`, `Split/Statements`, `Abstract`, and `SPLIT.md` define
the implemented boundary. No design or process change is needed. Hand-off:
none; the orchestrator can hoist helpers and instantiate `Slices.offset`.

[observed] Validation inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/O-umbrella.log lake build Lz4W.Paths.O
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/O-final-build.log lake build Lz4W.Paths.O Lz4W
python3 check_image.py > raw/O-image.log 2>&1
```

[observed] Both guarded builds pass. The final build took 2.5 seconds with
peak RSS 0.79 GB. Every audited local theorem uses only `propext`,
`Classical.choice`, and `Quot.sound` (or fewer). The image check passes:
250 words, 1,000 bytes, unchanged SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.

[observed] Repository verification uses SPLIT.md's root-scoped isolated
index, adapter and objects under ignored `validator-lz4w/raw/`, with the
following root commands after that setup:

```sh
(
  export GIT_INDEX_FILE="$PWD/validator-lz4w/raw/check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-lz4w/ showcase/decomp/harness/build.rs
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/O-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index repository check passes: all budgets, 22/22
caps regressions, issue formatting, and LLP references/metadata, with zero
errors or unchecked references. Output is retained in `raw/O-check.log`.
Both whitespace checks pass. The four re-frozen source hashes still match
SPLIT.md. No real-index staging or commit is performed. No network, remote
command, clone, stash, or agent is used.

[observed] Work started at 10:14:58 UTC on 2026-10-31. Proof development,
validation and handoff took about 15 minutes (10:15–10:30 UTC). No proof goal
is open.
