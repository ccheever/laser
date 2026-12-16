# Session archive study

## Holder identity

The pin uses two wrapping streams over little-endian bytes and six probes.
The key includes both halves of the ticket and generation pair. The RAM
check can compare a typed row, but evicted holders must use exactly the
same probabilistic membership rule. A different hash could give the same
positive answers and different false positives. Compare every probe
position with FixedBloom::hashes on keys from the six embedded tests
and a seeded stream, including nonzero high words.

This work uses the width rule from LLP 0041.004 and the publication rule
in LLP 0041, Parallel handoff. The examples directory and layout_graph
suggested the approach of reserving storage before editing live links.
No external process retains borrowed K pointers. Production Rust stays.

The first 40 seeded edits exposed three survivors. They changed the
choice of ticket versus pair in the retirement hash. A self-consistency
test that inserts and reads with the same changed function missed them.
The harness now asks Rust for both full hash words on both key shapes.
Cargo 1.100.1 in this environment stores private artifacts under build
subdirectories. A first standalone rustc link against debug/deps failed
with E0463. A Cargo example in the scratch workspace resolves that
layout and links the original session API.

## Archive state

K stores one-based slot numbers in a doubly linked FIFO and an intrusive
newest-first chain per hash bucket. Moving an existing pair to the front
of its chain preserves non-monotonic generation order. A cap of one
forces every ticket into the same bucket. Lookup scans collisions. This
changes worst-case costs relative to the reference tree per ticket.
The 132 KiB filter bank is disjoint from the header and rows. The
default archive requires 27,200 u64 words plus a growable block pool and
temporary codec buffers.

A completed write publishes the pair into that segment's filter. A
failure requests truncation before descriptor release, disables later
spills and retains separate lost evidence. The read double echoes
chronological rows for complete segments. These vectors cover the
small Rust cases and boundary capacities. They do not prove the wire
format or OS interactions. Carry those checks separately through the
integrated adapter. Cancelling via close while an operation is pending
drains that admitted operation before releasing the directory.

## Wire and native boundary

K visits the three-element spill tuple with an iterative stack over
a finite acyclic schema. The largest sequence affects count, never
schema depth. Fields are indexed before projection so named records can
arrive in a different order. Unknown fields use base_ignore. Strings,
numbers and UTF-8 use base 007. The Studio operation branch uses the
unchanged studio/api/board.lsrk member table. The other field rows are
local to the spill projection. The session API port consumes an existing
JSON frame, and the engine port represents authority and effects. Neither
provides a typed tape visitor for this tuple. SesCapability and SesAbandoned
use the parent declarations. The shared modules supply page, generation,
path and spill operations.

The adapter converts between Rust payload types and a positional tape,
including lengths, discriminants and option presence. It does not import
serde for the implementation. It holds the raw buffer backing, lock,
directory descriptor, files and temporary loans. K decides slot reuse,
loss, chronological precedence and which descriptor action comes next.
The random directory name uses two OS random words directly in place of
two randomly keyed hashes of process and clock data. The spelling,
exclusive creation, collision retry bound and descriptor policy remain.
The Rust test constants mirror the K defaults for the unchanged tests.

## What the comparison covers

The Rust harvest appends probes inside an unchanged copy of the archive
module and links the session API from the Cargo workspace. Private Rust
state supplies the ordering, serialized sizes and actual outcomes. The
test inputs are transcribed in the harvest, so a change to the original
fixtures needs review at the next pin. The native integration preserves
and runs the original Rust test module directly.

There are 96 harvested cases. The breakdown is 41 holder keys, 12
retirement hashes, 14 small store traces, 18 full and compact codec
pairs, three longer store traces, five first-round audit cases and three
Rust resident vectors. The new cases
cover disk and RAM minima, growth order, saturation of the loss clock,
Studio status bounds and integer syntax. The long traces insert 5,500,
1,000 and 8,000 entries. The first ends with 1,024 RAM entries,
11,542,905 disk bytes and 1,885 expired records. A further 41 K tests
exercise private state and refusals, including short loans, slot reuse,
duplicate and stale requests, retry exhaustion, cancellation, short
writes, failed removal and failed reads. The file double consumes
observed sizes and sequence numbers. It cannot verify system calls or
predict the spelling of a random directory.

The generated comparison uses a fixed xorshift stream. For each of
1,000,000 inputs, the native harness compares full line, compact line
or failure under a varying cap. It also checks a perturbed line against
serde_json and checks a whole single-record segment against the Rust
UTF-8 and lines behavior. The decoder accepted 502,818 records and
refused 497,182. The generator explores damage and unknown fields more
deeply than the Studio variant space. The 18 committed codec pairs
exercise the wider set of input variants. Full generated comparisons
run on native code only. The three Laser arms and Wasm replay the
committed corpus.

## Integration limits

Each adapter call goes through compiler bindings behind a separate
private Cargo package. A marker after successful return confirms the
entry ran. A second run of a relevant original test makes that entry
return an error before calling K. The close control checks for leaked
directories too, since Drop cannot propagate an error. Both the
unfiltered suites run with the same offline browser package when
available. Compare each complete target by name, result and counts.
An injected change of failure name or inventory digest must fail
comparison even if the total number of failures stays constant. See
evidence.json for individual failures and the two exit statuses.

The adapter builds a typed Rust value lazily for get_ram and caches
that projection until K returns the slot for replacement. Ordinary RAM
lookup_why and spills read K's block chains through ses_archive_project.
Overflow entries use the page layout described below. For a selected disk line
K validates and decodes the wire format before Rust projects the tape
back into owned strings and vectors. Rust lends backing buffers and
growing codec scratch. On OS entropy failure it reports directory
failure to K.

The previous adapter allocated one typed entry slot per configured
row up front. The retained form now accepts a u64 logical row bound,
including the maximum, and requests at most 1,024 initial rows.
When the caller retries with enough storage, K rebuilds the hash chains
in insertion order before publishing the new record. The K ABI still
limits a contiguous loan to u32 elements. Compiler update 5 requires
the guard and explicit conversion in repro/wide_loan.lsrk. The Rust
binding checks the loan length even if the index fits.

Measure the projection before allocating it. The extra traversal
counts bytes by string length and words by field. A string at 2^32
bytes and an aggregate pool needing more than 67,108,863 blocks now
take paged slots. With the standard 16 MiB budget an individual tape
that exceeds a u32 length cannot fit a segment. On eviction K requests
a compact record. The test harness can inflate just the measured sizes
for one unmodified Rust test and observe both exceptional routes.
The ordinary adapter run has no inflation.

Row storage still needs one loan. Growth now uses all 429,495,033
addressable rows before the next row requires a wider loan. That
request can still exhaust memory or fail in the binding. A custom
disk budget above 2 × (2^32 − 1) bytes could admit a full record
larger than the ABI range. The adapter can compact it early or fail
on reading an individual record of that size. A segment may now cross
that byte boundary when its lines individually fit and the five-word
row metadata fits a u32 loan. Ordinary capacities avoid these limits. These cases and the lifetime of the Rust projection keep
this row partial.

## Paged entries and handles

The native library imports the lead's modules directly. Each RAM slot
gets a SesArchiveBorrow on the original lock. K replaces the entry,
returns the displaced descriptor and spill sequence, and rejects stale
generations. Rust holds raw buffers for SesArchivePages. K computes
the two page counts and stores the extents directly. Pages are
immutable and uniform except for the last in each channel. Store the
descriptor and reconstruct the selected row with ses_pages_extend and ses_pages_address
without a linear search for each page. The one-based page IDs cover
both channels. The descriptor can represent at most u32::MAX pages. The shared
borrow counter refuses replacement at u64::MAX. Reaching either
limit would exhaust the adapter's admission protocol.
A page contains 65,536 words or 524,288 bytes. Admission streams values
directly into these loans. Projecting one full Rust value can still
require an equally large temporary tape.

The native harness forces the foreign route only at the size selector,
then compares nine real entries against the pinned store. Cases include
dense Studio actions, an emoji split across pages, repeated references
and displaced disk reads. A separate million probes check logical
offsets in both channels above 2^32 against Rust arithmetic. They do
not allocate multi-gigabyte values. The unmodified oversized case
also forces both routes in a separate run. Only these forced calls
cover the plan, page and compact bindings.

A successful directory open publishes a SesSpillHandle. K stores raw
Unix name bytes through SesSourcePath, including non-UTF-8 paths, and
checks the descriptor token against session and epoch. The Rust host
lends the actual file descriptor and executes OS calls. Token release
occurs on DROP_DIR after END. A repeated release returns zero.

## Retained values

The archive stores an initialized positional tape plus UTF-8 bytes.
A block holds 64 u64 words, one of which links the next block. The
first block also holds both lengths. Text packs eight bytes per word.
The free list and the counter for never-issued blocks live with the
archive. The old chain stays readable while the spill is pending.
The first write after completion recycles it. The pool capacity is
the high-water mark including one incoming record. A capacity refusal
does not release a live row. Matching a Rust reference still requires
a conversion cache on the Rust side. Its entries are invalidated only
by an exclusive write to the corresponding slot.

All 18 committed wire pairs now also retain and project the original
positional values through K, comparing every word and byte. Additional
tests request one word too little, copy across block boundaries, use
multi-byte text, replace and evict repeatedly, and check a 1,025th
row after growth. A fresh and a recycled chain use the same path.

A private native stress program compares insertion order, displaced
records and projection bytes with a Rust VecDeque. It includes the
generated bindings directly and uses only the standard library. The
seeded stream had 1,000,000 inserts, 406,199 replacements, 593,764
evictions and 37 live rows. It exercised the lost-record path with
a two-byte disk budget, keeping a pool loan of 46,592 bytes. This is
a storage test. The differential evidence comes from the original
module and the runtime comparison.

## Compiler audit

The update 5 compiler checks explicit u32 slice indices. The published
silent findings refer to session/api and session/host/engine. No archive
row was listed. Checking the joined source found no unknown names.
The gate also checks for duplicate top-level names before compilation.
Archive code has no f32 arithmetic, Slice[i64] or exported arena.
The vendored number implementation uses typed f32 operands. The
nonliteral eq_at calls have bounded widths. A same-length miss for
ticket and a key buffer of four versus five bytes now exercise the
name matcher. The actual Wasm replay checks every exported case with
a one MiB stack, including the 857,600-byte pair of bulk test arrays.
No production store buffer is local to a Wasm frame.

## Authoring

Named record construction requires declaration order. The holder key
uses a different order, so the translation constructs a SesCapability
before laying out its bytes. Update 6 accepts nested public records and booleans. A record with a Slice[u8] field failed the checker. The
slot and span approach lets a host end every loan before the next
operation. The Wasm linker exposes laser_ prefixed entry points. The
runner checks both call status and result byte. A one MiB test stack
allows the largest file double and store to coexist in Wasm.

## Mutation review

Each implementation file received a sample of 40 changes with kmutate
during development. The original six scans are separate from the directed
mutations in the full check. The table shows the last scan of each file
before the targeted follow-up. For filters this was a repeat after
adding the retirement hash vectors.

| File | Refused by scan | Reviewed after scan |
|---|---:|---:|
| filters | 40 | 0 |
| ring | 35 | 5 |
| spill | 35 | 5 |
| schema | 38 | 2 |
| encode | 26 | 14 |
| decode | 23 | 17 |

A changed ring unlink loop stopped making progress. I stopped its first
run, then reproduced the timeout under the 12 second Wasm execution
bound. A refusal in this table can be a compile error, timeout, trap
or mismatched output. The directed set requires failed tests.

I reintroduced the 43 survivors against the larger corpus, checking
each position where the same operator occurred twice. The follow-up
exposed several masks. For example, an illegal enum tag was followed by
extra tape words. Rejecting the extra words hid a missing enum check.
A seven-word tape now isolates that tag. Independent capability and
request loans, a saturated filter with zero evictions, reads during
pending spill and missing optional fields caught other changes. The
remaining equivalent positions are listed in mutation-survivors.tsv.
Kmutate reports the old token and line without a column. Both less-than
operators on the retry line were checked. Only the first is equivalent.
The scans are samples of evolving code, with targeted rechecks. They
are not exhaustive coverage of the final source.

A separate scan of pool.lsrk joined the complete corpus in the copied
directory. Its first unmodified control failed at the Wasm Lean gate.
I split the long tests into helpers and reran the control successfully.
Of 40 sampled changes, 36 were refused and four passed. I replayed
all four on the revised pool suite. Removing the in-flight check or
the zero-chain guard now fails test_ses_archive_pool_chain. The initial
loan size is checked again by ses_archive_new. Clamping a capacity at
equality assigns the same value. Those two equivalent changes remain
listed with the other explanations. No scan changed a vendored source.

## Resource baseline

The holder workload runs 41 keys 5,000 times for 205,000 calls per
sample. Both arms compute the six bit positions and sum all six results.
Across nine pairs the checksum was 304152655000. The median time was
26.851 ms in optimized Rust and 32.003 ms through the native K binding.
The Linux process high-water mark was 2,868 KiB in Rust and 2,860 KiB in K
at the median. See bench.json for alternating raw samples. This includes binding
overhead and shared machine noise. It measures neither store residency
nor filesystem performance.

## Gate repair

The first combined run left the injected harvest example in the stock
workspace. Cargo test rebuilt it without its custom linker flags and
reported undefined symbol laser_ses_archive_probes and related symbols.
The driver now removes the injected sample source after cargo rustc
produces the executable. That restores the stock package's target set
before its unfiltered test run.

## Independent review follow-up

The audit reported no differing output. The new status and leading-zero
vectors check both the complete JSON value and the unsigned reader.
This matters because the preliminary JSON scan can refuse an input
before the numeric branch ever reads it. Likewise the segment retirement
test compares both full bitmaps, so it does not depend on a later
probabilistic lookup happening to hit a stale word. The targeted
checks, independent expectations and current mutation sample are
listed in [the response](AUDIT-RESPONSE.md).

The update 5 scan on 91ed8193 sampled 84 edits across the seven implementation
files. Sixteen passed the initial Wasm replay. Five have equivalent
results and the other eleven have directed checks. Every directed
mutation runs through Laser test with two independent jobs in flight
at most. A compiler failure cannot satisfy the replay assertion.

The first attempt to combine the settlement tag checks with the
existing writer loop failed the Wasm Lean cutpoint check even though
all three native and interpreter arms passed. A separate settlement
test keeps the same assertions and leaves the loop unchanged. The
full command runs the standalone Wasm replay before dispatching
the mutation cases and the Cargo suites. Each uses separate files
and the mutation process inherits its own environment.

## Shared records and update 7

The previous scan of resident.lsrk at bd55940b57 used compiler 3214567e and seed 20261216.
Of 40 sampled edits, 37 were refused with no timeouts. A spill
sequence assigned unconditionally looked correct until a same-pair
replacement followed a loss. A missing path guard looked correct
when an empty path coincided with a zero directory token. The added
checks isolate each condition and both edits are in the directed
gate. Clamping a page at exact equality writes the same size, as
recorded in mutation-survivors.tsv. The earlier 91ed8193 audit covered the other seven files.

Each invocation of laser test names one assembled file. The driver
checks version 2, the reported path, completion status and the number
of tests, including when a deliberate change must cause a failure.
The mixed baseline from the compiler switch during the first Rust
build was discarded. The bd55940b57 checks used a byte-identical scratch copy
of the pinned compiler and checker to keep one version throughout.

The cross-module production graph builds normally. The Wasm replay
needs a larger stack. On 3214567e a custom linker argument conflicts
with a borrowed arena across modules. The test image incorporates the
published bodies in one file with private page helpers. The browser
memory view must be read again after arena growth. See NOTES.md and
repro/paged_stack.lsrk for the small case and the joined trial.


## Second audit

See [the response](AUDIT-RESPONSE.md) for the controls and sample
fingerprints. The store comparison has two builds of the real adapter
in the scratch example. One uses its ordinary size selector. The other
forces only the route, preserving actual values and page dimensions.
The same input stream includes replacement, non-monotone generations,
false holder claims, custom capacities and both kinds of expiry.
Rust supplies all five answers on every query. A changed answer has
to differ from Rust. A separate control substitutes the actual stock
answer after K runs and requires the missing discrepancy to be reported.

State authorization provided a useful counterexample. A stale held
generation and a hit in the archive can lead to the same verdict.
Substituting zero for get_ram in the authorization test left it green.
The getter comparison detects that change on both routes. The full
report separates the masked integration result from the direct failures.

The segment reader starts with 65,536 bytes for a large file and grows
the loan if it ends inside the first record. K advances only over whole
lines and adds the absolute offset to each result. A bad later line
rejects the entire read before the caller acknowledges any rows.
The seeded native comparison checks both final and non-final windows
against Rust. The new reader still retains the complete file in Rust
memory. Its per-record and five-word row table limits, and the resident
row limit, are real parity gaps for non-default capacities. The tests
exercise high logical offsets, without allocating a multi-gigabyte file.
