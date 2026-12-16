# Accessibility and alerts

The six assigned Rust integration-test files export no public Rust items.
They remain the oracle. The table maps the private cases to their planned
K boundaries. A row here is an interface reservation. See coverage.csv
for checks actually reached.

| Rust cases and helpers | K entry | Lifetime |
| --- | --- | --- |
| accessibility.rs, socket_path and resident socket naming | at_access_socket | K formats the name into an exclusive window. The caller supplies the PID and fixture, adopts the prefix only on success and owns the temporary directory and stream. |
| Product screen, linked state reader, mixed images and hidden row | at_check_ios_plan, at_build_app_from, at_simulator_tree | Admission owns ordered refusals. The build retains the plan and bundle. Each launch owns a fresh report through comparison. |
| Reused accessibility and nested inline modals | at_simulator_launch | The fixture retains the compiled Swift probe until device teardown. |
| duplicate.rs, tagged buttons and nested containers | at_check_ios_plan, at_build_app_from | The fixture owns each authored variant and lends it through publication. XCTest owns its observations. |
| AutomationList and container seeds | at_access_visits | K selects the first visit report and resolves duplicate keys. The fixture owns probe output and expected IDs. |
| status.rs, inert gate reads and authored inert scene | at_access_inert, at_check_ios_plan | A case lends scene rows and plan bytes. K tracks ancestry and visit credit. The engine owns successive revisions. |
| Status device panic cleanup | at_simulator_start, devices lifecycle | The job retains the fake child and device identity through cleanup. Rust owns unwinding. |
| Status announcements and receipt laws | at_check_ios_plan, at_access_posts, at_access_work | A fixture owns ordered rows. K owns phase, first failure, cold and ordinary work totals per call. |
| alerts.rs and action_duplicates.rs, native selection and Swift matrix | at_selection_alerts, at_selection_test_identifiers, at_access_seed | K borrows binding and code rows and stages the unique Swift replacement. Swift owns type checking. |
| Native comparison, resident CLI, stacked retirement and action buttons | at_check_ios_plan, at_simulator_tree, at_simulator_launch | One case owns its products, lease and ordered observations. The CLI and Apple frameworks own external actions. |
| test_identifiers.rs, outside reader | at_check_ios_plan, at_selection_test_identifiers, at_build_app_from | The case retains both sources and each publication until the external reader finishes. |

Use the lead's writer order and the unchanged sibling types. No shared
layout changes. Unavailable publications and observations cannot be inferred
from an admitted plan. A trap discards the private result.
