# Navigation test interface

This group has 18 test files and no exported library items. The table
includes test modules' public and parent-visible helpers. Rust retains the
test cases, assertions and fixture files. A target without evidence in
coverage.csv is an interface proposal only.

| Rust | K target | Lifetime and publication |
|---|---|---|
| applier_helpers::extract_applier_animation_helpers | at_navigation_animation | K finds both markers and constructs the import and body in one borrowed output. |
| extract_applier_departing_methods | at_navigation_departing | Same contract, including the SessionView extension. |
| extract_scene_content | at_navigation_scene | Same contract, including the bindLinkDestination declaration. |
| modal_sheet_bounds::ModalBoundsSim, acquire, delete, Drop | at_navigation_probe | One job retains the pinned lease or ephemeral ID through release. The host performs simctl operations. |
| run_probe_record | at_navigation_probe, at_simulator_launch | The job borrows the product, retires the PID before publishing observations and releases on error. |
| paint_capture::walk | at_navigation_capture | A checkpoint holds its deadline and permit until the screen settles or fails. The host captures and decodes the screenshot. |
| paint_capture::rgb, near | at_navigation_rgb, at_navigation_near | K checks each component and the inclusive tolerance. |
| root_paint_is_ready, read_presented_pixels | at_navigation_label | K borrows decoded pixels for one label and returns its background and ink. Rust retains the label set and JSON. |
| Screenshot, open, at_point, pixel | at_navigation_pixel | The host owns PNG decoding and storage. K borrows RGB or RGBA rows and checks coordinates. |
| painted_backing::samples, near, appearance | at_navigation_pixel, at_navigation_near, at_simulator_launch | Sample order belongs to the caller. Appearance changes require a device. |
| wake_pair::check_wake_pair | at_navigation_wake | K reports failures in declaration order. Rust formats messages. |

The other cases are private. For navigation_phase K will own fixture
splicing, retained tab selection and work limits. For inset_work it will
own counter progress. Window policy belongs to at_owner_policy, product
creation to at_build_app_from or at_build_resident_from and device command
rendering to at_simulator_launch. A command alone cannot witness a
presented frame. See NOTES.md for dependency availability.

Run ./check.sh in a sourced lane environment with RUST_TREE pointing at
the pinned reference. The named benchmark is repeated colour comparison
on identical RGB pairs, timing alternating optimized loops with checksum
validation. Record every sample and memory use. No speed threshold.
