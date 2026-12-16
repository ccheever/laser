# Apple text lane

Local branch lane/apple-g-text. All five rows reach differential rung 2.
There are three partial sources (1,330 lines) and two replayed test files
(379 lines). Total 1,709 original lines. Rungs 1, 3 and 4 have zero rows.
No source file is complete. Do not promote the matched red suite to rung 3.

## Checks

* 508 cases passed on native O3, ASan/UBSan, Pilot and Wasm. The groups
  cover 359 scalar cases, 65 styled and cache cases, 26 wire and corpus
  cases and 58 AppKit and source cases. Includes 55 callback requests,
  210 cache observations and 2,599 AppKit width queries. Two additional
  native ASCII predicates each matched one million generated inputs.
  Each of the font map, reflow and EXGL record comparisons also ran one
  million generated cases. The styled comparison exercised one million
  requests against PlatformStyledMeasure. Reflow and glyph output exposed signaling NaN viewport
  and glyph offset payload differences. Both fixes are covered.
* Lean approved and residual sites respectively were 1/0 for scalar,
  153/115 for styled, 139/119 for bucket, 148/66 for Tier-2, 46/9 for flow,
  13/6 for fonts and 13/9
  for ASCII. The native link force-loaded all six integration archives.
* The paired CoreText probe matched three revisions, two preparation
  counts, a cloned frame across thread and session release, and 16 reflows in both modes after zeroing EXST elapsed time.
* The eight scalar substitutions, eight scalar source seeds, both ASCII
  defects and 32 skips and 32 post-call substitutions were detected. Per-file
  kmutate runs sampled 112 changes across ten files, refused 107 and
  left five equivalent changes explained in mutation-survivors.tsv.
  Two initially missed Tier-2 faults are now refused. Use ./check.sh
  mutate to refresh this separate sweep.
* Stock and adapted cargo test --offline --locked --no-fail-fast for
  exact-apple-session and exact-apple-origin both exited 101. Session
  passed 73 and failed two. Origin passed 28 and one doctest. The failed
  tests in source_contract.rs and their output are below.
* npm run check passed with 22 caps tests and zero reference errors.
* ./check.sh bench matched all six checksums. Median nanoseconds per
  million offers were 2,253,416.5 in Rust and 2,218,562 in K. Median peak
  process RSS was 2,097,152 bytes each. The paired samples are in bench.json.

## Blockers and next work

```
applier_and_swift_stay_within_their_ceilings
Swift has 23066 lines, ceiling 23000
source_limits_and_session_ownership_hold
apple/native-views/ModuleCarrier.swift contains process state: static var
```

These are stock failures outside the group. See BLOCKERS.md for the owner
loan compiler reproducer and each missing provider. Session boot needs
the live loader, engine, links and canvas. The cache still borrows typed
guard facts and the original RandomState. Tier-2 still relies on CoreText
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
