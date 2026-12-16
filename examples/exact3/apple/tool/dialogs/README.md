# Dialog test inputs

The three source files are Rust integration tests. The Rust cases remain
the oracle. The host owns the temporary directory, compiler processes,
application bundles, simulator lease and observed UIKit results. The K
caller borrows paths, options and source spans for one request and owns
the operation order and published command bytes. The reader may only
consume a returned prefix after success.

| Original test | Inputs and provider boundary |
| --- | --- |
| dialog_accessibility_follows_uikit_presentation | Three contracts, development and production products, XCTest build and execution, application installs and accessibility witnesses. Admission belongs to at_check_ios_plan. |
| dialog_alert_skips_popover_and_action_sheet_uses_safe_anchor_with_w1_seed | Production Swift, the anchor harness, two changed sources and three simulator spawn requests. |
| modal_and_dialog_animation_races_retention_and_back_guards | Control and changed Swift sources, product identifiers, per-case launch arguments, report and stderr paths. at_simulator_launch supplies the shared launch prefix and identifiers. |

A command comparison can show which app and case would be run. It cannot
establish how UIKit rendered the app or how a screen reader observed it.
The coverage file keeps that distinction explicit.

## Replay

Run `./check.sh` in this directory with the lane environment loaded.
The full run rebuilds the Rust input recorders. On macOS it also passes
the K compiler requests through generated bindings to a serial Swift
driver with a private module cache. `./check.sh build` uses the recorded
inputs and requires no Rust source tree. Neither mode signs an app,
acquires a simulator or launches XCTest.

The modal and anchor recorder retains the Swift source constructors,
including the edits each negative case depends on. SDK, repository,
bundle and device names are loans. The byte comparisons use stable
names for those loans. The host resolves SDK and checkout paths before
compilation. It adds a single-job limit and a module cache path. The
captured eight-job XCTest request is never executed.

The accessibility recorder uses the stock test's product loop,
destination and XCTest arguments and the simulator install helper. It
compiles the three contracts for each development setting. The admission
provider reads the original plan rows and observed provider completions.
The K cursor publishes the six product requests, the build, the six
installs and the test action in order. Only successful completions
advance it. The same slot identifies a product and its later install.

The Rust assertions on actual UIKit reports remain in the original
tests. A successful compile cannot establish whether a screen reader
could reach a background view, a popover used the safe anchor or a
transition completed in the right order.
