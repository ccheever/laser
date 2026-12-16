# Navigation test interface

The group owns 18 Rust test files and no exported library items. The
tests, assertions and fixture files stay in Rust. Only applier_helpers.rs
has every original input replayed. The other rows in coverage.csv list
the behavior exercised so far and the missing observation for each file.

| Public or parent-visible Rust item | K entry | Ownership and remaining work |
|---|---|---|
| applier_helpers::extract_applier_animation_helpers | at_navigation_animation | K finds both delimiters and writes the import and body into a caller loan. |
| extract_applier_departing_methods | at_navigation_departing | K retains the method start and constructs the SessionView extension. |
| extract_scene_content | at_navigation_scene | K retains the class start and adds the bindLinkDestination declaration. |
| modal_sheet_bounds::ModalBoundsSim, acquire, delete, Drop | at_navigation_probe (proposed) | Rust retains the lease or ephemeral ID through release, including cleanup on error. |
| run_probe_record | at_navigation_launch, at_simulator_launch | K renders argument bytes. Rust still owns the child, polling, retirement and device cleanup. |
| paint_capture::walk | at_navigation_capture | K selects retry, permit, settlement or timeout from four observations. Rust retains the clock, permit file, capture count and frame. |
| paint_capture::rgb, near | at_navigation_rgb, at_navigation_near | K checks each component and the inclusive tolerance. Rust parses JSON. |
| root_paint_is_ready, read_presented_pixels | at_navigation_label, at_navigation_near | K computes the background and visible ink for a clipped rectangle. Rust retains label matching, readiness and JSON publication. |
| Screenshot, open, at_point, pixel | at_navigation_pixel | Rust decodes PNG, converts coordinates and owns storage. K checks bounds and borrows RGB or RGBA rows for one call. |
| painted_backing::samples, near, appearance | at_navigation_pixel, at_navigation_near | Rust controls sample order, coordinate conversion and device appearance. |
| wake_pair::check_wake_pair | at_navigation_wake | K emits ordered failure bits. Rust supplies label visibility, parses counters and formats messages. |

The five files in order contain 187 lines of K. Private cases also use
at_navigation_attributes for UTF-8 splicing, at_navigation_work for four
cost limits, at_navigation_deltas for monotone counters and
at_navigation_margins for seven points. K preflights the Swift and
attribute output loans. Swift returns the byte length or -1 for a missing
start, -2 for a missing end, -3 for invalid text or -4 for short storage.
An invalid launch returns 0xffffffff and the caller discards the private
argument buffer. No loan escapes a call.

The test join uses the frozen AtOwnerPolicy declaration, a local policy
trial, the selection and devices providers, base snapshot 007 and the
vendored route implementation. Rust supplies compiled plan tables and
the header search and element scroll queries. The K router owns tab and
stack state for a trace. Product creation, simulator actions, resident
traffic and frame observations remain outside this replay. See NOTES.md.

## Verification

Run from this directory after sourcing the lane environment. RUST_TREE
defaults to the lane's rust directory. Other checkouts provide RUST_TREE,
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN and the pinned Rust toolchain. Use a dedicated scratch target.
The checker stages a disposable reference tree there for Cargo and
never installs the adapter in RUST_TREE.

* `./check.sh` harvests the Rust answers, compares committed vectors,
  verifies the mutation receipts, builds with Lean, runs all three K arms
  and Wasm, seeds live faults, runs integration and checks the lead join.
  It writes evidence.json and integration.json.
* `./check.sh replay` uses committed inputs for the three K arms without
  opening Rust sources.
* `./check.sh survey` regenerates the five 40-fault kmutate samples.
  Review survivors in mutation-survivors.tsv before the default check.
* `./check.sh integration` runs the three assigned test binaries and
  exact-macos stock and linked, then restores each of the five Rust
  selection bodies individually as a control. No ignored case is enabled.
* `./check.sh bench` times nine alternating pairs of optimized RGB
  comparisons, checks the result of every loop and writes raw samples
  and shared process memory to oracle/baseline.json.

Scaffolding totals 1,284 lines excluding data, borrowed providers and
generated files. That includes 119 adapter lines, 190 K test and
stand-in lines, 8 shell lines and 967 lines of Rust, Python and JS for
the oracle, checker and benchmark. None count as ported Rust.
