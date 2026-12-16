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
to consume its release dependencies. No outstanding compiler defect.

## Integration limits

The core adapter still projects state between K calls, chooses path
rooting and drives the two observed builds. Catalogue command setup,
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
