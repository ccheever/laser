# Forma export

This group owns the nine paths in [coverage.csv](coverage.csv). The table
below lists the logical interface and the calls used in the joined build. The ledger records implemented scope.
Use `./check.sh` with the environment in [PORTING.md](../../PORTING.md).
Use `./check.sh bench` for paired context name decoding times and peak RSS.
The workload uses the same UTF-8 inputs and consumes all pairs and side tags
on both implementations. Compare elapsed nanoseconds per corpus pass and
keep the raw samples, including a second Rust run as a noise control.

| Rust item | K entry or layout | State and lifetime |
|---|---|---|
| export::MARK, BASELINES | FORMA_EXPORT_MARK, FORMA_EXPORT_BASELINES | Immutable UTF-8 bytes |
| export::Context, contexts, modes | FormaContext, forma_export_contexts, forma_export_walk | Export owns the tuple directory and ordered axis values |
| export::branch, source | forma_export_branch | Borrow token and modes, return first most specific eligible row |
| export::colour_side | forma_export_host, forma_export_colour, forma_export_literal | Borrow folded pair and vocabulary, write independent colour object |
| export::dtcg | forma_export_walk, forma_export_token, forma_export_tree, forma_export_dtcg, forma_export_pretty | Export owns token trees, header, conversion descriptions, digest and diagnostics |
| export::is_own, digest | forma_export_context_map, forma_export_metadata | Read exchange JSON, publish recognition or digest |
| refs::ByContext, flatten, source_tokens, tokens_by_context | forma_ex_flatten, forma_ex_expand, forma_export_tokens | Resolver owns context order, reference stack and paths, shares import work |
| refs::header, named, context_map | forma_export_header, forma_export_named, forma_export_context_map | Borrow JSON tape or context bytes, publish ordered axis pairs and scheme |
| reimport::Modes, reimport, reimport_against | FormaList of pairs, forma_export_choose, forma_export_baseline, forma_export_explicit, forma_export_plan, forma_export_proposals, forma_export_narrow, forma_export_verify_colours, forma_export_schedule, forma_export_places, forma_export_place, forma_export_reimport_against | One job holds incoming, explicit or selected baseline, current folding, accepted and refused batches until settlement |
| export_batch::Judged, judged | FormaJudged, forma_export_judge, forma_export_blame, forma_export_recipients | Batch owns pending member IDs and ordered refusals, updates text and folding together |
| export_batch::Planned, Taken, rounds, settle_alone | FormaBatchPlanned, FormaTaken, forma_export_rounds, forma_export_iteration, forma_export_settle | Settlement keeps per-member pin counts and retry state through checker replies |
| own_digest | forma_export_own_digest | Scoped budget, optional digest or expansion diagnostic |
| import::DialChange, Impact, Pin | FormaDialChange, FormaImpact, FormaPin | Result owns dial, value, from and impact lists, before and after CSS per token and tuple, pin conditions and followed names |
| export_dials::Candidate, token, candidate | FormaCandidate, forma_export_candidate | Candidate owns token, dial and proposed colour |
| export_dials::Literal, Fallback, Dialed, dials | FormaFallback, FormaDialed, forma_export_dials, forma_export_movement, forma_export_dial_reply, forma_export_fallback | Decide joint movement before asking for literals, retain refused and reported members separately |
| export_dials::read_css, alike | forma_export_read_css, forma_export_alike | Borrow CSS and compare linear components and alpha |
| export_dials::Lasts, last_by_name | forma_export_directory | Borrow resolution, last token wins within each context |
| export_dials::marks, import::marks_of | forma_import_marks_of, forma_export_operands, forma_export_impacts | Borrow ops and folding, own impact and pin lists |
| export_kinds::ROOT_PX, Written, written | FORMA_EXPORT_ROOT_PX, FormaWritten, forma_export_written | Own type, value and exact extension including omissions and losses |
| export_kinds::read, alike, reimport_ops | forma_export_read_kind, forma_export_json_alike, forma_export_kind_target, forma_export_kind_ops, forma_export_validate | Read changed tuples, retain baseline spelling and produce checked edits |

Shared declarations live in ../types.lsrk. The transfer caller owns scratch
loans. Only a complete prefix may be published. Discard a short attempt and
retry from original inputs and credit. A trap discards the job with unknown
charge. No pointers survive a call. The ledger distinguishes Rust work from K
even where a Rust caller uses one K decision inside a larger Rust operation.

## Ownership at the boundary

The record names identify the shared logical layouts. The flat library
takes byte tapes and typed work slices. The public operation names in
the plan span multiple calls. In particular, the last call of reimport
consumes a batch judgement. See [NOTES.md](NOTES.md) for its earlier
phases. No source traversal, sorting or JSON generation occurs at build
time. The adapter edits only a disposable copy of the pinned Rust source.

The native driver loans K buffers, projects checker records and callbacks
and reconstructs Rust values. It holds the actual Design, Folding, text,
operation and diagnostic payloads between calls. K controls token and
context traversal, partial writes, reference stacks, credit accounting,
grouping, selection, numeric comparisons, trial order, refusal recipients,
pins, fallback and result counts. Callback results go through the joined
checker, edit, exchange, budget, colour and values providers. The application
still enters these phases through the Rust API. The group does not provide
a stand-alone CLI or implement the general DTCG importer.

## Audit scope

The coverage table separates the evidence rung from source ownership.
Only refs.rs has complete ownership at this boundary. Five source rows
have integrated K implementations and retain the Rust work listed in their
notes. All three test files are replayed. Line totals count newline bytes.

The generated-input check uses stock private functions and the same K
bindings as the replay. Each named comparison runs a million times.
The seed, counts, and ABI returns are in the generated report. For curve
results two NaNs compare equal by class. Other floats compare by bits,
including signed zeros. Text inputs use valid UTF-8 where Rust takes
a string. The raw context decoder also receives every leading byte.

The integrated checker builds an ordinary public API caller and a separate
substitution for each public entry in the six sources. The substitute takes
the stock program's answer on stdin and must fail the missing-return check.
An independent fault changes the K answer after a successful call. The
observable Rust result must change as well. Runtime traces distinguish the
unmodified suites from supplemental public calls. The controls touch only
scratch bindings and examples.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR
in the environment. Supply RUST_TREE and RUSTUP_TOOLCHAIN for the reference
checks. Cargo runs offline and locked. The published Rust fixture and the
reference workspace are read-only inputs. The group check writes under
CARGO_TARGET_DIR. Run from this directory in an extracted Laser archive.

| Command | Effect |
|---|---|
| ./check.sh build | Build native and Wasm for the full provider graph with RUST_TREE unset. Results go under forma-export-build. |
| ./check.sh | Compare fresh Rust observations with the committed vectors, run generated comparisons, replay, targeted faults, Wasm, integration and controls. Write forma-export/evidence.json. |
| ./trace.sh | After the check, instrument a separate copy of the emitted C and require a successful replay and entry to every K implementation function. The output is forma-export/reach/reach.json. |
| ./check.sh harvest | Write new oracle bytes under forma-export/source/export/oracle. |
| ./check.sh audit recorded | Check the input hashes, recorded faults, results and explanations. |
| ./check.sh audit reconcile | Rerun only the named changed module with kmutate, seed 1, at most 40 faults and two jobs. |
| ./check.sh audit collect | Combine available per-module results under forma-audit-export for review. |
| ./check.sh bench | Write nine paired observations to forma-export/baseline.json. |

The scaffolding consists of 865 lines of Rust oracle and benchmark code,
1,068 lines of Rust adapter templates, 778 lines of Python and 986 lines
of K replay and boundary tests. These counts exclude generated bindings,
shared provider codecs, copied Rust declarations, recorded vectors and the
shell launchers and the separate trace driver. No scaffolding contributes ported source lines.
