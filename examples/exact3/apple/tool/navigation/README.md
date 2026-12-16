# Navigation input coverage

Rust retains the original tests and assertions for the 18 paths in
[coverage.csv](coverage.csv). K reads borrowed columns, byte slices
and scalar handles, then emits NUL-terminated request words. The caller
publishes only the reported prefix on success and releases the buffer.
The refusal value 0xffffffff discards the entire unpublished buffer.
The host owns the actual device, compiler processes, file descriptors
and decoded pixels. Recorded paths are relative to the test workspace.

| Test or helper | K boundary | Decision |
| --- | --- | --- |
| applier_helpers.rs | at_navigation_extract | Locate Swift animation, departure and scene spans |
| modal_sheet_bounds.rs | at_navigation_sheet, at_navigation_sheet_run | Choose compiler, signing and observation requests |
| navigation.rs | at_navigation_controller, at_navigation_tabs, at_navigation_header, selection and bytecode providers | Choose controller and tab launches, count bindings, inspect held press plans and seed the first header |
| late_scroll.rs | at_navigation_scroll, at_navigation_stage, at_navigation_reply_step, at_navigation_fixture, at_navigation_route | Bind the origin, order replies, release acquired directories and construct route mutations |
| inset_work.rs | at_navigation_insets | Select the route and launch scenario |
| navigation_phase.rs | at_navigation_phase, at_navigation_frame, at_navigation_shards, forms providers | Order cold URLs, actions, captures and checkpoints, filter excluded names |
| dismissal.rs and viewport_work.rs | at_navigation_phase | Choose requests for each borrowed publication handle |
| paint_capture.rs | at_navigation_capture, at_navigation_near, at_navigation_sample | Interpret capture order, permit, timeout, background and ink |
| Eight painted modules | at_navigation_phase and selection providers | Emit the walk and capture requests and check painted scroll appearance |
| wake_pair.rs | at_navigation_wakes | Compare revisions, labels and wake counter observations |
| tab_observation.rs | at_navigation_tab | Sequence resident messages using a borrowed engine capability |

## Reproduction

Run from this directory with the lane environment loaded. Use a dedicated
AT_WORK directory for scratch builds. The default run recreates a private
Rust workspace and compares its results with retained inputs. The
integration command replaces that disposable workspace.

* `./check.sh` runs the stock navigation, navigation_phase and
  tab_observation targets, regenerates the projections and checks
  [evidence.json](evidence.json) by running the K suites. Each mutation
  ledger is reusable only with matching source, tests, tools and providers.
* `./check.sh build` replays the recorded inputs without a Rust source tree.
  The compiler and Rust ABI client still use the installed toolchains.
  The receipt is written to AT_WORK/navigation-build.json.
* `./check.sh integrate` expects AT_TARGETS to point to the output of
  the parent directory's `./check.sh targets`. It verifies the graph digest,
  reruns the size ratchet on stock and linked builds, and runs all three
  unchanged navigation targets and the exact-macos library against the
  existing selection and hook adapters. The two size failures keep this
  command red. [The receipt](oracle/linked-navigation.json) includes their output.
* `./check.sh libraries` uses the same graph and also installs the catalogue
  store adapter. It runs the stock and linked Apple tool libraries with the
  signal test excluded. That test targets PID 1 and a second unowned PID.
  It saves the results, selection audit and tool diagnostics in
  AT_WORK/linked-libraries.json even when a test fails.
* `./check.sh bench` runs the paired extraction measurement below.

The harness uses Rust test slices to construct inputs, project plan
columns and record file operations. Rust still compiles Contract, supplies
the hostless engine and decodes test PNGs. Python assembles the tests,
maps cases to input slots and compares bytes and counts. Navigation adds
539 lines of Rust scaffolding and 1,476 lines of Python. It uses the
existing joined adapter and generated ABI bindings. None of those lines
count as ported Rust.

Of 18 rows, 16 have replayed inputs. The two partial rows are
navigation.rs and paint_capture.rs. Four supplied reference heights
exercise adjacent 1/64-point edits on the pinned source. No measured
UIKit height was available. The paint suite uses generated RGB and
RGBA images and a logical clock. It covers signed 1/64-point frames
and integer scales 1 to 4. The host supplies label selection and
readiness. No real screen, runtime scaling, lease or socket outcome was
observed. The shortened inspector schedule is a derived control.
The Swift recorder checks distinct source hashes and compiler requests
using an SDK token. It does not compile or sign an app.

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
