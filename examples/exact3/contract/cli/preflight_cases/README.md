# Contract preflight fixtures

This group owns four integration test files. They declare **no public
Rust items**. Their private helpers, assertions and temporary directories
stay in Rust. The entries below are the calls under test, including the
dependencies that still need their producer groups.

| Rust test module and calls | K replay interface | State and release |
| --- | --- | --- |
| preflight (34 tests), App::run, preflight, compile_path variants, reached_module_slices, package_admission_path, plan_digest, web_package_bindings | test_cli_preflight_cases_entry_*, cli_preflight (targets), cli_preflight_cases_order (local final ordering) | App owns the sources, declarations, symlinks and manifest through each command. Admission owns the ordered issues. The graph and target producers own resolution and saved packages. |
| preflight::regressions (21 tests), Manifest::read_diagnostics, compile_path_for_build, admit_saved_web_plan, saved_package_admission, publish_plan | test_cli_preflight_cases_regressions_*, cli_preflight, cli_publish_plan | Each App owns its journals and files. The publisher controls replacement and recovery. The test retains plan bytes through saved admission. |
| it::miswiring (18 tests), compile, compile_warned, compile_path_all_warned | test_cli_preflight_cases_miswiring_*, cli_compile_begin and cli_compile_resume, cs_lex | The harness owns each source and image path. A turn owns pending compilation and releases scratch after checking ordered warnings or errors. |
| it::refusal_remedies (12 tests), compile and compile_path_source_all | test_cli_preflight_cases_refusal_remedies_*, cli_compile_begin and cli_compile_resume, cs_lex | Each call takes a fresh loan. The driver must preserve first versus all errors, spans, messages and encoded plans. |

Shared layouts come from the lead. Keep the local ordering operation
separate so the targets group can replace it without changing the oracle.
The caller lends diagnostic fields and output storage. K selects the
permutation and unique prefix. On success the caller releases duplicates
and takes retained rows in published order. All scratch dies per call.

Run `./check.sh` with RUST_TREE set to the pinned checkout in the port
environment. Use `./check.sh bench` for the isolated ordering workload.
Compare identical batches of already materialized diagnostics in
alternating order after warmup. Retain raw pairs, a Rust repeat and
memory cost. A median time ratio alone cannot establish parity.
