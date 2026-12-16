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

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
Exact3 checkout. Use `./check.sh bench` for paired timing and memory samples.
Coverage and notes distinguish local predicates from an integrated provider.
No fixture acquires a shared simulator in this group check.

## Reproduction and scope

The default command regenerates the oracle in a disposable tree, checks
the committed rows, runs all three native arms and Wasm, verifies mutation
records, builds the current joined graph and compares stock and linked
Rust runs. On macOS it uses Xcode and the arm64 iOS simulator SDK, including
the offline simulator catalogue prebuild. The check records failing Rust
suites in evidence.json and exits unsuccessfully when they fail. The
simulator tests remain gated on a device lease. One unrelated library
test would signal PID 1, so both runs exclude it.

Use `./check.sh build` to compile and run the committed cases without
the Rust tree. Use `./check.sh verify` for the standalone differential
and `./check.sh record` to regenerate vectors and standalone evidence.
The latter replaces the evidence file. A full run also records integration.
Mutation logs in oracle are reused for unchanged inputs as directed by
the compiler notes. Each records the command, digest and bounded sample.
The Plain centre workload in `./check.sh bench` writes benchmark.json.

The group has 276 lines of K in eight implementation files. Scaffolding
is separate. There are 305 Rust oracle lines, 138 K test lines, 601 Python
lines for extraction, replay and measurement, and 14 shell lines. The
206 Python lines in integrate.py and adapter_controls.py drive the
adapter and negative controls. The lead supplies install_selection, the
six-line build script and the selection adapter directory (1,602 Rust
lines across its files). Generated bindings and generated scratch
programs are excluded. There is no new Rust product body in this group.
