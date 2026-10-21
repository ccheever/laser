# i3-cli-fix report

[observed] Completed the lane brief from starting revision `aadbc87` in this
worktree. Read `.lane/common.md`, `.lane/brief.md`, all four blind reviews,
the governing LLPs and prelude, and the earlier lane reports. The requested
`.lane/addendum-pass2.md` was absent on arrival, then appeared during final
validation. Read it and the now-complete Grok CLI review and completed all
three additional findings (23–25) before handoff. No agents, other worktrees,
branches, machines, stashes, or pushes were used.

[observed] Applied `llp-orient`: foundation is empty; LLP 0000, LLP 0001.002,
LLP 0001.003, LLP 0001.018, LLP 0001.019, and LLP 0007 are governing Draft
documents in current. The implemented P26–P29 subset and this lane assignment
bound the fixes. No design change or document promotion was needed. Handoff:
none.

## Findings and commits

[observed] Each fix has its own commit and a regression run that failed before
the fix and passed afterward. The highest-severity enum payload
corruption was fixed first. Remaining findings were P2; parser fixes preceded
CLI fixes. Test paths below are relative to this worktree.

| Brief finding | Reproduction and fix | Commit | Regression test |
|---|---|---|---|
| 1: enum payload loses a field | Reproduced the AST changing from two fields to one after formatting `V((fn() uses clock), i53)`. Tuple payloads now use `list_type_text`. | `80c3d71` | `crates/laser-syntax/src/parser/composition_tests.rs`: `enum_payload_fields_preserve_bounded_callbacks` checks complete AST round-trip and field count/types. |
| 2: ordinary `.patch` paths | Reproduced `impl model.patch` failing at the dot. Shape lookahead is now enabled only for the outer source path of a type declaration. Impl paths, match patterns, let patterns, and a shape sourced from a type named `patch` round-trip. | `3c8bc99` | `patch_paths_remain_ordinary_in_impls_and_record_patterns` in the same syntax test module. |
| 3: contextual `read` eats type names | Reproduced `fn(read<i53>)` failing at `<`. A mode now requires a following type/binding start; generic, qualified, origin, refinement, and newtype continuations remain part of the type named `read`. | `d5ce113` | `contextual_read_preserves_type_names_and_mode_prefixes`; also verifies `read::Inner` retains only the existing D002 path-separator diagnostic. |
| 4: callback followed by `read value: Graph` | Reproduced failure after formatting removed the callback grouping. Lookahead now recognizes an optional mode, a permitted name, and a colon together. | `4c2dae4` | `authority_bounds_end_before_complete_parameter_declarations` covers `value`, `Self`, ordinary identifiers, a binding named `read`, and all four modes. |
| 8: `uses` swallows an unnamed type | Reproduced `Pair<fn() uses clock, Net>` as one argument with two authorities. Generic arguments, function-type parameters, and enum payload lists now retain their commas. Parenthesized bounds distinguish capability names from tuple element types. Invalid capability names are diagnosed. | `4729e00` | `uses_bounds_do_not_swallow_unnamed_type_list_elements` asserts two AST elements in all three reported positions; `function_authority_bounds_diagnose_non_capability_names` verifies diagnostics. |
| 5: type queries erase modes/bounds | Reproduced `fn(Cell, Cell, bytes, Cell)` for a callback declaring read/inout/own modes. Rendering now includes modes and optional authority bounds. Omission and explicit empty authority remain distinct. | `3195238` | `crates/laser-cli/tests/review_fixes.rs`: `function_type_queries_preserve_modes_and_optional_authority`, for omitted, empty, and clock/net bounds. |
| 6: expansion `.of` lookup | Reproduced failure to load `card-id.of`, failure to select literal ID `card.of`, and selection of `shadow` when exact ID `shadow.of` exists. Loading and selection now share the chosen exact or normalized subject; exact ambiguity remains an error. | `b11a5bd` | `expansion_subjects_prefer_exact_ids_before_synthetic_of_suffixes` checks IDs, `file:name`, precedence, and duplicate exact IDs across files. |
| 7: excluded explicit fixture | Reproduced `--stub-bodies` returning an outside-package error. An explicit file excluded from its enclosing package walk is loaded alone, and the loader verifies membership in the compilation. | `bf64ddd` | `explicitly_selected_negative_fixtures_are_standalone_compilations` checks isolation from a broken positive neighbor and another negative fixture, a type query, and the exact subscription fixture named in the review. |
| 9: ledger/spec consistency | The broad rejection claims do not reproduce on this integrated branch (details below). D013 did omit the adapter's required `impl`; the text now retains it. D014 now specifies distinct single-payload types. Added precise references for D011–D014. | `16416b8` | `composition_ledger_forms_are_checked_and_keep_the_adapter_impl_prerequisite` checks representative programs for all eight reviewed entries and the D013 guidance. Only the missing D013 prerequisite failed before the fix; all eight programs already checked successfully. |
| 23: formatting a fragment erases object `read` | Reproduced single-file formatting deleting `read cell: Cell` when Cell lives in another package file, and the checker proposing redundant-read removal for an unresolved type. Formatting now checks the containing package for concrete read parameters, maps proposals to the requested files, reports errors, and makes no writes if that check fails. The explicitly authorized one-line checker guard excludes missing/error types from redundant-read proposals. | `291d6e4` | `formatting_one_package_file_preserves_read_from_external_types` covers `fmt` and `fmt --package`, preserves object read, removes a resolved scalar read, and leaves the dependency file unchanged. `unresolved_read_parameters_never_offer_or_apply_redundant_read_edits` checks warning suppression, reported errors, unchanged source, and no package materialization on failure. |
| 24: child faults disappear with tracing off | Reproduced a successful parent step with `faults: []` after a child assertion failed. Fault collection now reads the world's recorded events, while the response trace remains gated by trace visibility. | `1cb10d9` | `crates/laser-cli/tests/session.rs`: `step_reports_child_faults_independently_of_trace_visibility` verifies both trace settings, the child fault record, the parent answer, and retained child assertion evidence. |
| 25: package tests silently skip symlinks | Reproduced `check pkg` rejecting a linked failing test while `test pkg` ran only the unlinked passing test and exited 0. Package source walks now accumulate symlink errors, including a linked root. | `b6cdfe6` | `package_tests_reject_linked_sources_and_directories_like_check` verifies matching check/test rejection of linked source files, linked directories, and dangling links (Unix). |

## Review claims not reproduced

[observed] Grok's syntax finding 1 is already resolved at this starting
revision: the workspace builds, and `T @r` resolves through a Region
parameter. The D012 regression checks a `Message @r` result constructed by
`r.new(...)`. No change to region AST or semantic resolution was necessary.

[observed] The remaining broad ledger objections relied on older source/spec
state. LLP 0001.019 exists here. The amended language §§4.5, 4.6, and 8.3
permit `@p` results and derived From; LLP 0001.018 §3.4 explicitly narrows
this Pilot iteration's `?` conversions to derived From. Its amended dispatch
row permits eligible generated trait records. The unchanged D031–D034 RFC
references resolve and describe implemented facilities. The ledger test
checks real projections, an `@p` byte view, read access, a region result,
derived error conversion, and `Probe.of` backed by a user impl. These are
semantic checker tests, beyond syntax-only acceptance. No broad rejection
or rollback of those forms was justified.

## Decisions and integration

[inferred] The RFC/P26–P29 do not fully disambiguate commas in nested function
types. The implemented rule is:

- In generic argument, function-type parameter, and enum payload lists, a
  comma ends an ungrouped function type's authority bound. Group a callback
  to give it multiple capabilities: `Pair<(fn() uses clock, net), Net>`.
- Parentheses can enclose a callback or a tuple. The implemented capability
  names (`clock`, `net`, `console`, `random`, `env`, `fs`) continue a bound in
  that group; other names start tuple elements. Nested grouping explicitly
  ends a callback bound when the next tuple element has a capability name.
- The parser diagnoses a non-capability name used as a bound with the existing
  `E_UNRESOLVED_NAME`. Its capability vocabulary matches the existing checker;
  future capability additions must keep the two in sync.

[inferred] Exact expansion subjects take precedence over a synthetic `.of`
suffix, including when exact lookup is ambiguous. Normalization is a fallback
only for an absent exact subject. Explicit files absent from a package's
collected sources are standalone programs; package discovery and directory
exclusions otherwise retain their existing behavior.

[inferred] Formatting without concrete read parameters remains syntax-driven.
When a mode edit needs checking, the whole containing package is checked,
dependency files remain outside the write set, and any checker error blocks
all requested writes with diagnostics preserved. Package materialization uses
the same rule. Package source discovery rejects links; repository-wide
identity discovery still skips links and never follows them.

[observed] Shared-interface changes: `laser-core` has ledger text and reference
comments only; its `Divergence` shape and IDs are unchanged. No edits to
`ast.rs`, `tables.rs`, semantic `types.rs`, or `std/prelude.lsr`. The parser's
boundary enum and helpers and the CLI selection helper are private. The
addendum explicitly authorized the one-line guard in
`crates/laser-sema/src/check/access.rs`; it changes no shared representation
or API. No other lane's files were edited. No external crates, executable
stubs, or process apparatus were added. No required implementation remains
missing or stubbed.

[observed] Integration can take the twelve finding commits in the table in
commit order, followed by this report commit. The sole pre-existing expected
query string changed from `fn() -> i53 ! {}` to
`fn() -> i53 ! {} uses {}`: the checked function item's empty authority bound
was previously erased. No conformance trace or golden file was re-recorded
or edited.

## Diagnostics

[observed] No new diagnostic code was introduced. The only added emission site
uses existing `E_UNRESOLVED_NAME` for an invalid function-type capability
bound. Existing parser errors use `E_UNEXPECTED_TOKEN` and
`E_UNEXPECTED_EOF`; the contextual path test preserves divergence ID D002.
The fixture fix forwards the checker's existing `E_RESOURCE_UNCLOSED`.
Lookup, usage, and compilation-membership failures retain the CLI's existing
uncoded error-record convention. D011–D014/D031–D034 are existing ledger IDs,
not newly introduced diagnostic codes.

[observed] Pass 2 suppresses the existing `W_READ_REDUNDANT` emission for
missing/error types, preserves package-check diagnostics during formatting
(the regression exercises `E_UNRESOLVED_NAME`), and reports existing child
`E_ASSERT_FAILED` evidence with tracing disabled. Symlink failures use the
existing uncoded CLI source-loading error convention.

## Verification

[observed] Before every finding commit, `cargo fmt --all`,
`cargo build --workspace`, and tests for each affected crate passed, including
`laser-sema` for the authorized guard. Per-fix
logs are ignored scratch files under `.lane/finding*-tests.log`.

[observed] Final implementation validation passed:

```sh
cargo fmt --all -- --check
cargo build --workspace
cargo test --workspace --no-fail-fast
npm run check
git diff --check
```

[observed] Workspace result: **526 passed, 0 failed, 1 ignored** (the existing
manual performance measurement). `npm run check` passed caps, all 22 caps
regressions, issue formatting, and LLP validation: 121 documents, 328 refs,
zero errors and unchecked refs. No goldens changed. Full logs are in ignored
`.lane/workspace-tests.log` and `.lane/repository-check.log`.

[observed] Targeted reproduction/proof commands include:

```sh
cargo test -p laser-syntax parser::composition_tests
cargo test -p laser-cli --test review_fixes
./target/debug/laser check --stub-bodies examples/subscription/negative/resource_unclosed.lsr
```

[observed] The first two commands pass; the final command intentionally exits
1 with `E_RESOURCE_UNCLOSED`, identifying the explicitly requested fixture.
The report is force-added because the lane's ignore rules exclude REPORT.md.
