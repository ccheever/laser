# Contract edits

This directory owns the edits assignment in [the CLI plan](../PLAN.md).
The table is the interface target. [Coverage](coverage.csv) distinguishes
implemented operations from pending ones. Import the lead's shared records
once. Their fields use the store IDs from the plan, including a missing
optional ID of 0xffffffff. Strings are UTF-8 byte loans. Paths remain OS
bytes until display. The caller releases input and output loans after each
synchronous operation. Scratch and unpublished output die with the attempt.

| Rust item | K entry or shared record | Owner |
|---|---|---|
| FixApplicability (MachineApplicable, PossiblyWrong, None) | CliFixApplicability, tags 0 through 2 | Fix store |
| FixApplicability::as_str | cli_fix_applicability_as_str | K spelling table |
| TextReplacement (start, end, text) | CliTextReplacement | Edit batch |
| FileReplacement (file, revision, replacements) | CliFileReplacement | Edit batch |
| DiagnosticFix (title, applicability, files) | CliDiagnosticFix | Fix store |
| DiagnosticFix::to_json_value | cli_diagnostic_fix_to_json_value | JSON writer |
| CheckDiagnostic (error, hole, fixes) | CliCheckDiagnostic | Report, borrows compiler and type leases |
| CheckDiagnostic::to_json_value | cli_check_diagnostic_to_json_value | Diagnostic writer |
| hole_info_json | cli_hole_info_json | JSON writer over type lease |
| CheckReport (file, ok, diagnostics, files) | CliCheckReport | Report owns observed text and ordered diagnostics |
| CheckReport::error_count | cli_check_report_error_count | Report query |
| CheckReport::to_json_value | cli_check_report_to_json_value | JSON writer |
| sha256_revision | cli_sha256_revision | K hash scratch and hex writer |
| span_byte_range | cli_span_byte_range | Pure query on borrowed source |
| fixes_for_error | cli_fixes_for_error | Fix store |
| check_path | cli_check_path | Read request and report |
| check_path_source_with_policy | cli_check_path_source_with_policy | Session supplies active policy and credits |
| check_path_source | cli_check_path_source | Session overlays held through driver completion |
| check_path_source_in | cli_check_path_source_in | Borrowed context, check restores both overlays |
| apply_machine_fixes | cli_apply_machine_fixes | K groups by file and checks revisions before each write |
| apply_replacements | cli_apply_replacements | K sorts, deduplicates and publishes one edited prefix |
| check_and_fix_path | cli_check_and_fix_path | K counts passes and committed changes |
| fixes_for_compile_error | cli_fixes_for_compile_error | Diagnostic read request |
| slate_legacy_fix | cli_slate_legacy_fix | K title and replacement writer |
| record_copy_replacement | cli_record_copy_replacement | K scanner and rewrite scratch |
| format_source_at | cli_format_source_at | K fallback protocol, formatter owns returned text, driver owns loaded files |
| migrate::run | cli_migrate_run | K argv, effects, output and exit choice, host holds file handles |
| migrate_source | cli_migrate_source | K migration attempt, syntax owns parsed documents |
| CompileSession::migrate_path_source | cli_crate_compile_session_migrate_path_source | Session lends context, K owns retries and edits |
| css::Scope, Value, MAX_SUBSTITUTION_BYTES, resolve | CliEditsScope, CliEditsValue, CLI_EDITS_LIMIT, cli_edits_resolve | Local declaration scopes and one shared byte budget |

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
The benchmark workload is clamping byte spans on the same source snapshots.
Compare alternating optimized runs with matching result checksums and retain
raw times and peak process memory. These samples establish a baseline only.
