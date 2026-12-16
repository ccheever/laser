# Apple styled text

The five paths in coverage.csv cover the text group. Shipping Rust stays
in place. Three source rows remain partial. See [research.md](research.md)
for the experiments, their limitations and the two stock failures.

## Running the check

Use the lane environment or set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR and the pinned Rust toolchain.
Use a private target directory. The check replaces its disposable copy at
`$CARGO_TARGET_DIR/apple-unit-text/ref`. Cargo runs offline with the lockfile.
The full glyph and stress probes require a Mac with Swift and AppKit.

* `./check.sh` rebuilds and compares the oracle, replay, native bindings,
  stock and adapted suites, product probe and negative controls. It verifies
  the recorded mutation samples and writes evidence.json. A successful
  comparison may include matching failures in the two stock source tests.
* `./check.sh build` builds the six archives without reading Rust bodies.
  Set APPLE_LIBRARIES to a manifest path for the lead's link.
* `./check.sh mutate` refreshes the separate kmutate samples for each
  implementation file and checks every survivor against the ledger.
* `./check.sh bench` prints six optimized width-offer pairs and saves bench.json.

## Interface and lifetime contract

Targets include planned operations. Only coverage.csv and evidence.json
describe exercised work. The lead owns the shared types in ../types.lsrk.

| Rust surface | K target | State and publication |
| --- | --- | --- |
| StyledMeasure, PlatformStyledMeasure, StyledPlatform::measure | apple_measure, apple_text_offer, apple_text_span | A call owns the run and paragraph rows, ordered UTF-8 slab and operation 401. The foreign callback borrows them synchronously and edits the initially NaN answer. |
| Session::boot_styled, boot_styled_inputs, boot_styled_selected | apple_text_boot_styled, apple_boot_styled_inputs, apple_text_boot_styled_selected | The session consumes one measurer and registry. Only the engine owner publishes a prepared engine. |
| create_styled, styled_input_constructors!, exact_session_create_styled | apple_text_create_styled, apple_session_create_styled | The ABI consumes links even for an empty plan. The caller owns the resulting session or failed handle. |
| mac_text::for_plan, cached, Labels::measure | apple_text_for_plan, AppleBucket.candidate, window_slot, hit, commit, apple_shared_label_find and insert | Each window owns 128 buckets with eight answers each. Compare complete keys. Hits do not refresh order. Release on window drop. |
| SharedCoreTextShaper, install | apple_text_install | Session and driver share the shaper. The host retains CTFont objects and handles platform effects. |
| appkit::DrawFonts, Clone, Default, project, get | AppleFont, AppleTextFonts.font_add, font_get, font_read, font_pop | A frame retains the catalogue and lends font pointers through frame release. |
| exact_session_font_ref, exact_session_tier2_invalidate_env | apple_session_font_ref, apple_session_tier2_invalidate_env | The session lends the font, resets caches and advances its wrapping revision. |
| exact_session_tier2_benchmark, exact_tier2_benchmark_into | apple_session_tier2_benchmark, apple_tier2_benchmark_into | The session owns JSON until replacement. The second form borrows caller capacity. |
| exact_session_stress_prepare, exact_session_stress_reflow | AppleTextFlow.flow_begin, flow_step, flow_end, apple_session_stress_prepare, apple_session_stress_reflow | A window releases the prior corpus before preparation. Reflow replaces the wire loan. |

## Implemented boundaries

AppleStyled owns the UTF-8 text, generated CSS, offsets, row order, initial
metric bits, width selection, canvas paragraph and callback phase. The
publication operation reads the saved whitespace field. On a canvas
min-content request it emits a second paragraph with preformatted
whitespace and a zero clamp. The ABI copies out 18 words per
run and 28 for the paragraph into caller-lent storage. A failed append
leaves the prior spans intact. The adapter projects typed attributes and
keeps the final aligned buffers alive through the foreign call. Session
boot, typed construction, canvas and engine dispatch remain with Rust.

AppleBucket stores the full paragraph words, UTF-8 keys, answers and FIFO
order. The candidate operation compares the run with the strut, checks the
edges, atoms, height and exclusions, and constructs the hash inputs.
The host lends a RandomState hash. K selects its bucket. The host calls
StyledPlatform on a miss with no outstanding borrow of bucket storage.

AppleTextFonts owns the sorted frame catalogue and AppleTextFlow owns
paragraph rows, progress and pass selection. The host retains platform
objects and serializes frame access. K selects the stress samples, computes
layout progress, visibility, sweep widths, truncation and revision numbers
and serializes EXST and EXGL. It does not own the device benchmark, its
JSON or the session's output buffer.

The ASCII test replays raw slices and the three Swift files through K.
AppKit still generates advances. The tests run in their original languages.
The local scaffold includes 767 Rust oracle lines and 226 Rust adapter
lines. The 1,161 lines of Python include the Tier-2 installation script.
They drive generation, builds, installation and comparison.
Generated bindings, scaffolding and vendored providers earn no port credit.
