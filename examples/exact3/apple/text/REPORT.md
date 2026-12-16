# Apple text lane

Local branch lane/apple-g-text. All five rows reach differential rung 2.
There are three partial sources (1,330 lines) and two replayed test files
(379 lines). Total 1,709 original lines. Rungs 1, 3 and 4 have zero rows.
The stock suite still fails and the dependent does not exercise text.

## What moved

* tier2_text.rs moved the two reflow passes, paragraph metadata, counters,
  visibility and frame font map into K owners. A retained frame now looks
  up raw size bits in sorted AppleFont rows. The K wire writer preserves
  NaN payloads and the viewport clamp handles signaling NaNs.
* text.rs moved offer selection and canvas paragraph construction into
  the same operation that publishes callback storage.
* mac_text.rs moved style and strut equality, edges, atom and exclusion
  guards, hash arguments and bucket selection into AppleBucket.

The pre-edit check ran 490 cases on compiler 3214567e. Reflow case 182
exposed a signaling NaN viewport error. Wire case 28 exposed loss of
NaN payload bits in glyph offsets. Both now match the Rust oracle.

## Checks

* 509 cases passed on native O3, ASan/UBSan, Pilot and Wasm. There were
  359 scalar cases, 65 styled and cache cases, 1 bucket guard case, 26 wire
  and corpus cases and 58 AppKit and source cases. The vectors include
  55 callbacks, 210 cache observations and 2,599 AppKit queries.
* The two ASCII comparisons each ran 1,000,000 generated inputs.
  Separate comparisons ran 1,000,000 reflows, 1,000,000 font key operations,
  1,000,000 records and 1,000,000 styled requests. The window oracle compared
  1,000,000 cache measurements and 1,000,000 inputs per raw bucket method.
* Lean approved/residual counts were 1/0 for scalar, 153/115 for styled,
  146/124 for bucket, 148/66 for Tier-2, 46/9 for flow, 13/6 for fonts
  and 13/9 for ASCII.
  The native link force-loaded all six integration archives. Vendored
  base files matched snapshot 007 byte for byte.
* Real CoreText matched 3 revisions, 2 preparation counts,
  16 normalized reflows across both modes and a font frame cloned
  before session release and queried on another thread. Only EXST
  elapsed nanoseconds were excluded from the wire comparison.
* The generated binding harness detected 34 skips and 34 substitutions after a call.
  It also detected 8 scalar bypasses, 8 source seeds and both ASCII defects.
  These driver checks are separate from actual Cargo invocation counts.
* Seed 1 samples across 10 K files rejected 114 of 120 changes. See
  mutation-survivors.tsv for the 6 equivalent cases. Unchanged files
  retain the earlier samples with compiler and input hashes. The initial
  cache mutation run missed three changes to float classification.
  Per-slot signed-zero and NaN guards now reject them.
* Both Cargo runs exited 101. In both stock and adapted builds
  the session passed 73 tests with two failures. The dependent passed 28
  unit tests and one doctest. See the failure diagnostics below.
* ./check.sh bench matched all 6 checksums. Median nanoseconds per million
  width offers were 1,940,562.5 in Rust and 1,932,583.5 in K. Median peak process
  RSS was 2,097,152 bytes for each. Workload and samples
  are in bench.json. The shared machine was under heavy load.

## Repository gate

npm run check exceeded the shared budget. Running the four parts separately
passed all seven budget categories, 22 caps tests, issue formatting and
the LLP reference scan of 2,376 references across 337 documents.

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.20.0/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.20.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.03s.
```

## Blockers and next work

```
applier_and_swift_stay_within_their_ceilings
Swift has 23066 lines, ceiling 23000
source_limits_and_session_ownership_hold
apple/native-views/ModuleCarrier.swift contains process state: static var
```

These are stock failures outside the group. The lane root BLOCKERS.md
lists each missing provider and the three examples under repro/. Session boot needs
the live loader, engine, links and canvas. A single generated owner
slice is limited to i32::MAX elements. Rust supplies the original
RandomState hash and platform call. Tier-2 still relies on CoreText
font holds, shaper, prepared jobs, timers, device benchmark and session
output lifetime. The dependent's custom platform limits coverage.
Recheck integration after those providers and the Swift fixes land.

The live generated-binding trace recorded 15 publications and completions
from the two original styled tests, 22 lookups and 19 commits from the
three cache tests, and zero text calls in the 28 origin unit tests. The
binding audit runs as the final step of ./check.sh.

## Vendor whitespace

The full branch diff check reports one upstream blank line.

```
examples/exact3/apple/text/vendor/scene/bytes.lsrk:11: new blank line at EOF.
```

The copy must stay byte-identical to the scene provider. The diff check
passes for the group's own files.
