# Pages audit response

The independent review covered aa1a78cb3. These repairs use Laser
2f0700f0, rustc 1.100.1 and the original Exact3 fa6a2bcc tests.
[Coverage](coverage.csv) keeps the generic map and index partial.
[The receipt](evidence.json) records the two full suite failures.
Rung 3 and independent confirmation remain open.

## F1. End of a partial field

I added both reported inputs and every short prefix of an Entity row
in [the edge replay](oracle/edges.lsrk). The old decoder failed these
tests on all three arms. Two older assertions had encoded the same
mistake for a one-byte count and a three-byte key. Reader::take reports
the **end of the byte slice**. [The decoder](canonical.lsrk) now returns
that position for a short count, key, generation or value. Other errors
retain their own positions. K also produces the actual Display text
of the pinned codec for all three error classes.

[The seeded client](oracle/decode.rs) runs in check.sh against the
original Rust library and directly calls the exported K decoder.
Each of u32, i32 and Entity keys is paired with both u32 and unit
values. Each layout receives 1.2 million cases. Seeds and per-layout
counts are in evidence.json. The corpus is generated independently
of the reviewer's corpus.

| Result | Matching inputs |
|---|---:|
| Accepted | 2,019,370 |
| Partial field | 2,041,115 |
| Impossible count | 1,672,526 |
| Nonascending key | 1,466,989 |

The comparison checks consumed length, re-encoding, cached and uncached
digest, refusal kind, offset and text, absence of published roots on
failure and pool balance after every case. Failure reports include
layout, seed, ordinal and bytes.

## F2. M3 and stale root reuse

The root reuse test retains a one-entry directory, frees its clone and
forces the same descriptor slot to be reissued. It checks that the old
handle has the invalid length sentinel, cannot release the live clone,
and leaves its replacement at length one. Releasing both live handles
must balance the pool. The root_serial mutation removes the serial
comparison and must fail this named test.

## F3. M1 and the canonical empty map

The empty decode test checks a zero count without a payload. It
requires success at byte four, zero entries and successful cleanup.
The empty_decode mutation changes the guard from greater-than to
greater-than-or-equal. [The focused runner](oracle/mutate.py) requires
a failed runtime assertion in the named test for each seed. M1, M3
and both restored field-start errors failed their named tests on all
three arms. Failure
to find source text does not count. The sampled sweep exposed three
more decoder gaps. Signed sort-word spelling, a destination one byte
short and an undersized loan for empty roots now have direct vectors.

## F4. Retained edits

[Key tickets](oracle/adapter/index.rs) and [block bindings](oracle/adapter/blocks.rs)
now use [shared chunks](oracle/adapter/loans.rs). Each u32 address
selects eight four-bit digits. At most eight arrays of sixteen cells
detach per changed address. A clone shares the top pointer. The typed
payload copies only for the leaf that K requests. K owns tree shape,
retention, key recycling, row edits, comparisons and copy decisions.
Rust supplies the generic storage and reference lifetimes. The backing
arrays are outside the logical page counter. This is why both generic
sources stay partial.

[The retained client](oracle/retained.rs) measures actual allocator
traffic in release. Each trial keeps 200 snapshots alive while adding
one entry per edit, then checks all the earlier snapshots. The gate
compares allocation growth at 1,000 and 64,000 entries for both sets
and maps. [Raw measurements](retained.csv) also include 4,000 and
16,000 entries. See [research](research.md) for timing and limits.

## F5. Silent fallback

[Temporary instrumentation](oracle/adapter/trace.py) records a return
after a successful generated FFI call. The paging filter must observe
[54 distinct functions](oracle/adapter/probe.txt) across the original
tests, including both Store exports. The check stops if a required
function is absent. A compile or link error also stops the check with
the first diagnostic.

[The same client](oracle/dispatch.rs) runs against stock and linked
release libraries. Both must yield identical answers. Each of the 28
operations has its own [required calls](oracle/adapter/dispatch.txt).
The [negative control](oracle/adapter/compare.py) checks the complete
stock execution and substitutes its result trace one operation at a
time. Each omission has to be detected at that operation. The probe
tests execution. Differential tests and mutations separately check
that the results matter.

I also restored the original paged.rs, paged_index.rs and
paged/stream.rs in the trial overlay and ran the same unmodified
paging filter. All 57 tests still passed. Only five Store-related
exports were observed and probe.py rejected the other 49 missing
returns. This reproduces the original bypass independently of the
client comparison.

## F6. One owner per row

The merge at f871cbfb9 includes the lead's removal of the duplicates.
I found exactly one occurrence of each of the 13 paths in all Exact3
coverage tables. The receipt writer checks the parent and sibling
ledgers and verifies the source lengths against RUST_TREE. No lead
files were edited here.

## Other checks and limitations

I reran kmutate on all 16 implementation files and the projection.
[The sample](mutation-sample.tsv) has 600 refusals in 614 production
mutations and 40 in 40 projection mutations. The 14 survivors match
[the equivalence table](mutation-survivors.tsv) by file, line and
replacement. The last entry in that table concerns an earlier block
sample. The native runner treats traps and nontermination as refusals.

The group has no private vendored base files or entries in STALE-BASE.
It uses the lead's shared Data prelude. The Store fixture now uses
the separate gc_projection_ symbol prefix requested by the lead.
The archive check found 107 and 10 disjoint global definitions on
macOS. The 179-source combined core build also passed Lean verification
and release builds on native64 and Wasm32 with 6,248 of 11,330 sites
approved on each. Linux execution remains for the cross-host audit. The K build
works without RUST_TREE. Both generated K vector files are committed
and compared during the full check. There are no handwritten serde
derives or platform math calls in the adapter.

Raw pools use a u32 word length and nonrepeating u32 root serials.
The capacity and serial checks remain in the replay. At exhaustion
the raw calls refuse allocation and the Rust driver cannot continue
growing the loan. The partial rows do not claim equivalence beyond
those limits. Generic Data implementations, callback delivery, panic
unwinding and general diagnostic rendering remain in Rust. No shipping
Rust source or test was changed.
