# Contract lower • locales

All six assigned files reached rung 3 on Laser 2f0700f0 and Exact3
fa6a2bcc. This accounts for all 909 lines at their highest attained
rung. No files remain at rungs 0, 1 or 2. Rung 4 is for independent
review. The complete check exited successfully. See evidence.json and
coverage.csv in examples/exact3/contract/lower/locales.

* Six assigned files, 909 physical lines. No other lowering group claimed.
* Lean certified 739 of 1,236 production sites. 497 retain runtime checks.
* 787 Rust vectors matched through the adapter. 142 test batches passed
  optimized native, ASan/UBSan, Pilot and Wasm. K matched 30,168 ICU
  probes and 1,110 CLDR records and rejected all 1,110 one-byte-short
  buffers.
* All 20 targeted faults were refused. Of 320 sampled faults across
  eight implementation files, 317 were refused after adding cases and
  rerunning survivors. The other three are documented equivalents on
  the pinned input domain in mutation-survivors.tsv.
* The default suites passed 205 lower tests and 177 exact-engine-origin
  tests. The ignored runs added three operand-limit and two origin-model
  tests including the 200-session generation and seed 1245. All 387
  passed. Together the default suites called K from all six modules.
  The original test files and embedded format test were unchanged.
* The CSS number benchmark used eight alternating pairs of 240,000
  calls, with 120,000 accepted per sample and 1,536 KiB peak RSS for
  the combined driver. The shared machine gave noisy timings.
* The Laser repository check passed all four parts including 22
  regression tests. No further work remains in this assignment.
* No unresolved blocker. The adapter still depends on the surrounding
  job and expression and Plan producers. It allocates temporary
  projections. Boundary and integration assumptions are in README.md.
  The lead's aggregate counted 915 lines including trailing empty
  segments and accepted the group's 909 physical lines.

## Development failures

The Rust fixture reported E0308 for Strings versus Arc<Strings>.
The first wrappers reported “unexpected > after inclusive range” and
E0599 on Attr.span. The first media fault anchor raised
“AssertionError: !=0x7ff0000000000000”. The first CLDR input manifest
failed “assert len(p.stdout.splitlines())==len(tags)”. The direction
loops and later an enlarged format test reported “Lean cutpoint check
failed. Function not proved.” Revisions and successful reruns are in
research.md and lane BLOCKERS.md. One early frame mutant needed a
manual stop. A media sweep wrapper reported “unexpected EOF while
looking for matching” after an edit during the run. All 40 media
results were already recorded. Replays of the three survivors failed
as expected with added tests. The final frame sweep reported “40
seeded, 40 refused, 0 timed out, 0 SURVIVED”. The stock Rust builds
warn that web_page, is_frame_command and SESSION_ACTIONS are unused
because their internal consumers now call the K definitions.
