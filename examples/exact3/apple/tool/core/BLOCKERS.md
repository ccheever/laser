# Apple tool core

## Pinned Rust failures

Both overlays reproduce failures in the unmodified pinned checkout.
Run the commands from the scratch Rust copy with lane-env.sh sourced.
The failure excerpts for both sides are retained in evidence.json.

* `cargo test --offline --locked -p exact-apple-tool --test compile_products`
  fails at compile_products.rs:78 in
  `caltrain_release_names_the_missing_app_source_carrier`.
  The oracle requires “Build a plan without app sources until a device
  carrier is available.” The producer says “Bundle app.ibc beside
  app.contract or build without app sources.” The first unwrap aborts
  before the second product and negative controls.
* `cargo test --offline --locked -p exact-apple-tool --lib a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`
  fails at ratchets_tests.rs:119 with “Swift has 23066 lines, ceiling
  23000; reduce its source”. The ledger and Swift sources are outside
  the assignment.
* The library run excludes
  `terminating_an_exited_process_is_done_and_a_refused_signal_is_not`
  on both sides. Its refused-signal check targets PID 1. The lane
  allows signalling only processes we started.

## Friction

An edited record field accepts a bound scalar. I bound the absent link
handle to `let absent: u32=0xffffffff` before assigning it to the row.
Writing the hex literal directly produced “bind the new field value”.
A zero-length FixedArray is rejected and a read-only take(0) cannot be
lent as an edit slice. I exercised that empty slice through the native
Rust binding, including a mutant that removes the guard.

The writer needs an explicit unit result on every helper. I wrote
`fn append(edit w: AtCoreWriter) -> unit:` where I first tried
`fn append(edit w: AtCoreWriter):`. The latter gives
`expected a function name and return type`. This is resolved.

I wanted to export the job and the archive plan as typed records. The
shared records import cleanly inside K. The generated Rust ABI needs
scalars and slices. I used `edit job: Slice[u32]` for four job cells
and a bit mask for the plan's switches, then constructed the shared
records inside K. The adapter supplies the text slices separately.
The job checks the mode, previous request and cell count. This keeps
the generated binding portable, at the cost of testing both layouts.

The default SDK's linker stubs did not work with the pinned native
K linker. Selecting the installed CLT macOS 26 SDK only for K builds
resolved this. Cargo and Swift use the active Xcode SDK. The standalone
Rust stream comparison also needs the workspace's abort and LTO flags
to consume its release dependencies.

## Integration limits

### Input width in core_product.rs

A segmented byte reader over borrowed chunks is missing. This holds
back the 16 lines of artifact_archive (995–1010) for an individual Cargo
JSON line larger than u32::MAX. The row covers 1,014 lines and stays
partial. The generated binding converts a slice length to u32 before
entry. The snapshot parser indexes the same single slice. Run
`"$LASER" check repro/chunks.lsrk` to see LSR0102, “slice requires a
scalar element type”. I wanted a borrowed slice of byte slices with
u64 logical offsets. A resumable JSON reader would also work. The
reproducer tests the type limitation without allocating 4 GiB. The
current adapter also needs each input and individual output frame to
fit the binding. No claim of parity above that width is made.

### Provider boundary

K now owns the selection word, package names, path rooting, option
overrides and product continuation. Rust passes the public plan fields,
package and emitter handles, the three fields directly accessed by
build.rs, filesystem calls and Command values. Catalogue command setup,
links, native packages, stamps, scene and Swift emission borrow provider
implementations. The group may not change their source or the shared
layouts. The combined graph exercises the published selection, catalogue
target and package queries. Other calls still need the live providers.
The allocated-turn oracle needs the native Rust test allocator. Its
results are not a cross-target differential of allocation.

One diagnostic rerun used the same Cargo target for two different
scratch trees. After its 128 active tests passed the exact-macos
rustdoc invocation failed with `error[E0463]: can't find crate for
exact_apple_tool` at host/macos/src/admit.rs:7. Serializing the two
builds produced exit 0 across all 14 suites including rustdoc. The
default driver runs them sequentially.

## SDK-only cases

The explicit linked `cargo test --offline --locked -p exact-apple-tool
--test compile_products -- --test-threads=1 --ignored` ran 55 cases.
48 passed. A second run selected the other seven cases on stock Rust.
All seven failed with the same compiler errors. The two groups are
listed below.

* Caltrain development type-check and both Canvas clock cases stop
  in exact-apple-inputs at apple/inputs/captured.rs:728. The diagnostic
  is `error[E0308]: mismatched types`, expected
  `CoreDrawing<true, true, true, u32::MAX>`, found
  `CoreEngine<true, true, true, u32::MAX>`.
* The four device/simulator and release/development reference builds
  fail compiling Swift. App.swift:97 and :101 report that SessionView
  has no member `exportWindowRestorationActivity` or
  `syncWindowAuthFence`. App.swift:105 also rejects the contains call.

## Resolved simulator linkage

A first run of `auto_promoted_tier2_builds_without_stress_lab`
failed with “ld: building for 'iOS-simulator', but linking in object
file … built for 'macOS'”. The counted-loader adapter had pulled its
host archive into the simulator's static library. The SDK checker now
restores just the original loader for the SDK phase, retaining the
K tool adapter. The test built and inspected the linked simulator
executable successfully. The initial failure and retry are recorded
in the evidence. The loader remains linked for its own native tests.
