# Swift link and product paths

Run ./check.sh in a sourced lane or set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and RUST_TREE.
Use ./check.sh bench for the paired baseline. Coverage records the
implemented subset of this interface. Shipping Rust remains the reference.

| Rust in build | K interface | State and release |
| --- | --- | --- |
| paths::catalogue_archive | at_link_catalogue_archive | Catalogue lends a successful read and target. K joins OS bytes and the requested piece. |
| source_paths, link_paths | at_link_path_args, at_link_source_paths, at_link_paths | K emits ordered arguments, caller owns the destination command. |
| fold_sdk_source | at_fold_sdk_source, at_link_environment | Host reads SDKSettings.json. K visits the borrowed bytes and selects the source or reports an error. |
| list_fixtures | at_link_fixture_path, at_link_fixture_part, at_link_fixtures | Host lends one read at a time. K escapes bodies and assembles the array. |
| build_scroll_only_automation_seed | at_link_scroll_seed | Products owns app and path loans and consumes K's options and action. |
| SwiftHooks::select_foreground_blur, text_sources | at_link_blur, at_link_text | K selects source paths and Swift text from plan facts. Caller adopts the result. |
| SLIDER_HOOKS, REFRESH_HOOKS, switch_hooks | at_link_hook | K owns constant text and scope choice. Swift owns the append buffer. |
| OptInHosts (all fields), select_opt_in_hosts | AtOptInHosts, at_link_hosts | K chooses ordered hosts and rejects unsupported Canvas combinations. Packages and fonts retain their stores. |
| deployment_target | at_link_deployment | K uses stamp minimum and builds triple and minimum strings. |
| SwiftLinkInputs (all fields), compile_and_link | AtSwiftLinkInputs, at_swift_link | Build owns immutable handles, link owns staging, arguments, ordered child requests and refusal. |
| select_piece, link_and_finalize | at_link_piece, at_swift_link, at_link_verify, at_link_arguments, at_link_sources, at_link_plist | K selects archive, framework arguments and symbol checks. Ordering holds its lease through verification. Publication owns final bundle. |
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
Counts exclude dependencies and reproducers. The production K files
live at the top level. Rust adapters, harnesses and generated bindings
are scaffolding. Generated bindings stay in scratch.

The three-word path job owns step, pending token and terminal status.
Start at [0,0,0] for fixtures or [5,0,0] for settings. at_link_read
publishes a path only after a capacity check. Return job[1] and read
success to at_link_read_done. A 1 requests more, 2 authorizes decoding,
3 preserves the I/O error and 0 rejects misuse. Each successful fixture read crosses
in UTF-8 parts of at most 65,536 bytes. K emits punctuation at the
boundaries of the body and list. The host drops the read before the
next request. The SDK reader needs a single contiguous byte loan.
K writes the path and error text using a display string from the OS.
The seed product, catalogue reads and OS calls remain external.

K owns hook text, selection from supplied facts, link directives,
staging order, refusal and symbol checks. K classifies
path components and partitions sources, merges usage and URL keys,
emits argument spans and marker names, and selects binding callbacks.
The adapter keeps provider-owned command vectors, converts handles,
performs filesystem and child effects and holds the order lease.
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
  the native generators and mutation checks, writing differential.json.
  ./check.sh sweep verifies cached hashes and sweeps changed inputs
  with a fast Wasm check before the three-arm fallback. Hashes cover
  each joined slice, vectors, test drivers and pin.
  Equivalent survivors must match an exact source digest, line,
  edit and explanation in mutation-survivors.tsv.
- ./check.sh paths runs the path replay and 4,096 generated vectors
  for each path function except the build seed. The full run uses
  a million cases each. Only the oracle links serde.
- ./check.sh focus checks the new Swift tables and payload operations
  with a reduced generator. ./check.sh controls independently selects
  each compiled Rust bypass in one test executable. The positive run
  must traverse all public entries and reproduce the vectors. Each
  bypass must still produce the same answers and fail the K return
  trace for exactly its own entry. The installed body digests guard
  against edits that keep a dead K call before returning a Rust result.
- ./check.sh runs those checks and the linked suites. It copies the
  reference under CARGO_TARGET_DIR/link-job, adds a private test caller
  to capture answers, removes it before suite execution, checks test
  file identity and restores the two production files afterward. It
  writes evidence.json. A failing suite requires an unmodified control
  with identical filters, counts and named failures. Missing summaries,
  abnormal exits, changed failure sets or changed bundles fail the check.
  Unchanged stock failures still prevent a rung 3 claim.
  The lead excludes the PID 1 termination test. Explicit ignored tests
  are separate from the ordinary suite totals.
- ./check.sh probe builds a second K library with eight changed output
  spellings and reruns the real Rust adapter. It compares every response
  with the exact changes expected from those markers while keeping the
  ABI and generated constants unchanged. See probe.json.
- ./check.sh providers follows the full check in the same scratch
  tree. It builds the lead graph, links the group through its ABI,
  compares Swift emission and captured inputs in the original link tests,
  and checks the landed core and scene catalogue functions against
  unmodified Rust. See providers.json. These checks are additional to
  the isolated adapter runs in evidence.json.
- ./check.sh products follows the linked run in the same scratch tree
  after the Rust sources have been restored. It reads the stored hashes of
  products written during the linked core tests, reruns the same two
  ignored tests on stock Rust and compares the size and SHA-256 of
  bundle contents. See products.json. This is a same-path comparison.
  The full check performs both runs in sequence.
- ./check.sh bench records raw paired samples and a process RSS peak.
  joined.json records the separate combined.build(groups) check from
  the parent oracle, using the groups with production sources in
  GROUPS.tsv order. The private join uses the num records and decimal
  implementation directly. The shared join reuses the equivalent
  selection and Canvas declarations once.

There are 1,278 local production K lines, 968 Rust adapter lines
and 2,740 lines of test and measurement code including check.sh.
These totals exclude vector data, generated files and reproducer files.
The files in repro/ are isolated host or language probes. The record
and provider probes intentionally show diagnostics. See NOTES.md.
