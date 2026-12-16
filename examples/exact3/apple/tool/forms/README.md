# Navigation and form inputs

Forms owns test inputs from eight Rust files. The tests and their host
assertions stay in Rust. K borrows source spans, product names, device
identifiers and trace bytes. A host keeps filesystem handles and the
opaque product slots. Only a completed request publishes bytes to the
host, and a failed completion stops its sequence.

| Rust cases or helper | K boundary | Host boundary |
| --- | --- | --- |
| native_bar_identifiers.rs | at_forms_bar_swift and at_forms_bar_product select Swift inputs, compiler flags and product profiles | Compile staged sources and retain each changed source before its path is reused |
| navigation_forms/observer.rs | at_forms_observe and at_simulator_install order the paired XCTest and installation commands | Copy the project and run the requested process |
| navigation_forms/journey.rs | at_forms_journey selects the frame helper, profiles and reply process | Keep handles and collect process status |
| navigation_forms/products.rs | at_forms_product emits publication and fixture requests | Loan product paths and supply the compiler |
| navigation_forms/commands.rs | at_forms_profile selects ordered command, guard and retirement inputs | Supply observations from the owned device |
| navigation/field_turn.rs, field_lifetime.rs and secure_completions.rs | at_forms_walk and at_simulator_tree order edit inputs, checkpoint names and refusals | Load observed editor and UI state |

The table is the intended interface. See coverage.csv for verified work.
A compiled input gives no evidence about a running UIKit application.

## Running the checks

Run `./check.sh` with the lane environment. It refreshes the four
groups of inputs in scratch and verifies them against the saved bytes.
On macOS the command compiles 17 Swift programs and runs the two
original Rust tests that need no device. `./check.sh build` runs the
recorded inputs without the Rust source tree. Both modes test the K
archive, the three native modes and Wasm, then validate or refresh
the per-file fault records.

The field recorder extracts the input loops at the pinned line ranges,
including the three extra helpers called by the rotation case. It retains
257 walks with 2,582 steps. Each has a checkpoint for its initial state
and one for each step. The final checkpoint has no numeric suffix.
K serializes the ordered string pairs and emits the command arguments
and checkpoint paths. The host lends a capture stamp and a product slot.
The Rust traversal continues to collect later inputs after each request.
This exercises no UI assertions, visual checks, network listener or
live product publication.

For the 11 compiled plans the selection provider runs its own native,
reports, required-input and hints predicates. The extractor checks that
every input lacks a foreground blur or an active press cue before using
false for those two predicate inputs. All derive lists are empty.
The oracle includes 947 Python lines and 261 Rust lines. The shell
launcher adds nine lines. These are excluded from coverage.
