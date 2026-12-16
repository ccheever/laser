# Swift link and product paths

Run ./check.sh in a sourced lane or set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and RUST_TREE.
Use ./check.sh bench for the paired baseline. Coverage records the
implemented subset of this interface. Shipping Rust remains the reference.

| Rust in build | K interface | State and release |
| --- | --- | --- |
| paths::catalogue_archive | at_link_catalogue_archive | Catalogue lends a successful read and target. K joins OS bytes and the requested piece. |
| source_paths, link_paths | at_link_source_paths, at_link_paths | K emits ordered arguments, caller owns the destination command. |
| fold_sdk_source | at_fold_sdk_source | Host reads SDKSettings.json. K visits the borrowed bytes and selects the source or reports an error. |
| list_fixtures | at_link_fixture_path, at_link_fixtures | Host lends five reads in order. K escapes bodies and assembles the array. |
| build_scroll_only_automation_seed | at_link_scroll_seed | Products owns app and path loans and consumes K's options and action. |
| SwiftHooks::select_foreground_blur, text_sources | at_link_blur, at_link_text | K selects source paths and Swift text from plan facts. Caller adopts the result. |
| SLIDER_HOOKS, REFRESH_HOOKS, switch_hooks | at_link_hook | K owns constant text and scope choice. Swift owns the append buffer. |
| OptInHosts (all fields), select_opt_in_hosts | AtOptInHosts, at_link_hosts | K chooses ordered hosts and rejects unsupported Canvas combinations. Packages and fonts retain their stores. |
| deployment_target | at_link_deployment | K uses stamp minimum and builds triple and minimum strings. |
| SwiftLinkInputs (all fields), compile_and_link | AtSwiftLinkInputs, at_swift_link | Build owns immutable handles, link owns staging, arguments, ordered child requests and refusal. |
| select_piece, link_and_finalize | at_link_piece, at_swift_link, at_link_verify | K selects archive, framework arguments and symbol checks. Ordering holds its lease through verification. Publication owns final bundle. |
| entitle_simulator_native_views | at_link_entitle | K requests account-origin entitlements. Account origin owns files and appends arguments. |
| CapturedInputs::prefix, image_prefix | at_link_prefix | K owns both immutable spellings. |

Use the frozen records from ../types.lsrk. Borrow display text as UTF-8
and native paths as bytes. A caller discards an unpublished temporary
on failure. Output writers report negative required capacity, with zero
reserved for invalid input or allocation refusal unless specified.

## Evidence boundary

The table gives the intended interface. See coverage.csv for the
subset actually supported. All rows cover subsets.
A row's line count is the whole Rust file, including remaining work.
The 937 lines of local production K exclude dependencies. Scaffolding
has 878 lines of Rust adapters and 1,501 lines of check scripts, test K
and Rust harnesses (including benchmarks, excluding vector data).
Generated ABI files remain in scratch.

The three-word path job owns step, pending token and terminal status.
Start at [0,0,0] for fixtures or [5,0,0] for settings. at_link_read
publishes a path only after a capacity check. Return job[1] and read
success to at_link_read_done. A 1 requests more, 2 authorizes decoding,
3 preserves the I/O error and 0 rejects misuse. The caller keeps the
byte loans live until decoding completes, then releases every loan.
The host still owns error display and path conversion. The seed's
product, catalogue reads and OS access remain with the host.

K owns hook text, selection from supplied facts, link directives,
staging order, refusal and symbol checks. The adapter keeps command
vectors, source partitioning, provider objects, marker and plist
construction, filesystem and child effects, and the order lease.
No thin adapter or end-to-end parity claim. The original Swift and
core providers still run in the overlay. A failed check leaves the
shipping implementation unchanged.

## Reproduction

Source the supplied lane environment. Outside the lane also supply
K_PIN, the pinned Rust toolchain, offline Cargo inputs, kmutate and
the other environment variables above. Run from this folder.

- ./check.sh build builds the standalone K library with Lean and
  replays the committed vectors on three arms and Wasm without Rust.
- ./check.sh differential adds fresh Rust vectors, projected blocks,
  the native version generator and mutation checks, writing differential.json.
  After a test-only change, python3 -B oracle/record.py records that
  result in evidence.json. It checks the production source digest,
  pins and vector counts, retaining the first run under integrated_run
  and the original unmodified suite results under rung3. ./check.sh sweep
  repeats the sampled fault check. Remove mutations.json in a disposable
  copy to force a cold sweep. The cache key covers the full tested slice,
  harness and compiler pin.
- ./check.sh runs those checks and the linked suites. It copies the
  reference under CARGO_TARGET_DIR/link-job, adds a private test caller
  to capture answers, removes it before suite execution, checks test
  file identity and restores the two production files afterward. It
  writes evidence.json and exits nonzero for the failures listed there.
  The lead excludes the PID 1 termination test. Explicit ignored tests
  are separate from the ordinary suite totals.
- ./check.sh probe builds a second K library with eight changed output
  spellings and reruns the real Rust adapter. It compares every response
  with the exact changes expected from those markers while keeping the
  ABI and generated constants unchanged. See probe.json.
- ./check.sh products follows the linked run in the same scratch tree
  after the Rust sources have been restored. It reads the four device
  products written during the linked core tests, reruns the same two
  ignored tests on stock Rust and compares the size and SHA-256 of
  bundle contents. See products.json. This is a same-path comparison.
  Rerun the linked check before repeating this command.
- ./check.sh bench records raw paired samples and a process RSS peak.
  joined.json records the separate combined.build(groups) check from
  the parent oracle, using the groups with production sources in
  GROUPS.tsv order. The private join uses the num records and decimal
  implementation directly. The shared join reuses the equivalent
  selection and Canvas declarations once.
