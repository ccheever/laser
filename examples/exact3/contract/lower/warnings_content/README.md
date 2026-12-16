# Content warnings

These are the group interfaces for the warning dispatcher. Coverage tracks
the implemented subset. The dispatcher lends one checked generation until
return. Node, expression, span and UTF-8 ranges refer to that generation.
The caller owns the input and disjoint output storage. K selects occurrences,
builds messages and owns scratch until return. Only a successful prefix may
be published. Discard scratch on capacity refusal and retry with more room.
Nothing survives a trap. The dispatcher owns cross-pass order and the cap.

| Rust item in warnings | K interface | Local owner |
|---|---|---|
| contrast::split_light_dark | cl_warnings_split_light_dark | trimmed ranges and nesting depth |
| contrast::same_light_dark | cl_warnings_same_light_dark | parsed RGBA comparison |
| contrast::dark_accent_fill | cl_warnings_dark_accent_fill | arm walk and contrast |
| counts::count_plural | cl_warnings_count_sites, cl_warnings_count_plan, cl_warnings_count_type, cl_warnings_count_walk, cl_warnings_counts | occurrence arena, scoped Number proofs, frame lifetimes and type requests, literal tests, chosen arms, noun suggestions and ordered unique spans |
| miswiring::names_may_match | cl_warnings_names_may_match | literal chunks and holes |
| miswiring::swipe | cl_warnings_swipe | descendant ids and ordered actions |
| miswiring::navigation_keys | cl_warnings_navigation_keys | route walk and key matching |
| miswiring::navigation_split | cl_warnings_navigation_split | placement and repair |
| miswiring::image_source | cl_warnings_image_source | bare word and repair |
| names::refusals | cl_warnings_names | best label and refused sites |
| parts::round_button_label | cl_warnings_round_button_label | signature and trimmed scalar count |
| parts::empty_state_in_list | cl_warnings_empty_state_in_list | list ancestors |
| parts::summary_card_in_list | cl_warnings_summary_card_in_list | grouped section context |
| roles::Controlled, controlled | cl_warnings_controlled (private arena) | control ids and unplaced expressions |
| roles::applied | cl_warnings_applied | first known token |
| roles::keys | cl_warnings_keys | supplied and descendant keyboard handling |
| roles::button | cl_warnings_button | first nested button |
| roles::dialog_role | cl_warnings_dialog_role | modal exclusions |
| roles::level_without_heading | cl_warnings_level_without_heading | first level site |
| sounds::undeclared | cl_warnings_sounds | media names, joined operands, path patterns and sites |
| states::dead | cl_warnings_states | pending child stack, state reads and first matching row |
| svg::use_foreign_object | cl_warnings_svg | conditional targets, uses and seen sites |
| text_styles::TextStyles, TextStyle | ClTextStyles, ClTextStyle, cl_warnings_style_find, cl_warnings_style_lookup, cl_warnings_style_insert, cl_warnings_style_store, cl_warnings_style_value | ordered span, instance and tag keys, stable slots, optional effective style and job attribute handles |

## What crosses the boundary

See [the projection](NOTES.md) and [the bridge](oracle/adapter/tree.rs).
The caller lends checked syntax, occurrence handles and raw spellings.
K assigns span classes from the original four coordinates with
cl_warnings_span_keys. K chooses the message, occurrence, order, suppression and deduplication
within each operation. The external dispatcher maps numeric diagnostic
IDs to static Rust strings. It owns publication into the outer warning
list. The generated ABI lives in a private Cargo dependency so the
caller can retain its ban on unsafe code.

K collects controlled attributes into a fresh arena when checking a
group with an id. The adapter keeps the expanded view alive until then.
K stores sorted text-style keys as offsets, assigns stable slots and
owns the optional payload rows in caller-supplied storage. Lookups
borrow the key store and one query separately. A live row
contains handles to the job's actual font and layout attributes. The
adapter keeps the original typed objects for borrowed Rust references.
The nodes.rs callback resolves conflicts between reused sites. That is
a separate producer in the elements group.

**Count dependency.** K walks the syntax, stores lexical frames in an
arena and requests a type only for a relevant unresolved hole. K recognizes
direct number, boolean and string holes without a provider call,
checks binary64 literals directly, deduplicates by the enclosing template and
orders messages by the source position of the hole. The visit arena and
inference chain come from [the shared service](../shared/occurrences.lsrk).
K checks visit, scope and generation before reading a hole, and clears
the chain on either exit. The live projection retains sparse argument
and span loans for the type bridge and diagnostic publication. The
[typed walk](count_walk.lsrk) owns push, pop, region and action
state. It checks local references against the active frame, reads the
sealed fact for each visit and derives binding and hole types. The
[syntax consumer](count_syntax.lsrk) supports a full File or the
sparse loan of spans and numbers supplied by the Rust adapter.
The published [component operations](../vendor/contract/types/shared/component_lookup.lsrk)
build the declaration directory and call frames. K resolves bound
identifier holes against it and checks the read set at the exact span.
A [test-only bridge](oracle/adapter/checked_bridge.inc) lends private
metadata from the disposable dependency copy. No reference body is
replaced in contract-types. The [driver](oracle/adapter/count_driver.inc)
still converts K-selected rows into a native Scope for infer on computed
operands that have no checked result. The live Checked argument has no
shared File lease.
That dependency keeps the count row partial. The [minimal case](repro/count-scope.lsrk)
tests one identifier with a missing, numeric or nonnumeric reply.

## Checks

Run `./check.sh` with the parent environment and RUST_TREE pointing to
the pinned Exact3 tree. The driver uses LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, K_PIN and RUSTUP_TOOLCHAIN. Scratch lives
under CARGO_TARGET_DIR/lower_content. Use a fresh target directory when
changing the Rust checkout. Cargo runs offline and locked. The driver
checks the actual compiler commit and rustc version against the environment.
It writes evidence to `$CARGO_TARGET_DIR/lower_content/evidence.json`.
A successful run preserves an existing tracked snapshot. When
the parent removes that snapshot in its private stage, the check
also puts a fresh copy there. The stage checks the pinned schema digest.
A full checkout also checks both upstream schema copies and num/records.lsrk. Record mode puts canonical.tsv and vectors.tsv in scratch as well. Only the
disposable copy receives interception functions or replacement bodies.
Each recorded call contains a complete request and its ordered reply.
Sorting and deduplicating whole calls removes parallel test scheduling
from the corpus. Within a call, repeats and order matter.

| Command | Purpose |
|---|---|
| `./check.sh` | Reharvest, compare with committed visitor and path vectors, run the checks below and the two Cargo suites, write evidence.json |
| `./check.sh k` | Replay the committed corpus on three arms, build with Lean, run Wasm and the native ABI, reject K faults and skipped calls without the Rust checkout |
| `./check.sh mutate sound_walk.lsrk` | Sample a changed file with seed 813. Pilot stops on the first bad reply. Only survivors go to the three-arm check. With no filenames this visits all files. Documented equivalent mutations still give a nonzero exit. |
| `./check.sh styles` | After a full build, compare seeded entry, lookup and ordered range operations with the original Rust TextStyles map |
| `./check.sh bench` | Alternate the prepared path matchers and repeat Rust as a noise control. Columns are pair, implementation, calls, nanoseconds and hits |

Run `python3 -B oracle/wide.py` after a full check to time wide state
and SVG views. The columns are visitor, width, pair, implementation,
nanoseconds and warning count. Prepared times exclude projection.
Run `python3 -B oracle/count_bench.py` after the full check for the
count comparison, including projection and type requests. Set
`WC_COUNT_COMPONENT=1` to measure component identifiers, additions
and local shadowing together. The timer refreshes the Cargo artifacts
for the private type bridge before linking. A separate
process checks malformed rows, capacity and 16,384 live frames. Timings use
the same columns as the matcher. It uses wait4 to measure peak RSS in
separate invocations of each arm with identical prepared inputs.

The implementation uses base snapshot 007. The remaining vendored
dependencies are listed in sources.txt. The lead joins one copy of each
dependency and imports the records from ../types.lsrk. No production K
source or table is generated from the Rust checkout.

The adapter directory contains 886 lines. Other harness sources directly
in oracle contain 3,164 lines, including the installer, constructed
fixtures and replay driver. These counts exclude TSV data, generated
bindings and the top-level check script. Scaffolding earns no coverage.

## Audit details

The K-only command needs rustc for native ABI probes and Node for Wasm.
It reads no Rust tree. The fully linked Rust run compares 256 channel
values with libm 0.2.16 and records differences against platform powf.
No channel can be NaN. The count and role tests preserve input NaN bits
and signed zero. The role predicate follows Rust PartialEq on numeric
operands. There is no NaN-valued floating output on these interfaces.

The default check verifies one ledger owner per assigned path, compares
the 17 base sources with the newest numbered snapshot, and runs the
style and count stress probes. A separate adapter test checks entries
the stock tests can miss. Its calls are recorded under additional_calls.
The text generator compares sound masks, template compatibility and
ARIA token selection against the pinned helpers on one million cases
each. The color generator also checks the fill predicate on each case.
The overlay also logs each complete public warning list and each visitor
result. The check compares multisets keyed by test and operation, retaining
the order, spans, IDs and text inside each result. Each entry gets an
isolated positive control and a second run that discards or alters its
actual K return. The second run must fail an assertion or change the
observed result. A caller returning the original Rust answer in both runs
would fail this check.

The archived kmutate rows are in oracle/km-sample.tsv. The driver checks
oracle/sample.json against the compiler pin, shared and vendored sources,
replay inputs and result ledgers. The Pilot runner builds offline from the
Laser checkout for a new sweep. The ordinary check uses the recorded
sample. See mutation-survivors.tsv for the three equivalent comparisons.
