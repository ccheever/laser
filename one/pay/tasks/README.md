# Frozen maintenance tasks

The independent setter fixed these two tasks and expected outcomes before seeing
the prototype implementation. Phase 2 stayed sealed
until the coordinator accepted and froze phase 1. Both are now open. The original
receipt and protocol retain their historical sealing language.

The combined commitment is
`e28658e5065c73778db8b822152d76558cdd034a81ffea6269e30342dd777e40`.
The six committed payloads are the two briefs, two outcome files, original checker
and protocol. `receipt.json` is the exact original receipt. See its per-file and
per-phase hashes. The original generation command was not retained as a script.
The compressed outcome files preserve the exact original JSON bytes
in gzip files with zero timestamps.

This verifies every payload and all three commitments.

```sh
python3 -B one/pay/tasks/artifacts.py
```

Choose a fresh directory for restoring the originals.

```sh
python3 -B one/pay/tasks/artifacts.py /tmp/maintenance-originals
python3 -B /tmp/maintenance-originals/checker.py --phase 1 "$PHASE1_LIBRARY"
python3 -B /tmp/maintenance-originals/checker.py --phase 2 "$PHASE2_LIBRARY"
```

Expected outputs were fixed independently with Python's JSON decoder on the
selected valid cases (no float-format ambiguity or unpaired surrogates) and direct
byte enumeration for scanner positions. Invalid cases specify rejection and reset.
Invalid ranges additionally specify their exact error code. The tests exercise the
actual reader and the scanner export. Each phase runs 2,514 cases.
These finite checks cannot establish leak freedom or memory safety.

## C ABI correction

The frozen checker declares every length as `ctypes.c_uint32`. The delivered macOS
headers declare slice lengths and copy-buffer capacity as `size_t`. See `abi.json`
for the inspected declarations and header digests. Explicit `start` and `limit`
parameters and all integer return types remain `uint32_t`. On this arm64 Mac,
`size_t` has 8 bytes and `uint32_t` has 4. Passing these small tests with the frozen
declarations does not establish that those declarations are ABI-correct.

`checker_size_t.py` is a separately named supplement. It retains the same frozen
cases and checking flow, but reads the compressed outcomes directly and uses
`ctypes.c_size_t` in the four length/capacity argument positions. The original
`checker.py`, briefs, receipt, protocol and expected outcomes are unchanged.

```sh
python3 -B one/pay/tasks/checker_size_t.py --phase 1 "$PHASE1_LIBRARY"
python3 -B one/pay/tasks/checker_size_t.py --phase 2 "$PHASE2_LIBRARY"
python3 -B one/pay/tasks/replay.py "$PHASE1_LIBRARY" "$PHASE2_LIBRARY"
```

The replay verifies the commitments, restores exact originals in an automatically
removed private directory, runs both checkers on the matching deliveries, and
requires the ABI-correct checker to reject both crossed deliveries. Every native
worker has a 30-second deadline. The replay also bounds each checker process.

`results.json` records the 2026-12-30 replay using the two dylib hashes it names.
Both matching deliveries passed all 2,514 cases with both checkers. Both crossed
controls failed at scanner case 20, showing that the tasks have different scanner
requirements. The [replay instructions](../README.md#replay-the-two-deliveries)
reconstruct both source trees for a fresh build.

See [LLP 0068.037.000](../../../llp/0068.037.000-when-verification-pays.research.md).

## Supplemental unchanged-entry runtime replay

`python3 -B one/pay/edit_runtime.py --contention "describe timing coordination and host load"`
materializes initial checked16, step 1 and step 2 with `edits.prepare`, plus an
independently built initial duplicate. It checks the generated 16-byte loop and
actual linked reader/probe vector paths, applies the ABI-correct frozen tests
where the extra entry exists, and checks successful/invalid reader outputs and
cleanup before timing. The final scanner must stop at slash.

The timed entry is always `json_parse` followed by `json_end`, using the same
posts, prose and small corpora plus a valid ASCII JSON string with 8,192 content
bytes and a slash every eighth byte. The corrected `perf/clock.c` size_t interface
runs 41 shuffled blocks and three warmup blocks. Repetitions are 8, 8, 20,000 and
256 respectively. Preparation and compilation are outside the timed phase.
`--release-file` optionally waits after preparation for a fresh coordination file.

`../edit-runtime.json` and `../edit-pairs.jsonl` contain exploratory metadata,
paired ratios/bootstrap intervals and all raw samples. They do not promote a
runtime candidate or measure allocation/memory costs. A duplicate interval is a
noise control, not an adoption threshold for this supplemental comparison.

The 2026-12-30 replay compares step 2 with the initial reader.

| Input | Ratio | Bootstrap 95% interval |
| --- | ---: | ---: |
| posts | 1.024 | 1.008–1.034 |
| prose | 1.000 | 0.999–1.004 |
| small | 1.012 | 0.990–1.046 |
| slash-heavy string | 4.163 | 3.734–4.355 |

The slash-heavy ratio versus step 1 was 3.955 [3.844, 4.537]. This synthetic
workload exposes the cost of stopping and continuing at every slash. The small
duplicate control was noisy [0.919, 1.093]. No source-algorithm gain is claimed for
step 1, whose scanner and parse behavior remain unchanged. Each ratio is the median of
within-block ratios.

The native timing phase took 8.02 seconds after the other lane's native/memory
work finished. Compilation and correctness checks preceded the release. Host load
averages remained about 99/113/105, so the machine was not quiet. The first replay
applied the linked-path/width gate separately to the exact binaries before timing
while its loaded harness waited. The current script automates that same gate.
The report distinguishes the loaded harness hash from the current replay script
hash and includes the independent binary-bound qualification records.
