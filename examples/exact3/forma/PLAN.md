# Forma ownership and file assignments

Revision 3, 2026-12-15. Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Layout erratum 1a renames ParamsIndex.short to short_id because C rejects
the original spelling. Its position, width and meaning remain unchanged.
The lead owns **core**, including grammar. The lexer, budget, cursor,
grammar and formatter are ready for sibling consumers. The color group also owns
parameters and icons. Each of the eleven groups has one writer. The
[launcher manifest](GROUPS.tsv) is in dependency order. Every group can
start against the frozen interface. With no independent writers currently
assigned, the lead claims one eligible open group at a time. A landed writer
retains its directory. The union of the eleven per-group coverage tables
must equal the complete 76-file pin, with no duplicates.
The lead alone edits types.lsrk, the group assignments, runner, vendor snapshots and
root documents. Other writers work exclusively under `<group>/`, including their
`check.sh`, `oracle/`, `coverage.csv` and `NOTES.md`. The lead runs these checks
in order and joins the production sources. Keep Rust tests and fixtures unchanged. Their assignment below
identifies the writer responsible for replay, including cross-group tests.

## Frozen shared layouts

[types.lsrk](types.lsrk) is the only shared declaration file. This is a
layout contract, separate from evidence of implemented behaviour. Use one
declaration per name. Private representations with an invariant stay inside
their owning module. A public row is data to validate, never a capability.
Use sibling imports for public integer records. Stage files as siblings in scratch. For example,

```text
from "types.lsrk" import FormaScan
```

Import the same declaration in each consumer. The cross-module check
passes each record as an argument on native and Wasm with compiler update 3. Sums use a tag in Rust declaration order
from zero, with payload fields in the same row. The comments identify the
tags. Zero inactive fields. Use the named payload row ID for a compound
variant and the scalar field for a number. Store raw float bits, never
a conversion through a float for codec traffic. Flags are 0 or 1.
The numeric width of byte totals and credit is u64. Use u32 for row IDs,
indices, byte offsets within one slice and lengths. No persisted usize.

A string ID indexes FormaText in the owner's validated UTF-8 byte store.
A sequence ID indexes FormaList in the owner's ID store (start, count).
Elements of that range are IDs in the field's element table or scalar
indices. Maps and sets keep their reference order, with a separate lookup
index. Tuples use Pair or Triple rows, or nested pairs for longer products.
Optional IDs use 0xffffffff for None, so an empty sequence can be present.
Optional full-width numbers use a separately addressed number slot.
Locations are one-based as written. IDs cannot outlive the owner. Copy into
the destination tables with remapped indices when lifetimes differ.

A call shown below is a logical signature. In joined code pass the owning
tables as explicit Arena arguments, edit only the destination and work
state, use u32 IDs for row inputs and Slice[u8] for source strings.
A fallible operation returns FormaResult with status, completed item count,
remaining credit, root ID and diagnostics list ID. Only the owner exposes
an ABI. Export a status u32 and copy the remaining result fields to
`edit result: Slice[u64]` in that order. Scalar predicates return bool.
The core scans and iterators use the direct signatures in their K files.
No references into an input or callback survive a return.

Use native imports for regular builds. Two native consumers imported
all 104 declarations and read all 377 fields in one graph. Import only
the names actually used. A separate two-file experiment emitted a
native static library and ABI, and a three-file test also passed Pilot.
The combined runner retains a flat build to share the explicit target
verification, single ABI, replay vectors and mutations. For the shared ABI, owner backends and replay builds,
assemble only the needed closure in scratch. Explicit targets and
integer record arguments now also work with sibling imports. Put types once, then vendored dependencies
in their provider order, then the groups in the order below, then the
entry or test. Remove resolved sibling import lines and lower visibility of
shared rows for single-file builds as needed. Keep all Forma globals
prefixed Forma, FORMA_ or forma_. Stage a single implementation of each
helper. Do not join duplicate vendor trees. See LLP 0040.001.000
[on module boundaries](../../../llp/0040.001.000-native-record-imports.rfc.md#what-can-cross-a-file-boundary).

## Publication, charge and cleanup

* **FormaSource** owns validated bytes, physical offsets, words and parsed
  declarations. Grammar publishes one complete Design or ordered refusals.
  Formatting owns its scratch and publishes an independent text. Scan
  descriptors into borrowed input expire with the call. The caller owns
  the subset cursor, which advances one pick without building the power set.
* **FormaCheck** borrows design, params and vocabulary. It owns preflight,
  names, DFS frames, tuple digits, inherited kinds, memo, influence and
  per-tuple reads. Scope requests use a stack of token and tuple IDs.
  Value evaluation can request a name or colour and resume with its value
  or error. This breaks the recursive calling cycle. Trace belongs to
  the current dynamic check, restored on exit. **FormaFolding** takes
  the completed design, checked values, icons, warnings, dials and fallback
  rows together. Its readers borrow them. An IR writer publishes its own
  bytes. **FormaCache** retains independent copies of at most four results
  including refusals, compares design, vocabulary and trace in full and
  releases the least recent at eviction and all rows at session end.
* **FormaEdit** owns source lines, indices, staged ops, inverses and
  verification. Publish Edited after the full batch and recheck. Discard
  staged changes on refusal. **FormaTransaction** owns the file set,
  retention, synthetic values and checked diff. Publish one Planned
  result after all files succeed. History holds independent preimages,
  conflicts and inverse operations until revert or release.
* **FormaExchange** owns one outer budget, depth and overspend flag,
  source bytes, ordered JSON trees, scopes, aliases, roles, winners and
  marks. Nested work shares remaining credit. Charge before expansion or
  copying. Spending the last unit succeeds. A failed charge consumes
  the remainder. Publish one ordered Import or diagnostics after landing.
  Export builds independent context trees and digest. Reimport holds the
  baseline, current folding and candidate batch only through settlement.
  Drop all staged trees and indices when the job exits.
* **FormaFile** drives the host through numbered requests. Read, check,
  offer preimage and candidate to the journal or app, inspect metadata,
  reject nonregular targets, re-read even on no change. For a change
  request exclusive temporary creation, permissions, write, sync,
  preimage comparison and rename in that order. Remove only a temporary
  created by this job on failure or cancellation. Publish on success.
  Rust performs individual requested operations and forwards completions.
  Reject stale job or serial numbers. Compare failures with tests/file.rs.
* Each owner reserves all fallible storage before committing a new root.
  Refusal leaves old publications live and reports the work already
  charged. Cancellation releases unpublished storage and outstanding
  resources. Retry with a new job identity. On a trap discard the job
  with unknown charge. A released ID never identifies a fresh job.
  These ownership rules follow [LLP 0041](../../../llp/0041-before-parallel-ports.research.md#parallel-handoff).

## Dependency order

Each file is relative to rust/forma. Run your group check from the
group directory. In a lane, source its lane-env.sh. For a portable
checkout, use the caller's RUST_TREE, CARGO_TARGET_DIR, LASER,
LASER_LEAN_CHECK and LASER_CACHE_DIR. The lead runs the check from
a scratch mirror. Production .lsrk files under your
group are included in lexical path order except oracle, tests, fixtures
and vendor directories, test_* files and smoke.lsrk. For any other order
or selection, list your production modules in JOIN.txt, one relative path
per line. Do not list types.lsrk or a copy of core. Supply private helper
files once, with group-specific prefixes. Put shared layout requests
under `## For the lead` in your NOTES.md. See [lead answers](LEAD-NOTES.md).

Each group can use the public names in the table. Groups can develop against frozen
rows and Rust vectors immediately. Dependencies govern the integrated
build. A runner invokes the appropriate Rust test binary unchanged, even
when several writers cover different modules in that binary.

| Writer | Needs | Lines | Exclusive Rust scope | K interface and responsibility |
|---|---|---:|---|---|
| core | — | 1682 | `src/lex.rs`, `src/selectors.rs`, `src/budget.rs`, `src/syntax.rs`, `src/component.rs`, `src/fmt.rs`, `tests/it/fmt.rs` | Name and line scans, subset cursor, nested import credit. `forma_is_name(s)`, `forma_lines(src, edit rows)`, `forma_subset(n, size, first, edit pick)`, `forma_spend(edit state, amount)`. Parse and own Design, component blocks and locations. Format with comment positions. `forma_parse(src)`, `forma_format(src)`. |
| values | core | 2696 | `src/css.rs`, `src/residual.rs`, `src/measure.rs`, `src/motion.rs`, `src/shadow.rs`, `src/typeface.rs`, `src/tokens.rs`, `tests/it/parity.rs` | CSS items and bounds, scalar and composite values, length residuals, runtime descriptors. `forma_css(op: 0, s: text)`, `forma_value(op: 40)`, `forma_family_names(value)`. Request named and colour operands through the fold stack. |
| color | core values | 1884 | `src/color_fn.rs`, `src/fold.rs`, `src/params.rs`, `src/icon.rs` | Colour functions, role and platform fallback pairs. `forma_color(items, scope)`, `forma_folded_css(value)`, `forma_half_clip(half)`. Resolve names through scope events. Param and icon aliases, indices and diagnostics. `forma_params_laid(design, params)`, `forma_icon_check(icons, tokens)`. |
| check | core values color | 3390 | `src/bound.rs`, `src/check.rs`, `src/check/fold_tokens.rs`, `src/check/inherit.rs`, `src/check/pairs.rs`, `src/check/scope.rs`, `src/checked.rs`, `src/trace.rs`, `src/check/influence_tests.rs`, `tests/inherited.rs`, `tests/it/limits.rs`, `tests/it/limits_counts.rs`, `tests/it/limits_walks.rs` | Preflight, recursion, tuple selection, memo, dependency edges, trace and four-entry cache. `forma_preflight(design)`, `forma_check_tokens(design, vocab, traced)`, `forma_cached(design, vocab, traced)`. Drive value requests and cache lookups here. |
| folding | check | 1377 | `src/lib.rs`, `src/ir.rs`, `tests/it/common.rs`, `tests/it/corpus.rs`, `tests/it/expected.rs`, `tests/it/pair.rs`, `tests/it/main.rs` | Public pipeline, diagnostics, warnings, folding projections and IR. `forma_check(src, vocab)`, `forma_check_design(design, vocab)`, `forma_folding_ir(folding)`. Supply diagnostic text helpers to all groups as independent leaves. |
| edit | folding | 4317 | `src/edit.rs`, `src/edit/batch.rs`, `src/edit/declarations.rs`, `src/edit/params.rs`, `tests/it/edit.rs`, `tests/it/edit_params.rs`, `tests/it/limits_sweep.rs` | Staging document, declaration lookup, batch and inverses. `forma_apply_all_with(src, ops, vocab, params)`, `forma_undo(src, inverse, vocab)`. |
| transactions | edit | 1908 | `src/session.rs`, `src/history.rs`, `src/file.rs`, `tests/file.rs` | Transaction, retention, diff, history and host requests. `forma_plan(files, ops, vocab, undo, synthetic)`, `forma_history_revert(old, new, now)`, `forma_file_step(job, completion)`. |
| exchange | edit | 3527 | `src/import/mod.rs`, `src/import/engine.rs`, `src/import/kinds.rs`, `src/import/landing.rs`, `src/import/reach.rs`, `tests/it/import_kinds.rs` | Shared import records, CSS reader, names, role analysis, reconciliation, landing. `forma_import_css_read(css)`, `forma_assemble(decls, names, themes, literal_kind)`, `forma_import_reconcile(design, axes, owned, tokens)`. Pass dial marks to export group as a separate final step. |
| themes | exchange | 4520 | `src/import/astryx.rs`, `src/import/shadcn.rs`, `src/import/tailwind.rs`, `tests/it/import.rs`, `tests/it/scale_css.rs` | CSS and package readers with scoped winners and ordered offers. `forma_import_shadcn_import`, `forma_import_tailwind_import_with`, `forma_import_astryx_import` return Import. |
| dtcg | exchange | 3972 | `src/import/dtcg.rs`, `src/import/dtcg/kinds.rs`, `src/import/dtcg/plan.rs`, `src/import/dtcg/resolve.rs`, `src/import/dtcg/pen.rs`, `tests/it/import_pen.rs` | Ordered JSON, source resolution, tuple, alias and type indices. `forma_import_dtcg_import_with`, `forma_import_dtcg_pen_import_within` return Import. |
| export | exchange dtcg | 5342 | `src/export.rs`, `src/export/refs.rs`, `src/export/reimport.rs`, `src/export_batch.rs`, `src/export_dials.rs`, `src/export_kinds.rs`, `tests/it/export.rs`, `tests/it/export_dials.rs`, `tests/it/scale.rs` | Context trees, digest, marking and whole reimport decisions. `forma_export_dtcg(folding, vocab)`, `forma_import_marks_of(current, ops, vocab)`, `forma_export_reimport_against`. |

The three theme imports take source, prefix, design and vocabulary.
DTCG takes ordered file pairs in place of source. Pencil takes file,
text, prefix, design, vocabulary and limit. Reimport takes incoming,
optional explicit baseline, kept baselines, current text and vocabulary.
All return Import or diagnostics. The working order separates reading,
judgement and publication so the same edit, checker and budget can serve
every path. Keep the scale, refusal, inverse and cancellation cases in
the differential workload. The file counts use the brief's convention,
including a trailing empty line for a final newline.
