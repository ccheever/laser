# Apple tool typography audit

All seven assigned Rust test files remain partial. They contain 2,735
lines. The integration tests have no production library API. The
private helper checks support rung 2, with no whole-file replay claim.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 7 | 2,735 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Seven audit steps

1. **Toolchain** — Laser 3214567e and rustc 1.100.1 ran 517 checks on optimized native, sanitized native, Pilot and Wasm, plus nine million generated comparisons.
2. **Portability** — The default check passed from a git archive of a2c3989b4d on macOS arm64 with initially empty build directories. Linux execution remains unverified.
3. **Standalone K** — The archive built and replayed without RUST_TREE, EXACT3_BASE or LANE_ROOT. The native build approved 196 sites with 96 residual, the portable suite 1,775 with 230 residual.
4. **Runtime adapter** — The original geometry test returned through K six times. Both a skipped call and an ignored K result were detected. The dependent reaches the sibling selector, leaving rung 3 open.
5. **Inventory** — The seven wc line counts match the table. All rows are unique across the port. The checks cover 501 differential cases and 16 K boundary cases.
6. **Refusals** — The Swift writer now preflights capacity. K rejects malformed UTF-8 and invalid ink tags. Signed floating zero agrees with Rust in nested exact values. All 22 focused faults were detected.
7. **Mutations** — All 120 sampled changes to the three updated inputs were refused. Four unchanged files retained 160 sampled results. The total is 279 of 280 refused with one equivalent assignment in mutation-survivors.tsv.

All 76,915 archived paths retained their file contents, symlink targets
and executable permissions after the checks. See oracle/archive.json.
The default and full evidence matched outside the host section.
The repository check passed all seven budget categories, 22 tests,
issue formatting and 2,475 reference checks across 337 LLP documents.

## Results and limits

The four schedules span 1,596 positions. The 42 support traces use
host doubles. All 23 Swift programs compiled with the simulator SDK.
The 508-file join built across 15 groups with 16,780 sites approved and
9,576 residual. The stock typography subset passed 9 and ignored 8.

The archive's stock and linked text_styles suites each passed 13 and
ignored 10. The linked run traced 23 style-row returns. The full stock
and two linked runs of exact-macos each passed 128 and ignored 77.
Both linked dependent runs traced 359 typography selection returns.

**The archive's full check exited 1.** The isolated AppKit case passed
on the linked binary and failed on stock. Both binaries passed two
further isolated repetitions. All six isolated runs had zero traced
selection calls. See oracle/isolation.json and oracle/isolation-repeats.json.

    host checks failed: ['isolation']

The initial linked dependent runs each passed 127, failed 1 and ignored
77. Both isolated binaries then failed without a traced selection call.
The first audit rerun passed all 128 enabled tests on stock and both
linked runs. Both isolated scroll checks passed. No cause was established
for the earlier failures recorded in oracle/scroll-history.json.

    host/macos/tests/navigation_insets.rs:60
    appkit_navigation_scroll_keeps_native_range_and_indicator_clearance
    main/main.swift:2895: Precondition failed: only the resting offset is due

The seven live simulator cases require CoreSimulator state and socket
paths outside the permitted workspace. The products group is absent.
The device byte test failed on both stock and linked builds. The linked
test reached selection once. The test name comparison matched. Neither
build could measure an executable or bundle.

    read Rust libraries for aarch64-apple-ios
    No such file or directory (os error 2)

The pinned toolchain lacks the non-simulator iOS target and the brief
prohibits installs. The remaining work needs a device toolchain, an
authorized simulator workspace, product integration and the lead's
crate-wide adapter. Rust still owns JSON projection and file logging.

The nine paired geometry samples measured 192,512 calls per arm.
Median Rust and K times were 1,444,333 and 2,399,042 ns respectively.
Both process peaks had a median of 1,949,696 bytes. The shared-machine
timings omit rendering, sockets and JSON projection.
