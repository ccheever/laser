# Vocabulary port under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Frame notes

[observed] The inherited frame slice passed 156 differential tests and two
loan checks with the current compiler. Changing each lookup separately
broke the expected vector. The integrated command has to preserve the
difference between a missing suffix and a refusal. Zero bytes is unambiguous
here because none of the pinned keys has an empty description.

[inferred] Keep explicit checked byte loans and the caller's reusable
2,048-byte scratch. The Rust comparator copies borrowed static text into
the same capacity. The original Rust lookup alone needs no scratch. K
validates bytes on entry and pays for an ABI call per key. Compare
alternating pairs and their range as an exploratory baseline only.
A repeat that crosses parity cannot justify adoption.

The lane prohibits independent review. Astra 6.3, Fable and Neon seats
remain open. This assessment is the author's. No syntax change proposed. The cross-file edit support in compiler
update 6 does not require widening private writer invariants. Keeping the
join also preserves local certification for the vendored validators.

[observed] [Raw pairs](oracle/frames-bench.txt) show a regression in
all six pairs. Both sides wrote 4,339,000 bytes per batch. This loop
includes key traversal. Neither operation allocates a heap result.

## Guides

[observed] Pattern summary failed the Lean cutpoint gate with a counted
loop nested inside a line scan. A forward sentence scan built. An early
three-arm replay reported “FAIL test_cli_concept_396” and 818/819 passed.
The last haptics alias is literally `sensoryFeedback,`. Using the two
byte separator retained the comma and passed the previously failing
case. Keep that spelling. No Rust comparison was edited.

[inferred] Offset tables fit read-only guides better than the long-lived
owners in directory and layout_graph. K can return the canonical name
beside the text without pinning caller memory. The K constants hold
the sections and aliases at the pin. They are a static snapshot, so a
guide edit requires refreshing the table and rerunning the oracle.

## Roster and card

[observed] The 144 roster and card vectors include every signature,
the whole collection, individual lookups, misses and the complete
12,243-byte card. Each of three edits to the optional argument,
method receiver and operations heading failed. The grammar cells and
first-occurrence intrinsic index are static K data. K identifies each
row's call spans at run time, handles methods and optional tails,
and produces ordered entry fields. Card prose, example fences, parts and
tag lines are indexed declarations. The tests recipe supplies the steps.
The syntax dependency supplies method membership and idiom messages.
Its two-space indentation is normalized during the join only.

[inferred] Prefer one operation publishing the card to a host loop over
rows. The shared types use IDs, so no shared record import is needed for
a byte writer. Indexed data avoids repeating the scan of the Markdown
section on every call. A performance study needs a Rust implementation
with the same index in addition to the shipping Rust baseline.

## Command, catalogue and integration

[observed] The K command resolves a name before emitting an entry.
Event records take precedence. It handles vendor prefixes, refusals,
style aliases, name suggestions, guide deduplication, text spacing,
JSON key order, escaping and application exit status. Unix argv uses
no interior NUL. K computes cumulative stream ends so the host can
interleave refusals with later output. Capacity failure publishes
sizes only. A short metadata loan must first be replaced with either
three words or the full schedule capacity.

The first native replay disagreed on eight results. The reverse index
alone missed direct spellings such as `loading`, `:active color` and
`::placeholder color`. Also, `resize` is a style with an extra handler
signature involving DOMRectReadOnly. Nine direct-only declarations and
the handler repaired the comparison without changing the list or the
reference. The first test-adapter compile failed with E0425 on HELP.
The unit tests read that static operations fixture independently, so
the test-only adapter now exposes the original include.

[observed] Static K data includes plan signatures, grammar cells, guide
documents, source-order type, command, style, tag, part, property and
event declarations. The pinned Exact3 inputs include contract types,
kernel style, lower, syntax, exact-plan and the docs. The inventory
reader in oracle/declarations.rs is authoring scaffolding. No K build
translates Rust or uses the recorded answers. The missing catalogue
projections are local in catalog.lsrk, carddata.lsrk, roster.lsrk,
guides.lsrk and hints.lsrk. The hand-written JSON serializer in
writer.lsrk and elements.lsrk implements the vocabulary's string, array,
object, Boolean and null output. It does not implement general serde.
Base snapshot 006 supplies scalar validation, case mapping, decimal
digits, byte search and cursor helpers. The syntax and lower vendor
sources are unchanged. Mutable writers and private record arguments
stay within a joined source. The no-allocation check required the text
helper body there too. See BLOCKERS.md for the reduced case.

[observed] The three-way replay has 4,368 passing tests. It includes
3,233 commands, 8 private section projections, 6 additional checks for
the command and its helpers, 819 guide cases, 144 function and card
cases, and 158 frame tests. Native also compares interleaving against
the original print order. A redirected adapter returning success
without K was refused on two probes. The harness also rejected all
15 single-entry bypasses of the function and private card and concept
adapters. The unmodified probes compare against the original modules. Wasm passes all command vectors.
Both full builds record 2,070 approvals and 1,052 residual checks.

The generated run supplies one million inputs to each of twelve byte
readers plus the 128 invalid high single bytes to each. The reference
function and concept maps come from the original iterators. The generator
compares returned bytes, misses and short storage. The original Concept
requires a static document, so only the generator retains its synthetic
test strings until exit. The command generator stresses argument
classification and early return. One iteration in 1,024 omits the
trailing help or invalid flag. This does not amount to a million deep
catalogue walks. The full all-name and JSON outputs are checked separately.

[observed] The seeded tests reject 16 deliberate source changes. The
kmutate pass sampled one additional change per implementation file.
Exact-size frame loans, explicit offset counts, hit-slop, contextmenu,
transposition and JSON symbol cases exposed surviving changes. The
only remaining equivalent mutation is in mutation-survivors.tsv.
This bounded sample cannot rule out other survivors.

## Experimental timings

[observed] Times below are the median wall time of a batch in milliseconds.
The ratio is the median of the paired K time divided by Rust time.
The interval is a descriptive percentile bootstrap of that paired
median, 20,000 resamples with seed 1014. Run python3 oracle/timings.py
on the [frame](oracle/frames-bench.txt) and [command](oracle/commands-bench.txt)
raw samples. Order alternates within pairs on the shared machine.

| Batch | Pairs | Rust ms | K ms | Ratio | 95% interval |
|---|---:|---:|---:|---:|---:|
| 500 passes over the frame keys | 6 | 0.741 | 1.964 | 4.027 | 2.428–4.758 |
| 30 card renders | 8 | 24.020 | 1.507 | 0.100 | 0.050–0.145 |
| 30 mixed JSON lookups | 8 | 63.527 | 3.273 | 0.054 | 0.031–0.116 |
| 3 full JSON catalogues | 8 | 12.317 | 3.858 | 0.536 | 0.284–0.678 |

[observed] Each frame arm copies into 2,048 bytes. K/Rust frame
pairs ranged from 1.79× to 4.80×, so the timing uncertainty is substantial. In-process
command timings use the original Rust bodies and K through the same
captured stream interface. Both use optimized code. The Rust profile
disables LTO for rlib linkage. Each adapter starts with 17,408 bytes
for the streams, a packed argument vector and 16 + 8 × argc metadata
bytes. Full JSON requests 420,955 stdout bytes and retries. Captured
stdout capacities were 12,243 / 12,243 bytes for card, 8,192 / 5,970
for lookup and 522,240 / 420,955 for catalogue (Rust / K). These are
specific allocation sizes. They exclude other transient allocations,
the K constant image and process RSS.

[inferred] The immutable K index avoids work the shipping Rust module
performs per invocation. That difference could account for much of the
command advantage. An equally indexed Rust command, a shipping LTO
build, allocation peaks and end-to-end process costs remain unmeasured.
Do not infer adoption parity. Keep Rust. Profile lookups, style value
searches and the catalogue sizing retry together in a separate pass.
No new language feature is needed for this slice. Independent reviewers
were excluded by the brief. This research remains an unaudited draft.

## Integration outcome

[observed] On the final pin the full Rust and adapted builds returned
101 with exactly the same failing case names, six failing targets
and the same single stack overflow. All 19 dependent cases passed.
Capturing again through the adapted binary reproduced the entire argv
multiset. The six local assertion failures reproduce on stock. See
[the report](REPORT.md) for denominators and [the blockers](BLOCKERS.md)
for observed errors. The evidence keeps the failed target even after
the supplementary case runs. Neither a matching failure list nor a
fast command is evidence of a green integration.
