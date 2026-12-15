# Native scene projection

This group implements the private engine interface below. None of these
Rust items are exported outside the crate. The projection owner lends a
reader epoch and candidate storage for one synchronous call. It retains
the previous published snapshot until the complete candidate succeeds.
No view survives the call. Ordered side rows and UTF-8 bytes transfer
together. A refusal or trap discards the candidate. A retry starts from
the same reader with fresh scratch.

| Rust item | K interface | State owner |
| --- | --- | --- |
| Navigation, NavUpdate | CeNavigation, 32-word update from ce_navigation_extract | Projection holds navigation rows and child order across edits |
| Navigation::extract, node | ce_navigation_extract, ce_native_node | Extractor validates facts and builds the update before installation |
| Navigation::apply, remove | ce_native_pack, ce_native_commit, ce_native_retain | Navigation owns child lists, route keys and name membership |
| Navigation::publish | ce_native_attach, ce_native_resolve_edges, ce_navigation_publish | Navigation resolves ancestry, shapes and ordered items into candidate chrome and coverage |
| publish_drop, local_drop | ce_native_publish_drop, ce_native_local_drop | Projection holds policy bytes and preview flags. Dispatch owns the returned event |
| publish_drag_offer | ce_native_pixel, ce_native_publish_drag_offer | Projection holds the combined payload, byte ends and lift hints |
| needs_dialogs | ce_native_needs_dialogs | Plan owns immutable declarations |
| DialogEntry, Dialogs | ce_dialog_entry, ce_native_pack, ce_native_commit | Projection holds roots, part properties and ordered ID targets |
| Dialogs::entry, visit, apply, remove | ce_dialog_entry, ce_native_visit, ce_native_dialog_apply, ce_native_dialog_remove | Dialogs replaces all facts for one node at once |
| Dialogs::independent, menu_for | ce_native_delta, ce_native_menu_target | Borrow the shown parent index and context row |
| Dialogs::publish, refuse_rebuild | ce_native_dialog_publish, test-only rebuild guard | Dialogs owns traversal and invocation order. Projection lends published positions |
| field, press_feedback | ce_native_field, ce_native_press_feedback | Projection owns hints, placeholder and cue rows |
| present, record_colour_scope | ce_native_present, ce_native_record_colour_scope | Projection owns gesture bytes, style rows, ramps and scope |
| POPOVER_ERR, Menus, openers, actions | CE_NATIVE_POPOVER_ERR, ce_menus columns 12 to 15 | One publication owns temporary maps for openers, actions and contexts |
| context_id, Dialogs::menus, Menus::resolve | ce_native_context_id, ce_menus, ce_native_resolve | Menu pass validates ownership within a mounted route |
| Sites::publish_tab_bars | ce_publish_tab_bars | Candidate owns bar, accessory, item specs and optional coverage |

## Ownership and limits

K manages the node index, including slot allocation and reclamation,
inside caller-supplied storage. It resolves name membership by scanning
sorted rows. A single candidate owns the traversal stacks, result columns
and spec bytes. The caller can retry a capacity refusal without exposing
the candidate. [Packet layouts](NOTES.md) give the join and retry rules.

K packs the retained rows, relocates strings, preserves omitted child
lists and resolves child identities after the last edit. The test
adapter lends word and byte buffers, maps foreign properties into
packets and copies the results to exact_scene. K converts lift pixels
and orders the nine presentation actions. The adapter calls the
corresponding carried effects owned by the fields group. A separate
join exercises those K effects. The live reader and scene belong to
the other groups. The Rust test guard refuse_rebuild stays in the
adapter to catch an unexpected rebuild. Neither K build links Rust.

The pixel tests compare NaNs by class. All other numerical results
are compared by bits, including the sign of zero.

## Reproduction

Use the environment from the porting guide. The Rust toolchain is
selected by RUSTUP_TOOLCHAIN. Point RUST_TREE at the reference checkout.
When a lane environment is available its rust directory is the default.
The join reads the modules list and uses scratch under CARGO_TARGET_DIR.
The compiler, checker, cache and kmutate are supplied by the environment.
The audit rerun used K 91ed8193 and rustc 1.100.1. The evidence
includes both source pins, the compiler binary digest and rustc version.

* `./check.sh` builds, checks against the committed vectors, runs
  mutations, attempts integration and writes [evidence](evidence.json).
  It exits nonzero on the pinned contract fixture error. It separately
  runs the engine integration targets with the external fixture rebuilt
  by exact_core_link in scratch and restores that fixture afterward.
  Only the pinned run can qualify for rung 3. The default check also
  runs the seeded million-input comparisons against the original Rust
  code in scratch. See [the audit response](AUDIT-RESPONSE.md).
* `./check.sh k` builds both targets with Lean and runs three-arm and
  WebAssembly replay using committed inputs. This stage needs no Rust
  checkout. `./check.sh oracle` regenerates the Unicode tables from the
  selected toolchain and compares the Rust traces byte for byte.
  `./check.sh mutations` tries the eleven review faults and five seeded
  faults per implementation file using the affected tests in each
  copy. Only exact entries in [the equivalence ledger](mutation-survivors.tsv)
  can survive. `./check.sh integrated` uses the library from the K stage.
  It first checks the stock failures. In scratch it disables the K
  calls, requires actual test failures, restores the adapter and runs
  the removed-child regression and unmodified suites.
* `./check.sh generated` uses the native library from `./check.sh k`.
  It runs the million-input Rust comparisons independently of the
  integration gate. The generated run selects the admission scene and
  adds constructors for retained properties in the scratch copy only.
  The harness restores those inputs before the Rust harvest and integration.
  The individual stages write JSON under CARGO_TARGET_DIR/native.
* `./check.sh join` applies the lead’s join recipe to paint, engine and
  native, then verifies, builds and runs the shared source on native64.
  It also joins the fields group for a separate presentation test.
* `./check.sh bench` runs the paired specification encoding workload.
  [Samples](baseline.txt) report times in nanoseconds and buffer capacity
  in bytes. The hardware was shared with other builds.

The adapter directory has 1,436 source lines including its installer.
Other oracle and check sources have 2,951 lines including tests,
measurement, the fixture generator and the runner. Counts exclude
vector data, vendored dependencies and generated bindings. Neither
scaffolding count contributes to ported Rust lines.
