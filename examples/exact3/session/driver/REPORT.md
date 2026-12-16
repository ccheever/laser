# Hostless driver

Both assigned files are at rung 2. They total 1,595 Rust lines.
The 623-line source is partial. The 972-line Rust test file
is replayed. Rungs 0, 1, 3 and 4 have zero rows. No file is complete.

The K implementation controls the launch and action schedule, reader
and close order, work windows, clocks, layout comparisons, text hints,
diagnostics and failure ordering. The linked archive includes checks.
Rust still provides service objects, projects payloads, walks authored
sources and owns the generic reader and result storage. The launch
group is unavailable. The projection assumes u32 lengths and sufficient
memory for strings. These constraints prevent a complete replacement.

## Checks

- Lean approved 136 sites and kept 44 checks on each target. Both
  release builds passed. The separate nine-group build passed with
  49 shared record round trips on native64 and wasm32.
- All 255 cases passed on optimized native, ASan/UBSan, Pilot and
  Wasm. All 32 native session records matched byte for byte. All
  40 layout and 51 primitive vectors matched. The native comparison
  covered one million generated clocks and one million HTTP bodies.
- All 120 targeted changes, 24 sampled mutations and 29 binding
  early returns were detected. The binding checks use direct probes.
- The 11 paired layout samples each measure 350,000 calls. Median
  Rust time was 700,583 ns and K took 912,250 ns. Both used 1,680
  input bytes and zero additional heap bytes per call. The host was
  heavily loaded. These measurements apply only to layout.

## Blockers

The portable and Cargo checks ran in stages. The integration result
is 1. The original and K-linked suites had identical failure lists.

| Suite | Passed in each | Failed in each | Ignored in each |
|---|---:|---:|---:|
| Driver subset | 18 | 1 | 0 |
| exact-session including driver | 427 | 16 | 76 |
| exact-session-verify | 114 | 6 | 16 |

The Notes driver assertion at test_driver_tests.rs line 734 expects
three successes. The pinned app returns four. Five web cases could
not start Bun. The other session failures involve selection, a fixture,
Notes walks, a launcher and record output. The dependent fails CLI
replay, static inventory, property parsing and Notes assumptions.
Both packages exited 101 in both trees. No tests were changed.

The files under examples/exact3/session/driver include evidence.json
with both sets of failure output, research.md with the comparison and
NOTES.md with lead integration requests. The next
steps are to integrate the missing service and payload representations
and rerun the unmodified suites when the reference blockers clear.

The aggregate repository check passed in 17.46 seconds after two
60-second timeouts. All four checks also passed separately, including
seven budget categories, 22 cap tests, issue format and 2,307 references.
