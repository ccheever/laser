# Forma conversion

Interface contract for the binary modules at the Exact3 pin in [PLAN.md](../PLAN.md).
This is the target interface. See [coverage.csv](coverage.csv) for implemented subsets.
A writer borrows input synchronously and owns its cursor through publication.
The caller supplies disjoint initialized loans and releases them after consuming
the successful prefix. A negative i64 publishes nothing (-1 short, -2 malformed,
-3 overflow). Paths are OS bytes. Token and JSON text is UTF-8. A command owns
argument and request order, cleanup, cancellation and final status. The host
executes file requests, holds handles and returns completions. Forma owns the
design, evaluator, vocabulary and import results for the duration of a call.

| Rust module and item | K entry | State owned in this group |
|---|---|---|
| forma_export::run | cli_forma_export_run | options and baseline before output |
| forma_export::export | cli_export | check then DTCG dispatch |
| forma_export::baselines | cli_baselines | adjacent directory path |
| forma_export::keep | cli_keep | validation, replacement sequence and eviction |
| forma_export::kept | cli_kept | newest first order and read budget |
| forma_gen::camel | cli_camel | word boundaries and case expansion |
| forma_gen::screaming | cli_screaming | word and intra-word breaks |
| forma_gen::typescript | cli_forma_gen_typescript | ordered unions, tuples and properties |
| forma_gen::css | cli_css | selectors and custom properties |
| forma_gen::rust | cli_forma_gen_rust | imports and constants |
| forma_gen::swift | cli_swift | member names and keyword escapes |
| forma_gen::kotlin | cli_kotlin | objects and constants |
| forma_gen::admitted | cli_admitted | invalid bindings and collision order |
| forma_gen::run | cli_forma_gen_run | options, app selection and changed files |
| forma_import::marks_only (crate) | cli_forma_marks_only | eligibility for shared planning |
| forma_import::plan_alone | cli_plan_alone | isolated request and reply |
| forma_import::run | cli_forma_import_run | file discovery and import options |
| forma_import::plan | cli_plan | request, baseline and diagnostic selection |
| forma_import::op_json | cli_op_json | operation fields and wire encoding |
| forma_import_css::run | cli_forma_import_css_run | cascade, markers, retries and write decision |

The golden Rust fixture also exposes BRAND, SURFACE_CARD and CANVAS_TEXT.
These are outputs of cli_forma_gen_rust, with no separate state.
