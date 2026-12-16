# Appearance fixtures

The eight assigned Rust files are integration tests. They export **no public Rust items**.
The tests and their assertions stay in Rust. The interface below maps private fixture
operations to K and identifies the other owners of the product under test.

| Rust operation | K interface | State and lifetime |
| --- | --- | --- |
| appearance fixture admission, hover, controls and route checks | at_selection_appearance_effects, at_selection_style_rows, at_appearance_observe | Selection borrows a plan. Each fixture owns its ordered readbacks until checks finish. |
| paint::violations, scope and inline comparisons | at_appearance_census, at_appearance_colour, at_appearance_observe | K checks the borrowed counts and returns failures in fixture order. The caller retains JSON and diagnostic strings. |
| Pixels, Region, capture, compare and blur | at_simulator_screenshot, at_appearance_plain, at_appearance_capture, at_appearance_corner, at_appearance_raster, at_appearance_tone, at_appearance_blur | Devices writes argv. K checks raw pixel loans, counts defects and owns retry decisions. Rust supplies crops with one pixel of context. The host owns simulator, PNG decode and files. |
| solid_direct_corner_radius | at_appearance_radius | One fixture observes consecutive radius and curve changes. UIKit owns layers. |
| box_shadow::compile_contract | at_compile_app_from, at_swift_hooks_emit, at_selection_uses_box_transforms | Products owns the build and Swift owns the source loan. The case releases its temporary contract after compilation. |
| text_styles::style_mismatches, compare, text_styles_presented | at_appearance_style, at_appearance_reference | K owns tolerance, alignment, weight selection and failure order. Rust lends decoded fields and retains the resident session. |
| coretext_measure_parity | at_appearance_clamp, at_appearance_parity | K checks baseline and measurement totals. The fixture owns the Swift program and simulator lease. |
| video_object_fit | at_appearance_video, at_appearance_contract | K checks observer and layer requirements and computes the frame and gravity from borrowed bounds and intrinsic dimensions. Swift supplies the reference. |

## Reproduce the checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR in the calling environment. For
the Rust comparisons set RUST_TREE to the pinned checkout. Cargo uses
the locked dependency graph offline. The scripts discover the installed
SDKs on macOS. AT_SDKROOT can select a compatible native linker SDK.

All generated files go under `$CARGO_TARGET_DIR/appearance`. The checked-in
evidence, vectors and benchmark are snapshots of completed runs.
The checker leaves those files unchanged.

| Command | Work and output in scratch |
| --- | --- |
| `./check.sh` | Harvest the oracle, compare committed rows, run native and Wasm checks, verify mutations, build the joined graph and compare stock and linked suites. Write evidence.json. |
| `env -u RUST_TREE ./check.sh build` | Replay from committed inputs without Rust source. Write build-evidence.json. |
| `./check.sh verify` | Run the standalone differential and write verify-evidence.json. |
| `./check.sh record` | Stage candidate vectors.jsonl and record-evidence.json for review. |
| `./check.sh bench` | Measure one million alternating Plain and blank centre samples per arm. Write benchmark.json. |

The full comparison requires the same exit status, named failures and
counts on stock and linked builds. An identical stock failure remains
visible in evidence.json and prevents a rung 3 claim. The lead excludes
a test that would signal PID 1. No test borrows a shared simulator.
The host-specific stages are named in the evidence on hosts without
Xcode. They use the committed Apple reference rows for portable replay.

The K replay compares non-NaN floating results bit for bit, including
signed zero. The current oracles have no NaN outputs. NaN inputs for
missing values and nonfinite baselines yield a mismatch or a clamped
zero, so no NaN payload is an expected value. Style text comes from Rust
JSON strings. K checks UTF-8 on arbitrary source and failure bytes.
An oversized native slice fails the generated checked u32 conversion.
The fixture owns the JSON and PNG readers, platform diagnostics,
device and file effects. No production Rust operation is assigned here.

The eight implementation files contain 277 K lines. The scaffold has
367 Rust oracle lines, 142 K test lines, 672 Python lines for extraction,
replay and measurement and 15 shell lines. Another 234 Python lines in
integrate.py and adapter_controls.py drive the lead's selection adapter
and controls. Its build script has six Rust lines and its adapter directory
has 1,602 Rust lines. The totals exclude generated bindings and scratch
programs.
