# Appearance fixtures

The eight assigned Rust files are integration tests. They export **no public Rust items**.
The tests and their assertions stay in Rust. The interface below maps private fixture
operations to K and identifies the other owners of the product under test.

| Rust operation | K interface | State and lifetime |
| --- | --- | --- |
| appearance fixture admission, hover, controls and route checks | at_selection_appearance_effects, at_selection_style_rows, at_appearance_observe | Selection borrows a plan. Each fixture owns its ordered readbacks until checks finish. |
| paint::violations, scope and inline comparisons | at_appearance_census, at_appearance_colour, at_appearance_observe | K checks the borrowed counts and returns failures in fixture order. The caller retains JSON and diagnostic strings. |
| Pixels, Region, capture, compare and blur | at_simulator_screenshot, at_appearance_plain, at_appearance_capture, at_appearance_corner, at_appearance_tone | Devices writes argv. K checks raw pixel loans and owns retry decisions. The host owns simulator, PNG decode and files. |
| solid_direct_corner_radius | at_appearance_radius | One fixture observes consecutive radius and curve changes. UIKit owns layers. |
| box_shadow::compile_contract | at_compile_app_from, at_swift_hooks_emit, at_selection_uses_box_transforms | Products owns the build and Swift owns the source loan. The case releases its temporary contract after compilation. |
| text_styles::style_mismatches, compare, text_styles_presented | at_appearance_style, at_appearance_reference | K owns tolerance, alignment, weight selection and failure order. Rust lends decoded fields and retains the resident session. |
| coretext_measure_parity | at_appearance_clamp, at_appearance_parity | K checks baseline and measurement totals. The fixture owns the Swift program and simulator lease. |
| video_object_fit | at_appearance_video, at_appearance_contract | K checks observer and layer requirements and computes the frame and gravity from borrowed bounds and intrinsic dimensions. Swift supplies the reference. |

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
Exact3 checkout. Use `./check.sh bench` for paired timing and memory samples.
Coverage and notes distinguish local predicates from an integrated provider.
No fixture acquires a shared simulator in this group check.
