# Apple tool typography handoff

Seven test files covering 2,735 physical Rust lines remain partial.
The highest supported rung is 2 for each row. No production Rust source
belongs to this group. The original tests stay in Rust.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 7 | 2,735 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Passed checks

* The native Lean build approved 190 sites with 90 residual. The portable
  suite approved 1,734 with 224 residual. The lead's 508-file native
  join approved 16,774 with 9,570 residual across 15 groups.
* All 511 checks passed on optimized native, ASan/UBSan, Pilot and
  Wasm. There were 499 differential cases and 12 K boundary checks.
  The 42 support traces use host doubles. The 1,596 scheduled positions
  and 23 scripted process outcomes carry no live UIKit evidence.
* All 22 focused runtime mutations failed as intended. The final sampled
  survey refused 279 of 280 across seven K files. The equivalent survivor
  is documented in mutation-survivors.tsv. A prior missed nonfinite
  check in sizes.lsrk was caught after correcting the test input.
* The stock typography selection passed 9 and ignored 8. The original
  geometry case passed with six K returns. The bypass produced none
  and was detected. The full text_styles binary passed 13 and ignored 10
  both stock and linked. Linked selection returned 23 times. All 23
  Swift programs compiled against the simulator SDK.
* Nine paired projected geometry samples each made 184,320 calls per
  process. The median times were 1,317,875 ns for Rust and 1,011,750 ns
  for K. Both median peaks were 1,966,080 bytes. See research.md for
  the first slower K result and the limits on interpreting either run.
* The repository gate passed all seven budget categories, 22 of 22
  budget tests, issue format and 2,475 references across 337 LLP docs.

## Open checks

The products group is absent. The seven simulator cases require
CoreSimulator state outside the lane. The resident socket paths also
cross its boundary. The device byte case ran separately and failed
after one linked return with `read Rust libraries for aarch64-apple-ios`
and `No such file or directory (os error 2)`. Installation is prohibited.

The linked exact-macos dependent passed 127, failed 1 and ignored 77 on
three runs, with 359 typography selection returns each. The stock full
run passed 128 and ignored 77. Both isolated scroll runs failed without
a traced selection return.

    host/macos/tests/navigation_insets.rs:60
    appkit_navigation_scroll_keeps_native_range_and_indicator_clearance
    main/main.swift:2895: Precondition failed: only the resting offset is due

The cause is unresolved. The linked checks cover the sibling selection
implementation. Private test helpers cannot be invoked by a dependent.
The lead still needs the production adapter, a working device toolchain,
authorized live measurements and a clean dependent run for rung 3.
Evidence and exact commands are in evidence.json and oracle/*.json.
The host checks ran individually. The default check records their prior
results. Use `./check.sh full` to rerun them and propagate suite failures.
