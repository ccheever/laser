# Pages response to the independent audit of 03cc742837

The reviewer confirmed 13 files and 3,101 Rust lines on rung 2.
No unmodified result differed across the reviewer's 1,200,000 decode
inputs, 29 edge cases or 280 public API scenarios. The new work keeps
one source complete, two partial and ten test files replayed. The
previous review and its fixes are recorded below.

## G1. Refusals at allocation and clone

I seeded N8 and N12 separately before changing the pool. The new
serial test failed only N8, and the new poison test failed only N12.
The clean file passed both. All three entries completed on all three
arms. The check now requires those specific test failures from
oracle/mutate.py. The original raw guards remain in pool.lsrk.

* test_gc_pages_new_serial issues the last available descriptor and
  checks refusal with unused space and again with recycled pages.
  It checks the header before and after refusal.
* test_gc_pages_clone_poison checks the node reference count, next
  serial and poison word. It clears the word, accepts a valid clone,
  then checks exhaustion with the descriptor back on the free list.
* The new pool sweep found additional cases. test_gc_pages_pool_header
  exercises the short loan, four-word header, first complete page,
  invalid handle, empty root and poisoned first-key lookup. One free
  credit isolates the header calculation without dereferencing a
  nonexistent page. See mutation-survivors.tsv for equal outcomes.

A separate typed-only function, gc_pages_clone_loan, handles exhaustion
for private owners. The index and block adapters never expose a handle.
Each live owner has a unique descriptor offset, and Drop retires it
before reuse. The K helper rolls over the serial only for these private
pools and restores it on failure. test_gc_pages_private_rollover keeps
two roots alive during rollover and checks the original after both
clones are dropped. Use gc_paged_map_clone for public raw handles.
It still refuses exhaustion to keep a stale handle invalid.
test_gc_pages_capacity_limit checks the last doubling, saturation and
the largest extension of one whole page. No 32 GiB allocation is
needed to exercise those calculations.

## G2. Reproducible evidence

The group now fingerprints the shared prelude and Store projection
in addition to the compiler executable, production join, test join
and adapter files. The receipt checks the actual source bytes against
the manifests, including the prelude of the Store replay. Both targets
get fresh Lean counts. The JSON test reader checks exit code, ok,
entry path, complete status and every test outcome. A compile error,
missing test or timeout cannot count as a refused focused mutation.
See REPORT.md for the tested tree, pin and measured counts. A compiler
executable hash describes that build on that host.

## G3. Successful calls whose answers are ignored

The original test probe now requires a noninitial feedback command in
both stream machines. A single discarded initial call cannot provide
one. The check reruns the original range test twice, changing only
the returned command after a successful reader or writer call. Both
runs must fail the named test and print the exact challenge marker.
A Rust loop that ignores those replies would still pass and fail the
gate. The production implementation and the Rust tests are unchanged
by this instrumentation. The scratch ABI contains the probe.

The release check uses dispatch.txt as the operation list and checks
that perturb.txt assigns one required return to every operation.
For each, causal.py requires the challenged client to give a different
answer or a Rust panic after the marker. A process crash, missing
marker or timeout is an error. Each separate stock control is compiled
with one IGNORE_ENTRY. At that operation it runs the linked client
with the same input and challenge in a child process, drops the result
and uses the original Rust body. The caller must give the entire stock
answer despite that successful K call. The same sensitivity check
must reject it. Process isolation keeps an intentional panic or a
changed map from affecting the stock operation. The controls test
the operation boundary. They do not prove use of every bit returned
by every helper. The previous trace omissions still run separately.

I reproduced the reviewer's second fault in a separate scratch
copy. The two Rust stream bodies called all five K methods once
and discarded the replies. All 57 filtered tests still passed.
probe.py rejected the run with
`No stream feedback for gc_paged_map_sorted_reader`. Both marker
lines appeared during the challenged test runs, but the range
test still passed each time. That also fails the new gate, which
requires the specific failure after each altered reply.

The linked and stock suites now run in each profile. profiles.py
compares individual names and outcomes, result totals and the exact
failure multiset. A missing test, new failure, failed build or
different outcome fails the check. Shared failures stay visible in
evidence.json and prevent an all-green integration claim.

## G4. Memory debt

The review measured these allocated bytes per retained edit on
335a4d45. The client keeps 200 snapshots per trial.

| Implementation | 1,000 | 4,000 | 16,000 | 64,000 |
|---|---:|---:|---:|---:|
| Stock map | 5,672 | 5,929 | 6,476 | 6,671 |
| Linked map | 29,245 | 32,976 | 23,766 | 26,794 |
| Stock set | 1,287 | 1,498 | 1,859 | 1,941 |
| Linked set | 7,736 | 11,525 | 2,432 | 2,432 |

This is a memory debt of 3.7–5.6 times stock for maps and 1.3–7.7
times for sets. Snapshot edits copy bounded chunks and columns, and
each numeric cell reserves all three payload fields. At 64,000 keys
the map spent an extra 20,123 bytes per edit. The existing growth
check still compares 1,000 with 64,000 entries. It cannot certify
a low constant cost. The reviewer's 200-insert timing sample ranged
from 0.6–1.8 µs in Rust and 21–223 µs linked at 1,000–256,000 entries.
Host load exceeded 700 and repeats varied by over tenfold. No growth
rate follows from that sample. Current figures are in retained.csv.

## G5. One prelude

oracle/join_sources.py reads the lead's base/join in order. The
production build, focused mutations, Store projection, Store fixtures
and sampled mutations all use it. For isolated kmutate copies the
sweep passes the original core directory as the read-only source
of the prelude. Group code and vectors come from the copied group.
The current manifest names the four current Game Data modules. Pages
holds no private base snapshot and has no STALE-BASE.tsv entry.

---

# Earlier Pages audit response

The second review covered 48057eb81 in the 3b5476346 integration tree.
It confirmed rung 2 with gaps. It found a wrong answer from a seeded
mutation and no mismatch on the unmodified program. This response
uses Laser 9d7587d8 and the unmodified Exact3 fa6a2bcc tests.

## G1. Dead row at the live boundary

[The regression](oracle/edges.lsrk) uses all 13 edits from seed 20,
round 6 in the reported order. The report gave the batch without a
starting map. I inserted keys 9, 4, 3, 5, 8 and removed 9. The swap
left key 8 in live slot 0 and in dead slot 4. This matters because
the key check alone can pass in the dead slot. The test checks every
final value, including 604510146 for key 8, length six and pool cleanup.

Before changing the writer I ran the 17 edge tests on the original K.
All passed. With S6 applied they failed at test_gc_pages_dead_hint on
all three arms. The new shared K guard compares the offset strictly
with the live count. The focused dead_hint mutation changes it to an
inclusive comparison. Linking that mutated library to the direct Rust
comparison also failed on the first batch. The canonical bytes for
key 8 encoded 251800906 in the mutant and 604510146 in Rust.

[The direct Rust comparison](oracle/numeric.rs) also runs that batch
first. Then it exercises removals, stale hints, repeated, backward,
out-of-page and maximum hints over 256 seeds and 12 rounds each.
Each batch checks processed count, canonical bytes, two cached digests,
an uncached digest and ordered probes against stock PagedMap. It
checks the free count after dropping each map. The run matched all
3,072 batches, 39,936 edits and 396,288 probes.

## G2. Guard and probe mutations

* S7 can affect the published prefix on a short loan. A second hint
  of 32 has the same low bits as slot 0. Key 7 must leave the guard.
  The 364-word loan publishes one edit and the full loan publishes
  both. Forcing same-leaf acceptance fails test_gc_pages_hint_alias.
* S15 loses a refusal. test_gc_pages_probe_init checks a short path
  of 39 words, an empty map with a 40-word path and a released root.
  Ignoring the initial refusal fails this test.
* S17 and S18 removed one of two equivalent resets. Either reset was
  sufficient at the audited revision. Each isolated mutation passed all
  17 edge tests there. Both sites are gone. Opening
  a guard now detaches and writes the first verified row and saves
  the resulting leaf. test_gc_pages_cross_guard checks keys 0, 31
  and 32. guard_open corrupts the first write. reuse forces a new
  guard on a second valid row and fails the one-guard credit test.
* The new sweep exposed an exhaustion check that could be bypassed.
  test_gc_pages_stream_policy now requires stop for all three peek
  commands with both boolean replies when no item remains.

## G3. Integrated ownership

The typed writer asks gc_pages_hint_live before indexing the borrowed
window. The numeric driver supplies the live leaf count to the same
function. Both drivers call the K sorted-reader and hinted-writer
machines. The typed client checks a valid write followed by a hint
at the end of the window and requires the keyed fallback to run.
[The operation table](oracle/adapter/dispatch.txt) specifies the
successful K returns required for each stock comparison. The release
trace for hint_tail shows two live checks followed by gc_pages_begin,
gc_pages_commit and gc_pages_binding. All 29 individual substitutions
failed the execution gate. The paging filter recorded 56 distinct K
returns.

gc_pages_hints and gc_pages_probe are numeric specializations for
the partial map. The typed adapter cannot use their 32-row scalar
storage for open Rust payloads. [Coverage](coverage.csv) states the
scope of each source. The index now asks K whether to install or
retire a typed ticket. The paired row walk now asks K for the logical
slot of a changed mark. The Rust adapter still owns typed backing
and lends fields to the user's traits. Both sources remain partial.

## G4. Compiler identity

[The receipt writer](oracle/evidence.py) prefers K_PIN, then LASER_PIN
and COMPILER_PIN, to a machine file. EXACT3_PIN also takes precedence.
The check fingerprints the actual binary before verification and
checks it again at receipt time. I ran the clean archive with a
scratch KPORT/compiler-pin containing 2f0700f0 and K_PIN set to
9d7587d8. The CARGO_PROFILE_RELEASE_LTO override applies to both
mixed Cargo and rustc checks.

## G5. Exit status

The full check continues to propagate failures after writing the
receipt. The development registration check requires Bun 1.4.5 and
the host has 1.4.2. The release column audit sees 0 instead of 16.
I reproduced that assertion at cow_paging_020.rs line 101 by running
bash oracle/reference.sh on stock Rust. It exited 101 with one pass
and one failure. See [the report](REPORT.md) for the suite totals.

## G6. Current sample and history

The earlier table included an extra row for a block tie from a
different sample. [The sample](mutation-sample.tsv) now lists only
the current run. [The 14 explanations](mutation-survivors.tsv) have
one row per survivor. [The history](mutation-history.tsv) contains
the older block tie, two previously sampled expressions and S17 and
S18. [The validator](oracle/samples.py) checked all 17 reports by
file, counts and exact surviving expressions. The native sweep
refused 600 of 614 production mutations and 40 of 40 Store mutations.
These refusals include nonzero exits such as traps and bounded loops.
A surviving omission of the first copy of a shared single-leaf tree
led to test_gc_pages_root_leaf. It checks detachment on the first edit
and exclusive reuse on both sides afterwards.

## Build and shared dependencies

The clean archive at debdcaeed contains the K sources, generated
vectors and scripts. Both the Pages and 189-source combined core
build passed on native64 and Wasm32 with RUST_TREE unset. The
standalone projection and main library had 10 and 110 disjoint
global definitions. There is no private base copy or Pages entry in
STALE-BASE.tsv. Shared text and digest come from the lead's base/join.
No Rust source in the reference tree changed.

## Prior round at aa1a78cb3

The following F1–F6 results are historical. They used Laser 2f0700f0
and rustc 1.100.1. The second review subsequently confirmed the rows
at rung 2. The current tests and counts are in [the receipt](evidence.json).

### F1. End of a partial field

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

### F2. M3 and stale root reuse

The root reuse test retains a one-entry directory, frees its clone and
forces the same descriptor slot to be reissued. It checks that the old
handle has the invalid length sentinel, cannot release the live clone,
and leaves its replacement at length one. Releasing both live handles
must balance the pool. The root_serial mutation removes the serial
comparison and must fail this named test.

### F3. M1 and the canonical empty map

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

### F4. Retained edits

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

### F5. Silent fallback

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

### F6. One owner per row

The merge at f871cbfb9 includes the lead's removal of the duplicates.
I found exactly one occurrence of each of the 13 paths in all Exact3
coverage tables. The receipt writer checks the parent and sibling
ledgers and verifies the source lengths against RUST_TREE. No lead
files were edited here.

### Other checks and limitations

I reran kmutate on all 16 implementation files and the projection.
That sample also had 600 refusals in 614 production mutations and
40 in 40 projection mutations. Its explanation file included an
earlier block tie in addition to 14 current survivors. The native runner treats traps and nontermination as refusals.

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
