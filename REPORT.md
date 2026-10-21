# Lane i2-cli-fix report

[observed] Completed the 22 numbered findings in `.lane/brief.md`, combining findings 2 and 18 in one commit as directed. Each finding has a regression observed failing before its fix and passing afterward. No single-family finding remained unreproduced. All work and commits are in this worktree; no agents, branches, pushes, or stashes were used.

[observed] `.lane/common.md`, `.lane/brief.md`, and the four CLI/parser reviews were read. The requested `.lane/addendum-pass2.md` does not exist in this checkout (the initial read returned `No such file or directory`); there was no additional pass-two instruction to apply.

## Verification

[observed] These commands pass:

```sh
cargo fmt --all -- --check
cargo build --workspace
cargo test --workspace --no-fail-fast
npm run check
```

[observed] The workspace run passes 425 tests, including the conformance integration suite; one pre-existing budget measurement remains ignored. The corpus has 98 verified fixtures and no unverified fixtures. `npm run check` passes caps, 22 cap regressions, issue formatting, and LLP metadata/reference validation. No external crates were added. Every Rust file remains below 1,500 lines. Builds and the affected crates' tests were run before each fix commit.

## Findings, reproduction, commits, and tests

[observed] Test paths below are relative to `crates/`. CLI integration tests invoke the actual binary. The fake-control test exchanges JSON over a live process pipe.

| Finding | Reproduced behavior and fix | Commit | Regression |
|---|---|---|---|
| 1 | Hard-linked records truncated the program. Open without truncation, compare the opened destination's device/inode against every package source, then truncate. | `0531b67` | `laser-cli/tests/iteration2.rs`: `records_hard_links_preserve_every_source_in_the_package` covers a standalone source and a different package source. |
| 2 | Run records omitted diagnostics and default stderr contained JSON. Requested records now include diagnostic span/rewrite data; stderr defaults to human diagnostics, with explicit `--json` support. Conformance uses a separate temporary records file. | `a034b65` | `laser-cli/tests/cli.rs`: `run_preserves_trap_incomplete_and_err_with_runtime_diagnostics`; `iteration2.rs`: `run_stderr_records_are_complete_json_and_json_diagnostics_are_explicit`, `run_usage_and_compile_errors_leave_stdout_empty`. |
| 3 | Retained roots inside updates became unresolved. Visit bases, explicit values, and shorthand field references. | `97bdbc6` | `laser-cli/src/review_tests.rs`: `record_updates_bind_retained_bases_explicit_values_and_shorthand_names`. |
| 4 | Standalone queries compiled sibling errors and treated npm manifests as Laser packages. Canonicalize the selected file; only a manifest with a `laser` field establishes a package. Apply the same selection to type/effects/access/storage/context. | `7b5ce39` | `laser-cli/tests/iteration2.rs`: `standalone_queries_ignore_siblings_and_non_laser_manifests` covers relative and absolute paths; existing neighbor-query fixture now declares its intended Laser package. |
| 5 | Valid fake requests returned `E_UNSUPPORTED`. Install RNG seed, environment and filesystem state atomically, expose all root Caps fields, and deliver lost acknowledgements/resolution completions through Pilot. | `80d88f2` | `laser-cli/tests/session.rs`: `fake_controls_install_atomically_and_are_observable_over_a_live_pipe`; parser validation in `laser-cli/src/session_fakes.rs`. Checks actual reads, RNG replay, both resolution outcomes, and preservation after malformed requests. |
| 6 | A non-generic wrapper around Resolver lost its close obligation. Follow newtype representations with generic substitution and cycle protection, including aggregate field substitution. | `8ef2548` | `laser-cli/tests/iteration2.rs`: `newtypes_preserve_inner_resource_obligations_in_access_and_context`; `laser-cli/src/obligations.rs`: `generic_newtype_substitution_and_cycles_are_bounded`. |
| 7 | Type queries on update fields selected the outer record; nested calls/loans and object allocations were absent. Both visitors now recurse; storage reports base borrowing, unlisted-field copy/clone operations, and fresh object identity. | `2dda7ac` | `laser-cli/tests/iteration2.rs`: `record_update_queries_visit_children_and_report_clones_and_object_identity` checks all four queries. |
| 8 | Context source signatures erased known allocation effects. Preserve the checked signature and attach source syntax separately as `source_signature`. | `6b66130` | `laser-cli/tests/iteration2.rs`: `context_interfaces_keep_checked_effects_beside_source_signatures`. |
| 9 | Ordinary `dyn` type names produced D011. Recognize a following trait-object type shape while retaining plain, generic and member paths. | `1b91bde` | `laser-syntax/src/parser/pass2_tests.rs`: `dyn_is_an_ordinary_identifier_except_in_trait_object_shape`. |
| 10 | `use`/`struct` comparison operands closed generic arguments early. Separate recovery-only declaration recognition from type-follower detection. | `9291c6f` | `laser-syntax/src/parser/pass2_tests.rs`: `recovery_words_remain_operands_in_refinement_comparisons` compares grouped and ungrouped predicates. |
| 11 | The lexical fixture and formatter had collapsed the continuation to one line. Restore it and preserve source-authored binary continuation breaks with canonical indentation. | `bd812ff` | `laser-cli/tests/iteration2.rs`: `formatter_preserves_trailing_binary_operator_continuations`; `tests/conformance/lexical/literals.lsr` retains `expect: ok` and a trailing `+` line. |
| 12 | `where Self: Eq` lost the body without D019. Recognize keyword Self as a bounds subject when followed by a colon. | `1c511f2` | `laser-syntax/src/parser/pass2_tests.rs`: `rust_self_where_bounds_recover_the_body_and_name_the_divergence`; ordinary `Self > 0` remains a refinement. |
| 13 | D005 aborted the whole function. Parse the pattern, initializer and branches, retaining a recovered match; remove the coverage exemption. | `1924e78` | `laser-syntax/src/parser/divergence_tests.rs`: `if_let_recovery_keeps_following_statements_and_else_branches` and `every_rust_spelling_names_its_divergence_and_laser_form`. |
| 14 | `let x;` produced only generic errors/D001. Emit D017 at deferred bindings ending in semicolon, newline or right brace, and continue parsing the block. | `99c0df0` | `laser-syntax/src/parser/divergence_tests.rs`: `deferred_bindings_name_d017_and_preserve_the_block`, plus ledger emission coverage. |
| 15 | Rust record updates lacked a divergence ID. Append D030 with Laser form `{ ..base, field: value }`, diagnose `..` in a field-name position, and skip the remaining balanced literal. | `f34e759` | `laser-syntax/src/parser/divergence_tests.rs`: `rust_record_update_recovery_skips_nested_literal_contents`, plus ledger emission coverage; core ledger completeness test now covers 30 entries. |
| 16 | Lexer token `&&` in types missed D004. Consume it as Rust reference markers and recover the inner type. | `a6966a5` | `laser-syntax/src/parser/divergence_tests.rs`: `doubled_reference_tokens_report_d004_and_recover_the_type` covers `&&T`, `&&mut T`, `&&&T`. |
| 17 | Bracket/brace macro groups missed D008. Diagnose every macro delimiter and skip the balanced group. | `ae83d73` | `laser-syntax/src/parser/divergence_tests.rs`: `macro_groups_name_d008_and_recover_all_delimiters`. |
| 18 | Returned Err wrote bare prose into `/dev/stderr` records. Emit an `error` record containing the returned value; render human stderr separately. | `a034b65` | Same run diagnostics tests as finding 2, including Err with `/dev/stderr` records parsed as JSON lines. |
| 19 | `run --human` records stayed JSON. Render prose on either records destination while preserving program bytes; restore the run fixture. | `5bbf12e` | `laser-cli/tests/cli.rs`: `run_and_test_render_each_trace_record_as_prose`, `run_stdout_is_byte_exact_and_records_require_a_separate_stream`. |
| 20 | Examples stopped silently at three and ignored return types. Rank using parameter matches plus return-type equality, then effects; send every candidate through budget accounting. | `b5801a3` | `laser-cli/tests/iteration2.rs`: `context_ranks_return_types_and_accounts_for_every_example` checks all five candidates and complete omission accounting. |
| 21 | Non-resource receivers invented a retained-ownership obligation. Emit the field only for resource-bearing receivers, with accurate owned/borrowed close obligations. | `06685a3` | `laser-cli/tests/iteration2.rs`: `receiver_resource_obligations_are_emitted_only_for_resource_owners` covers owned and copied values plus owned and borrowed resources. |
| 22 | The help page's `Positive(0)` failed to compile instead of trapping. Use `Positive.new(0)`/`.new(1)` and a valid main signature. | `8771efb` | `laser-cli/tests/iteration2.rs`: `refinement_why_programs_trap_then_succeed` extracts both published programs and runs them, requiring exit 101/E_REFINEMENT and exit 0. |

## Decisions and integration details

[inferred] The source-aware formatter uses an explicit per-print context. `print_file(file)` keeps its existing source-free behavior, while new public `print_file_with_source(file, source)` preserves authored binary continuations. Both ordinary formatting and package materialization use the latter. This avoids changing `ast.rs` or creating ambient printer state. The large printer diff is primarily the mechanical move of its helpers into that context.

[inferred] `--human` controls record presentation. For `run`, stderr diagnostics are human by default; `--json` requests JSON stderr diagnostics. Explicit `/dev/stderr` records use that stream as the requested records channel, suppressing duplicate human diagnostics there. A returned Err uses an `error` record rather than introducing a new diagnostic code. Its value comes from Pilot's root value event because `RunReport` still has no typed returned-error field.

[inferred] Fake installation replaces the net script. Omitted RNG/environment/filesystem controls retain their existing state; supplied environment and filesystem controls replace those maps, including empty maps/lists. Seed data is UTF-8 bytes. Filesystem validation uses Pilot's existing anchored `fs.seed` implementation against an isolated candidate world before any live state changes. Capability state applies to the retained session's root Caps; separately constructed `Caps.fake()` values remain independently fresh. RNG request seeds retain the protocol's nonnegative JSON integer range. Resolutions advance only during execution operations, not during `fakes` or inspection.

[inferred] Rust recovery never accepts another surface spelling: diagnostics still reject the file. `if let` retains a match-shaped recovery tree. Deferred initialization retains a unit initializer placeholder so later statements can be inspected; formatting still refuses files with parse errors. D030 is appended to the existing version-1 ledger without renumbering any entry.

[inferred] Example rank counts distinct matching parameter types plus one point for an exact checked return-type match, then shared effects, name and source position for stable ties. Every package example participates in the token budget. The standard-library checked-example bank is deferred as the brief directs.

[observed] Shared interface changes:

- `laser-core`: only the D030 ledger entry and its completeness-test count changed, as explicitly required by finding 15. No diagnostic structure or diagnostic-code changes.
- `ast.rs`, `tables.rs`, `types.rs`, `std/prelude.lsr`: unchanged.
- Pilot fake-installation API in `session.rs`: public `Completion::LoseAcknowledgement`, `Completion::Resolve { committed: bool }`, `FakeState { random_seed, env, fs }`, `Session::install_fake_state`, and `Session::fake_state`. Existing Response/Error and `install_net` remain compatible. Exhaustive Completion matches in other lanes must handle the two new variants.
- Syntax adds `print_file_with_source`; existing printer callers remain compatible.
- CLI-internal Output now takes an explicit JSON-diagnostics option; fake parsing returns both completions and validated state. Context interfaces add `source_signature`; storage allocations add record-update facts; examples add `matching_return_type`.

[observed] The only re-recorded golden is `tests/conformance/retention/orphan_cycle.expected.jsonl` in `7b5ce39`: after reading the complete expected/actual trace, the sole change was the object type's internal definition ID, 842 → 839. Ignoring the repository's non-Laser npm manifest removes three synthetic ancestor modules. All events, ordering, reachability, cycle objects, counts and run status remained identical. No runtime behavior was accepted by changing a golden.

## Diagnostics and remaining scope

[observed] No new E_, W_, or N_ code was introduced. D030 is a divergence ID carried by existing `E_UNEXPECTED_TOKEN`. Existing D004, D005, D008, D011, D017 and D019 are used by the repaired recovery paths; semicolon handling retains D001/D007/D018 as appropriate.

[observed] The CLI/syntax sources emit or forward these directly named codes: `E_BAD_ESCAPE`, `E_BAD_LITERAL`, `E_DOMAIN_INVALID`, `E_IDENTITY_DUPLICATE`, `E_LONE_SURROGATE`, `E_PROFILE_NOT_FIRST`, `E_TYPE_MISMATCH`, `E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_EOF`, `E_UNEXPECTED_TOKEN`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`, `E_UNTERMINATED_STRING`. Runtime/checker diagnostics, including `E_REFINEMENT`, are forwarded unchanged. Invalid anchored fake seed paths use existing Pilot `E_TYPE_MISMATCH`; malformed JSON fake fields use `E_UNEXPECTED_TOKEN`, and unsupported fake keys still use `E_UNSUPPORTED`.

[observed] Deferred per the brief: `laser resolve`, content-pinned script headers, lockfile creation for `fmt --package`, and rejecting headerless scripts. The standard-library example bank also remains deferred. Filesystem identity checks use Unix device/inode metadata; other targets retain canonical-path protection only and were not tested.

[observed] Existing adapters remain: the backend panic boundary, the CLI queue that replaces unused net completions before forwarding them to Pilot, the retention census spelling adapter, and the returned-Err root-value extraction noted above. No assigned finding remains stubbed. The integration should bring the core D030 append, the two corpus changes, and the Pilot session API changes along with the CLI/syntax commits. The final report commit contains this report only.
