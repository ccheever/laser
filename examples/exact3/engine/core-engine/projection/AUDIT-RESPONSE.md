# Projection audit response

The audit covered 03cc742837. This branch also includes the later
shared projection and visit imports. The five assigned Rust files
remain at rung 2. See coverage.csv for the source and test split.

## F1 — four accepted mutations

Each mutation now has a named negative control in oracle/check.py.
The positive suite runs in optimized native, sanitized native, Pilot
and Wasm. A negative control must fail a named test. A compiler rejection
does not count.

| Mutation | Regression and comparison |
| --- | --- |
| m2 | oracle/walk_test.lsrk checks slots 4,095, 4,096, 65,535 and 65,536. oracle/limits.rs also builds one root over 4,096 and 4,097 rows, then 65,535, 65,536 and 65,537. It checks the entire returned preorder or the limit refusal. |
| m4 | oracle/candidate_test.lsrk compares infinity and its immediate successor 0x7f800001 in each frame column. Rust compares the decoded floats and checks that the changed record keeps the original bits. The million-case driver includes both signs of signalling NaN. |
| m7 | oracle/gaps_test.lsrk compares a created row at 5 with a parent at 5 or 6. oracle/exports.rs sorts the Rust event tuples for all nine combinations of the two varying positions from 4 through 6. The equal case puts the insertion first. |
| m11 | The same K suite reorders [1,2] to [2,9,1] with no retirements. The new ID must have bit 2. Missing authorization gives the refusal sentinel, and setting the bit gives two gaps. The Rust comparison checks membership in the original list. |

The first structural sweep exposed seven more gaps. The new replay
covers a short splice packet, maximum holder offset, position ordering,
partial move and fresh records, parent lookup between spans, each short
region buffer independently, and an exact maximum move boundary.

## F2 — Rust expectations at the export boundary

oracle/exports.rs is a separate Rust comparison test built in the pinned
package. It uses the crate's plan, scene, state, flag and tint definitions
and Rust collections and sorting. It calls the generated ABI at run time.
Its expectations are independent Rust component models. The original
engine answers are collected separately by oracle/harvest.py from the
pinned bodies. The raw observations and the component models have
different scope. In particular the raw flag trace still has five unique
rows. The component test varies every high flag input and all four
scrollbar values against Rust's scene constants.

The following functions cover the 32 exports named in the audit.
The per-function comparison counts are in evidence.json under
`export_checks.comparisons`.

| Rust comparison | Previously missing exports |
| --- | --- |
| publication | ce_sites_new, ce_projection_image_paint, ce_projection_site, ce_projection_columns, ce_projection_state, ce_projection_menu, ce_projection_row, ce_projection_keeps, ce_projection_structure_keeps, ce_projection_update_inputs |
| media | ce_node_generation, ce_retire_image_sizes, ce_webview_policy, ce_webview_grant, ce_image_scroll_visible, ce_projection_intrinsic, ce_project_tables, ce_project_companion_snapshot, ce_has_image_nodes, ce_image_and_vector_rows, ce_projection_tint |
| structure | ce_projection_structure, ce_projection_holder, ce_projection_spans, ce_projection_apply, ce_projection_index, ce_projection_ancestors, ce_projection_schedule, ce_projection_retire_order |
| walk | ce_projection_guards, ce_projection_entries, ce_stage |

The test also checks the newer ownership and route calls. It includes
3,969 list pairs for prefix and suffix trimming. The runner requires
the union of the group's exported functions and the installed adapter's
binding entries. It rejects a missing comparison.

## F3 — ordering cost

ce_projection_change now uses the existing K heap sort by position,
run and offset, breaking equal keys by original ordinal. A linear merge
inserts fresh ranges before held edits at equal boundaries. Sorting
the held edits takes O(n log n) time and O(n) temporary storage.
oracle/limits.rs checks the entire permutation against Rust's
sort_unstable_by_key through 80,000 reversed edits. `./check.sh bench`
measures both paths. See oracle/bench.tsv for individual measurements.

This change addresses the reported hot path. Inserting held splice
descriptors, building the interval index, deduplicating ancestors and
shifting dimension rows can still take quadratic time. The benchmark
does not measure those operations.

## Other audit observations

* The raw weight overflow probe first reproduced status 2 where optimized
  Rust returned [true, false]. The default helper now wraps the sum.
  The comparison compiles the original Rust function twice, setting
  overflow checks and debug assertions oppositely. With checks enabled
  it catches Rust's addition panic and requires a K refusal before the
  first output write. The production engine's weights cannot overflow.
* The adapter has an independent list of expected binding entries.
  oracle/controls.py compares that list with calls found in the scratch
  sources. It instruments a test copy of the generated bindings and
  substitutes the Rust result for each selected call in turn. The
  comparison also requires completion of that entry's actual foreign
  call. The nine engine bypasses check end-to-end test failures.
  The binding probes do not establish whole-file replacement.
* The check gets tools, pins, trees and output directories from the
  environment. The K-only build uses committed sources and vectors.
  It compares the vendored text file by contents with the newest
  snapshot. A Wasm call that grows memory now refreshes its JS view.
* The stock and adapted package runs must agree on the contract test,
  compile phase, E0063 diagnostic and fixture location. A new error,
  mismatched failure or missing positive test fails the comparison.
  The missing clipboard field still blocks the package suite itself.
* The shared handles do not supply the live scene stores, staged
  numbers or CoreSession transaction. NOTES.md identifies the provider
  operations needed for each partial row. No Rust fixture was changed.

## Additional verification

The media entry that arrived after the audited revision now has its
own million generated Rust comparisons. ./check.sh samples verifies
the 520 recorded Wasm mutations. Five refreshed samples reject 197
of 200, and the ledger across all 13 files rejects 514 of 520.
The remaining six are explained in mutation-survivors.tsv.
The scan of 762 coverage files found one row for each assigned path.
The combined production assembly at aa4e82d684 passed laser check
with 253 inputs. This is a source check of that graph. The runtime
results in this group are for the projection adapter.

The routes provider moved its fields into VisitRows. The bridge now
borrows those rows and their URL spans. The Rust test checks the
additional ce_routes_publication and ce_routes_visit_at entries.
The separate aggregate publisher queue stopped on missing shared
types. NOTES.md records the scratch source probe and the lead handoff.

The final ./check.sh run on 3214567e49 passed all 183 cases on
each target and rejected 39 named changes. The Rust component test
made 1,021,810 comparisons across 66 functions and methods. All 58
binding controls and nine engine controls detected the missing call.
The stock and adapted contract test both failed to compile on the
same missing field. REPORT.md lists that blocker and the separate
repository gate timeout.
