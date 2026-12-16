# Apple build distribution

The build owns the job, byte storage, root paths, optional values and
published argument and source lists. Pass option bits separately from byte
loans so an empty file differs from an absent one. K borrows inputs until
the pending operation completes. Each writer owns its exclusive destination
until it returns a length. A negative required length publishes nothing.
The host performs the selected file or child operation once and returns
the original result. A later error does not undo completed file writes.

## Interface and ownership

| Rust item | K counterpart | Owner and result |
| --- | --- | --- |
| auth::C_HEADER, START | at_auth_header, at_auth_start | K owns immutable header and linker root bytes. |
| auth::prepare | at_auth_prepare | Contract owns Manifest::auth. K chooses the callback, header and host source after that lookup. |
| auth::hooks | at_auth_hooks | K owns the template, escaped literal and substitution. Build adopts Swift bytes. |
| auth::link | at_auth_link | K selects the archive, framework and ordered linker roots. Build retains argv. |
| delivery::C_HEADER | at_delivery_header | K owns the immutable declarations. |
| delivery::prepare | at_delivery_prepare | K selects file checks, errors, header and host, and serializes validated fields. Delivery owns signed bootstrap validation with a wall clock. |
| delivery::hooks | at_delivery_hooks | K returns the shared None, View, Origin or Account tag. |
| delivery::stage_bundle_assets | at_delivery_stage_bundle_assets | K sequences metadata, plan, launch rows and carrier copy. Loader owns launch encoding. |
| delivery::write_bundle | at_delivery_write_bundle | K requests the carrier read and selects the launch plan or origin envelope. |
| delivery::record | at_delivery_record | K owns SHA-256, replacement, sorted asset map, JSON and metadata write order. |
| delivery::link | at_delivery_link | K chooses whether to append an archive. |
| delivery::target_archive | at_delivery_target_archive | K selects the delivery unit for the supplied target. |
| delivery::build_archive | at_delivery_build_archive | K selects the target directory, package, library, arguments and artifact. Catalogue owns device wrapper and command execution. |

## Checking the port

Run `./check.sh` in the sourced port environment. Set `RUST_TREE` to the
pinned Exact3 source tree outside the lane layout. The check expects
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `K_PIN`, `EXACT3_PIN`,
`CARGO_TARGET_DIR`, pinned Rust and a populated offline Cargo cache.
It uses Python 3, Git, Cargo, Node and the Apple SDK. The scratch path
for the macOS socket tests must fit SUN_LEN. Set `DIST_SHORT_TMP` to
a short writable scratch directory if needed.

* `./check.sh build` builds the standalone native distribution library and
  ABI with Lean, without reading the Rust tree.
* `./check.sh` regenerates and compares the Rust vectors, runs Laser's
  optimized, forced-check sanitizer and Pilot tests, checks the Wasm
  exports in Node and uses the lead join for the two map cases. It
  verifies the mutation ledger against the exact source, fixed tests,
  compiler pin and vectors and reseeds follow-up changes. It then runs
  stock and integrated suites and the per-entry controls.
* `./check.sh --sweep` also refreshes the sampled mutation ledgers.
  `./check.sh --record` replaces the fixed vectors from the Rust oracle.
* `./check.sh bench` measures the in-memory three-asset writer with nine
  alternating Rust and K sample pairs of 1,000 calls, Rust noise pairs
  and separate peak RSS probes. See benchmark.json for the raw data.

## Host boundaries and limits

The build holds file handles, buffers, paths and result lists. The job
prefix follows the shared AtJob and AtRequest layouts. Use 20 zeroed
u64 cells with the caller's generation and remaining credit. Supply
eight AtCompletion words to at_distribution_step. A mismatched identity
leaves the pending request intact. The job consumes valid completions
once and releases borrowed data at completion or cancellation. A caller
that gets a negative capacity answer retries the writer before issuing
the corresponding file operation. Byte loans and outputs fit u32.

The overlay keeps the original test modules and integration files.
Rust still supplies Manifest::auth, typed signed bootstrap verification,
Plan decoding and launch-set derivation, guard and route resolution,
catalogue wrapping, actual I/O and the external account-origin START
constant. The separate Loader K library chooses the rows and encodes
EXLS. The original Rust bodies of the eleven assigned functions are
installed only for the control or an explicit negative test. The
private archive oracle uses a captured command response.

The suite compares failing test names with the stock control and records
both results in evidence.json. It runs the library, binary, both assigned
integration targets and the default exact-macos suite. The Swift budget
failure blocks rung 3. The ignored simulator builds, HTTP server and
on-device journeys have no offline substitute. Both Rust test files
therefore stay at rung 0. See coverage.csv and research.md for details.

## Size of scaffolding

The three forwarding and provider modules contain 505 Rust lines.
The adapter installation, probes and integration runner add 315 lines.
The remaining oracle, K test helpers, paired driver and check script
contain 1,241 lines. These physical counts exclude fixed data, dependency
sources, manifests, locks and compiler output. No scaffolding counts
toward the 500 source lines assigned to this group.
