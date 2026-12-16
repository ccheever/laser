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

## Independent audit

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for F1 through F4 and N1.
The gate passed from a fresh export of the indexed sources and their
providers with LANE_ROOT unset and the normal Cargo build cache. The
separate build mode produced six archives with no Rust tree. The K pin
was `3214567e49a7c269f30b969994aa3e2fde1541a2`. Rust was
`rustc 1.100.1 (20ddd0171 2026-11-25)`. The base copies matched snapshot 007
byte for byte.

## Checks

* 533 cases passed on each of native O3, ASan/UBSan, Pilot and Wasm.
  They covered 377 scalar vectors, 69 styled and cache cases,
  1 bucket guard case, 28 wire and corpus cases and 58 AppKit and
  source cases. Inputs included 55 callback records, 231 cache
  observations and 2,599 AppKit queries.
* Each ASCII stream compared 1,000,000 generated inputs. The other
  comparisons exercised 1,000,000 reflows, 1,000,000 frame font operations,
  1,000,000 record and cursor cases, 1,000,000 styled requests,
  1,000,000 cache measurements and 1,000,000 calls per bucket method.
* The real CoreText comparison matched 3 revisions, 2 preparation
  counts and 16 reflows with only EXST elapsed time normalized. A frame
  was cloned, retained past session release and queried on another thread.
* All 34 binding skips and 34 after-call substitutions were detected,
  as were 8 scalar bypasses, 8 scalar faults and both glyph faults.
  On the adapter path, 4 changed widths reached the callback and all
  4 replacements with a Rust result were rejected. The Mac adapter's
  early platform return also failed as expected.
* Seed 1 rejected 224 of 232 sampled changes across 10 implementation files.
  Four refreshed sweeps sampled 40 each. The six unchanged files retain
  their recorded sample and pin. See [mutation-survivors.tsv](mutation-survivors.tsv)
  for the 8 equivalent cases and [evidence.json](evidence.json) for hashes.
* The archive link included all 6 libraries. Lean counts follow below.

| Unit | Approved | Residual |
| --- | ---: | ---: |
| scalar | 1 | 0 |
| flow | 49 | 9 |
| fonts | 13 | 6 |
| tier | 151 | 66 |
| bucket | 146 | 124 |
| styled | 153 | 115 |
| ASCII | 13 | 9 |

## Cargo and remaining blockers

Both unmodified and adapted Cargo runs exited 101. Each passed 102
tests including doctests, with the same two stock failures. Session
passed 73 tests. The origin dependent passed 28 unit tests and one
doctest. The live trace recorded 15 publications and
15 completions in the original styled tests. The cache tests
entered K for 26 admission checks, 22 lookups and
19 commits. No origin unit test entered a text binding.

```
applier_and_swift_stay_within_their_ceilings
Swift has 23066 lines, ceiling 23000
source_limits_and_session_ownership_hold
apple/native-views/ModuleCarrier.swift contains process state: static var
```

* tier2_text.rs (864 lines) still needs the live CTFont and Prepared
  jobs, shaper, session loans, clocks, device benchmark and JSON writer.
* text.rs (253 lines) still needs engine boot and constructor dispatch,
  canvas min_content, the StyledMeasure invocation and scoped storage.
  Generated owner slices stop at i32::MAX elements. A refused append
  still triggers an assertion. No four-GiB request was executed.
* mac_text.rs (213 lines) still uses RandomState, plan_has_list and
  StyledPlatform. Empty run lists now reach the K admission check.

The lane root BLOCKERS.md and repro/ document the missing capabilities.

## Timing and memory

All 6 optimized checksum pairs matched. Median nanoseconds for one
million width offers were 2,722,583.5 in Rust and 3,235,562.5 in K.
Median process peak RSS was 2,097,152 bytes for Rust and
2,097,152 bytes for K. K was slower in this run on the shared
machine. The samples are in [bench.json](bench.json).

## Repository gate

The combined `npm run check` passed on retry in 55.74 seconds.
All four parts also passed separately, covering seven budget categories,
22 caps tests, issue formatting and 2,475 references across 337 LLP
documents. The first attempt exceeded the shared time budget during
the reference scan.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```
