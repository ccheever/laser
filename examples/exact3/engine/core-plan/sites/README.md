# Static sites in exact-core-plan

The sites group owns the four files below. The table defines the target
interface. See coverage.csv for what is implemented and evidence.json for
the last check. Public names in the K column have the prefix `cp_`.

| Rust module and item | K name after cp_ | State and lifetime |
|---|---|---|
| sites::clock_minutes | clock_minutes | Borrow canonical text, return minutes or 0xffffffff |
| sites::ancestor_nodes | ancestor_nodes | K owns traversal, visited sets, stack and ordered output in a temporary loan |
| sites::Site | CpSite (shared type, no function prefix) | Site builder initializes declaration, node_type, control, root, clips, placeholder_colour, press and content_sizing. Session retains published rows and colour pairs |
| Site::section_header | site_section_header | Reads enclosing list and section facts |
| Site::with_styles | site_with_styles | Stages a site with synchronous clip and style completions |
| Site::control | site_control | Returns a borrowed plan string id |
| sites::button_box | button_box | Reads last href writer |
| sites::needs_clips | needs_clips | Reads node type and bindings |
| sites::bound_overflow | bound_overflow | Reads literal scan result and horizontal axis |
| sites::bound_overflows | bound_overflows | K builds a binding bitmap and list flag for admission |
| tags::needs_conditional_descriptions | needs_conditional_descriptions | Reads the region forest and literal tag facts |
| visibility::selected | visibility_selected | Borrows census keys |
| visibility::declaration | visibility_declaration | Borrows binding kind and id |
| visibility::at | visibility_at | Reads node binding span |
| visibility::carried | visibility_carried | Checks the binding and independent label together |
| visibility::hidden_label | hidden_label | Walks parents and regions, borrows handler and expression facts |
| panels::native_bar | native_bar | Reads every binding including unreferenced rows |
| panels::tabs | tabs | Reads route flags |

The plan owner keeps the decoded tables and strings live during each
call. K owns all site decisions. No borrowed view escapes. Scratch may
be dropped on refusal or trap. Only a successful result can enter the
session. The caller implements other groups' links and core turn effects.
The oracle and compatibility adapter are scaffolding.

The named baseline is parsing mixed canonical and invalid clock text.
Compare checksums on alternating optimized Rust and K runs, reporting
raw elapsed ns and memory. No shipping decision follows from this sample.

Set RUST_TREE to the Exact3 checkout in the port environment and run
`./check.sh`. Use `./check.sh bench` for the clock baseline.
