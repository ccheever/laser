# Forma export

This group owns the nine paths in [coverage.csv](coverage.csv). The table
below specifies the target interface. The ledger records implemented scope.
Use `./check.sh` with the environment in [PORTING.md](../../PORTING.md).
Use `./check.sh bench` for paired context name decoding times and peak RSS.
The workload uses the same UTF-8 inputs and consumes all pairs and side tags
on both implementations. Compare elapsed nanoseconds per corpus pass and
keep the raw samples, including a second Rust run as a noise control.

| Rust item | K entry or layout | State and lifetime |
|---|---|---|
| export::MARK, BASELINES | FORMA_EXPORT_MARK, FORMA_EXPORT_BASELINES | Immutable UTF-8 bytes |
| export::Context, contexts, modes | FormaContext, forma_export_contexts | Export owns the tuple directory and ordered axis values |
| export::branch, source | forma_export_branch | Borrow token and modes, return first most specific eligible row |
| export::colour_side | forma_export_colour | Borrow folded pair and vocabulary, write independent colour object |
| export::dtcg | forma_export_dtcg | Export owns token trees, header, conversion descriptions, digest and diagnostics |
| export::is_own, digest | forma_export_metadata | Read exchange JSON, publish recognition or digest |
| refs::ByContext, flatten, source_tokens, tokens_by_context | forma_export_tokens | Resolver owns context order, reference stack and paths, shares import work |
| refs::header, named, context_map | forma_export_header, forma_export_named, forma_export_context_map | Borrow JSON tape or context bytes, publish ordered axis pairs and scheme |
| reimport::Modes, reimport, reimport_against | FormaList of pairs, forma_export_reimport_against | One job holds incoming, explicit or selected baseline, current folding, accepted and refused batches until settlement |
| export_batch::Judged, judged | FormaJudged, forma_export_judge | Batch owns pending member IDs and ordered refusals, updates text and folding together |
| export_batch::Planned, Taken, rounds, settle_alone | FormaBatchPlanned, FormaTaken, forma_export_rounds | Settlement keeps per-member pin counts and retry state through checker replies |
| own_digest | forma_export_own_digest | Scoped budget, optional digest or expansion diagnostic |
| import::DialChange, Impact, Pin | FormaDialChange, FormaImpact, FormaPin | Result owns dial, value, from and impact lists, before and after CSS per token and tuple, pin conditions and followed names |
| export_dials::Candidate, token, candidate | FormaCandidate, forma_export_candidate | Candidate owns token, dial and proposed colour |
| export_dials::Literal, Fallback, Dialed, dials | FormaFallback, FormaDialed, forma_export_dials | Decide joint movement before asking for literals, retain refused and reported members separately |
| export_dials::read_css, alike | forma_export_read_css, forma_export_alike | Borrow CSS and compare linear components and alpha |
| export_dials::Lasts, last_by_name | forma_export_last | Borrow resolution, last token wins within each context |
| export_dials::marks, import::marks_of | forma_import_marks_of | Borrow ops and folding, own impact and pin lists |
| export_kinds::ROOT_PX, Written, written | FORMA_EXPORT_ROOT_PX, FormaWritten, forma_export_written | Own type, value and exact extension including omissions and losses |
| export_kinds::read, alike, reimport_ops | forma_export_read_kind, forma_export_json_alike, forma_export_kind_ops | Read changed tuples, retain baseline spelling and produce checked edits |

Shared declarations live in ../types.lsrk. The transfer caller owns scratch
loans. Only a complete prefix may be published. Discard a short attempt and
retry from original inputs and credit. A trap discards the job with unknown
charge. No pointers survive a call. The ledger distinguishes Rust work from K
even where a Rust caller uses one K decision inside a larger Rust operation.

The Rust oracle and benchmark contain 224 lines. The adapter templates contain 173 lines. Both are scaffolding.
