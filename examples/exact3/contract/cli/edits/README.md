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
| check_path_source_in | cli_report_request, cli_report | K orders shared diagnostic handles. The session lends its live context and overlays |
| apply_machine_fixes | cli_apply_machine_fixes | K groups by file and checks revisions before each write |
| apply_replacements | cli_apply_replacements | K sorts, deduplicates and publishes one edited prefix |
| check_and_fix_path | cli_check_and_fix_path | K counts passes and committed changes |
| fixes_for_compile_error | cli_fixes_for_compile_error | Diagnostic read request |
| slate_legacy_fix | cli_slate_legacy_fix | K title and replacement writer |
| record_copy_replacement | cli_record_copy_replacement | K scanner and rewrite scratch |
| format_source_at | cli_format_source_at | K fallback protocol, formatter owns returned text, driver owns loaded files |
| migrate::run | cli_migrate_run | K argv, effects, output and exit choice, host holds file handles |
| migrate_source | cli_migrate_source, cli_edits_inline, cli_editor_remap | K migration attempt, syntax owns parsed documents |
| CompileSession::migrate_path_source | cli_crate_compile_session_migrate_path_source, cli_editor_checked | Session lends context, K owns retries and edits |
| css::Scope, Value, MAX_SUBSTITUTION_BYTES, resolve | CliEditsScope, CliEditsValue, CLI_EDITS_LIMIT, cli_edits_resolve | Local declaration scopes and one shared byte budget |

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
The benchmark workload is clamping byte spans on the same source snapshots.
Compare alternating optimized runs with matching result checksums and retain
raw times and peak process memory. These samples establish a baseline only.

## Implemented boundary

The six source rows have runnable K. These boundaries separate local work
from the providers required to run the CLI.

* In edits.rs K owns span clamping, revision hashing, replacement planning
  and application, the two-pass counter, severity counts and spelling.
  cli_edits_calls, cli_edits_renames, cli_slate_legacy_fix and
  cli_edits_suggest write the replacement and title with the original
  byte range. K writes the JSON for fixes, typed holes and the report
  envelope. The report arena consumes warnings, typed holes, displayed
  file names and use candidates. K resolves collisions, consumes pending
  fixes, selects sibling declarations, builds import lines and computes
  minimal UTF-8 diffs. K filters the syntax provider's retired edits.
  Rust lends compiler and parser payloads, manages workspace overlays and
  policy access, calls the filesystem and converts diagnostic JSON values.
* In migrate_styles.rs the parser lends its nodes and expression values as
  prefix rows with exclusive child ends. The K visitor owns the active
  scopes, declaration order, CSS read sets, budget, f64 spelling, errors,
  source locations and stable splices. cli_editor_checked consumes the
  checker reply, selects local record copies and publishes the batch or
  requests strings once. The syntax library provides migration, parsing
  and validation. The session provides the checked file and tables.
* The complete command and formatter rows own dispatch and completion
  decisions. Operations such as reading files, formatting syntax and
  checking a source still need their providers. The Slate scanner uses
  the syntax port. Every K attempt borrows disjoint scratch. A short
  result discards all writes and repeats with more backing. A single
  loan cannot exceed the u32 address space.

## Build and checks

Stage the frozen CLI declarations, the vendored base snapshot, raw lexer,
position scanner, method predicate and lower tag vocabulary as specified
by oracle/scan.py. The report, sibling and editor generators stage the
remaining private predicates and the diagnostic records. The driver in oracle/check.py supplies the module
order, compiler checks, native archive and Wasm exports. No Rust tables
are generated during a K build. The harness and adapter use the lead's
group runner, scratch-tree installer and compiler wrapper.

Run `./check.sh` to compare Rust answers with the registered vectors,
verify with Lean, run all three native modes and Wasm, execute seeded
native comparisons and audit implementation mutations. The default
continues with both stock and adapted suites. `./check.sh --group` limits
a development iteration to the differential checks. `./check.sh bench`
prints the paired span samples. The benchmark leaves evidence intact.

The integration comparison rejects additional named failures and missing
assigned cases. Every Cargo exit and failed test name is recorded. A
successful comparison with a failing stock suite leaves rung 3 false.
The integrity gate checks installed source hashes and builds a pair of negative
probes per replaced entry. That gate detects changed bridge text. It
does not establish that an individual integration case reached a bridge.

There are 2,352 lines of differential scaffolding in oracle/*.py, *.rs
and *.in, and 1,054 adapter lines in oracle/adapter/*.py and *.rs. These
counts exclude data, generated bindings and shared lead utilities.
