# Apple tool origin blockers

## Boundaries by file

All nine files stay partial. The first number counts Rust lines in the
specific functions that need the named capability. The second is the full
row withheld from complete or replayed status. Ranges are inclusive at
Exact3 fa6a2bcc, from the function declaration through its closing brace.
They count the affected functions, including work K already handles.
The test counts cover the open cases directly, excluding shared helpers.
The table names the main dependency for each row. It does not imply that
supplying it would prove every other guard.

| Rust file under apple/tool | Affected / row | Rust lines | Needed capability and smallest example |
|---|---:|---|---|
| src/build/account_origin.rs | 84 / 286 | 78–114, 129–161, 165–178 | A retained Contract account snapshot lending partition, manifest, grants and plan predicates. [account.lsrk](repro/account.lsrk) shows why partition and auth are distinct. |
| src/build/origin.rs | 62 / 216 | 55–77, 89–115, 186–197 | A CompileSession owner that lends the validated Plan, SourceMap and envelope together until publication. [compile.lsrk](repro/compile.lsrk) checks the lifetime boundary. |
| src/build/origin_product.rs | 143 / 376 | 47–58, 89–160, 183–194, 196–226, 288–303 | A completed product job across app_product_at, device Cargo, artifact discovery and cleanup. [product.lsrk](repro/product.lsrk) separates command and artifact outcomes. |
| src/build/account_origin_tests.rs | 53 / 572 | 178–188, 227–268 | A fixture bridge for the original tests' independent callback and Swift hook inputs. [hooks.lsrk](repro/hooks.lsrk) distinguishes the two loans. The seeded callback deliberately avoids selection. |
| src/build/origin_tests.rs | 7 / 656 | 198–204 | Filesystem fixture creation and readback in App::in_directory. [fixtures.lsrk](repro/fixtures.lsrk) checks the returned bytes. This setup-only test has no production origin call. |
| src/build/origin_product_tests.rs | 315 / 954 | 571–583, 587–595, 609–632, 636–690, 694–709, 717–914 | A permitted Apple SDK qualification worker producing linked products and same-path controls for six ignored tests. [sdk.lsrk](repro/sdk.lsrk) checks completion before comparison. |
| tests/account_origin.rs | 38 / 126 | 40–77 | Two actual Simulator builds of the account and Hello apps. [two_apps.lsrk](repro/two_apps.lsrk) shows the need for independent maps. |
| tests/account_origin/link.rs | 4 / 81 | 78–81 | Access to the linked Product's sibling link.map through std::fs::read. [link_map.lsrk](repro/link_map.lsrk) requests the file name. |
| tests/account_simulator.rs | 134 / 1070 | 937–1070 | An authorized live session with Simulator, XCTest, Keychain and TestIdp. [simulator.lsrk](repro/simulator.lsrk) shows the refresh observation the host must supply. |

The nine small K files model the provider inputs at the boundary. They
are standalone examples. Run `"$LASER" check repro/NAME.lsrk` for each.
All nine returned `OK` with `0 diags` on 3214567e. No missing language
feature or compiler rejection has been established for these interfaces.
The coordinator must arrange provider ownership or host access. The lane
does not request a new compiler intrinsic for files, Cargo or Simulator.

The original library still fails on both arms. The image stamp expects
Git metadata absent from the pinned work tree. The separate scratch Git
retry retains the original failure. The stock Swift ratchet reports
`Swift has 23066 lines, ceiling 23000; reduce its source`. Both arms
exclude the process test that attempts to signal PID 1. The lane cannot
run live network journeys or convene reviewers.

## Friction

* Reusing a named slice of the entitlement buffer for a following write
  produced `[LSR1003] aliasing conflict on \`dst\`: cannot acquire Exclusive access while Shared lock (from 624900..624917) is active (Law 1)`.
  The fixed test calls `dst.as_slice().eq_at(...)` directly at each
  assertion. Ending the borrow at the last use of the named slice would
  let the test keep the local name. The shipped check keeps exclusivity.
* A packed source range cannot distinguish a maximal point from the
  all-ones absent marker. The bridge uses the provider's separate
  status and pair at the limit. An optional pair would be clearer.
* A single slice of grant text cannot express a field beyond u32.
  `at_origin_fragment` takes u64 offsets, character-aligned input and
  two comparison bytes. A native sequence of borrowed windows would
  avoid the host loop. Long-record tests use small forced windows and
  a synthetic 2^32 offset. No four-gigabyte allocation was attempted.
  Other single-slice paths including Swift, maps and diagnostics still
  lack end-to-end evidence at that size. Keep R12 open.
* The original two-call size-and-write protocol scanned the record
  three times including the control check. The small writer now uses
  a reserved output bound in one call. The host still owns the result.
* The native linker needs compatible SDK stubs. AT_SDKROOT supplies
  SDKROOT only to native Laser. Hostless CLI fixtures need a relative
  path to the same scratch target to fit Darwin's socket path limit.
* The compiler notes' earlier heading and the lane binary differ. The
  sourced binary reports 3214567e. Never substitute a different binary
  when comparing mutation receipts.
