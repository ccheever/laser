# Navigation input coverage

Navigation owns the 18 files in coverage.csv. Rust retains each test
and its original assertions. K borrows the ordered inputs and publishes
requests into caller-owned output buffers. No bytes from a refused
request can be launched or written. The host lends product handles and
fixture data and owns the device and file descriptors.

| Test or helper | Planned K boundary | Input owner |
| --- | --- | --- |
| applier_helpers.rs | at_navigation_extract | K selects the animation, departure and scene spans of a borrowed Swift file |
| modal_sheet_bounds.rs | at_navigation_sheet | K chooses source, compiler, orientation and observation requests for each sheet variant |
| navigation.rs | at_navigation_probe and the selection provider | K chooses the controller and route commands and interprets borrowed plan columns |
| late_scroll.rs and inset_work.rs | at_navigation_stage and at_navigation_insets | K binds fixture origins and orders the read and cleanup requests |
| navigation_phase.rs | at_navigation_phase and at_forms_walk | K orders cold URLs, actions and checkpoints |
| dismissal.rs and viewport_work.rs | at_navigation_phase | The host supplies a publication handle and K identifies each step |
| paint_capture.rs | at_navigation_capture | K chooses report names and sample coordinates |
| painted_repairs.rs and the seven painted_* modules | at_navigation_paint | K emits the input and capture schedules for the ordered layouts |
| wake_pair.rs | at_navigation_wakes | K compares the revisions, labels and wake counter observations |
| tab_observation.rs | at_navigation_tab | K sequences resident wire messages and retains a borrowed reply capability |

The table describes planned work. Refer to coverage.csv for actual results.

## Swift extraction benchmark

Run `./check.sh bench` with RUST_TREE set. Compare all three pinned
Swift spans in sequence, 100 sequences per timed sample. Both paths
produce an owned byte vector and release it during the timed call.
The K caller lends fresh output sized from the exact preflight result
and removes its trailing separator. This gives K a size advantage.
Both paths check the same bytes before measurement. Record 21 alternating
pairs, an additional Rust control, elapsed nanoseconds, allocation requests
and requested bytes. Use median paired change as a descriptive baseline
only. This omits the compiler and UI and establishes no shipping parity.
