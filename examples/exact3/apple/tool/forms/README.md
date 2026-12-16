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
