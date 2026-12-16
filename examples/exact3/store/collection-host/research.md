# Collection host study

The coverage denominators follow the assignment, counting the final
empty line after the last newline in each Rust file. All twelve rows
match the pinned files on that basis.

## Evidence by unit

| Unit | Three-build checks | Rejected mutations | Lean approved | Residual |
|---|---:|---:|---:|---:|
| Build admission | 3 | 2 | 967 | 983 |
| Native queue including price | 29 | 25 | 73 | 31 |
| Wasm queue storage | 1 | 7 | 118 | 79 |
| Price in isolation | 1 | 7 | 6 | 5 |
| Source and view | 16 | 38 | 1,081 | 1,171 |
| Worker controls | 15 | 28 | 294 | 116 |
| Canonical root | 6 | 9 | 1,423 | 1,312 |
| Projected root | 6 | 2 | 1,424 | 1,312 |

The combined run passed all 77 checks and rejected 118 mutations.
The final run used compiler 3214567e and Rust 1.100.1. A clean
archive of the crate and published snapshots at 76e6ec18da with
fresh build and compiler cache directories passed in 17 minutes
56 seconds. Evidence records 255 commands plus 46 for the named
faults. The units overlap. A residual site retains its runtime
check. The three builds are optimized native, forced ASan/UBSan and
Pilot.

The 18 million generated comparisons comprise 14 million native
reads and commands, two million closed worker submissions and two
million opened worker requests. The opened canonical worker returned
250,000 successes and 750,000 refusals. The projected worker returned
375,000 successes and 625,000 refusals. The projected stream includes
a successful no-op cancel where the canonical stream sends a short
close. The native harness separately checked 24 floating-point wire
cases, eight direct reads and 15 page vectors.

The 29 price inputs, 25 queue traces, 45 packet observations, 64
closed worker observations, 18 input reuse cases and 32 opened
worker observations are committed in oracle/. Node ran the 31
source, view and worker checks as freestanding Wasm. Ten original
queue tests also passed via the native K owner. Stock Rust passed
16 cases and one separately invoked descriptor test. Both Rust seed
tests directly compile Rust edits. The K mutations are independent.
The workspace has no dependent for a rung 3 run.

## Native replay of the named faults

The Rust test uses source edits specific to Rust. oracle/seeds.rs
imports the original table and checks that every edit still applies
to the pinned queue. oracle/named.py maps each fault to the K program,
builds the changed library, and executes the original queue test by
its exact name. For LIGHT, a public constant used by both the mock and
the implementation, the adapter binds the mock to the mutated K
constant. All nine cases failed with the message from the table.
The separate build fixture checks both the valid and unknown binding
using the two values and the diagnostic from the Rust seed. The K
gate returned the expected error. These ten native replays overlap
the three-build mutation suite and are counted separately.

The replay covers the two cases in tests/seeds.rs at rung 1. The
original test itself always compiles Rust source. It cannot exercise
a replacement library by linking alone. A manifest and consumer scan
also found no real dependent crate. The ibex test imports typed-slab.js,
which is separate from the Rust product.

## Pricing

Use one 128-entry input, alternating which optimized implementation goes
first over eight pairs of 200,000 calls. Compare both lengths and status
via a checksum. The input is already flat. Neither kernel allocates.
The adapter cost of flattening an arbitrary iterator is outside the trial.
Both use release arithmetic at 64 bits, including wrap for synthetic
lengths. The portable interface limits slice lengths to u32. The two
invalid slice shapes have K-only refusal checks.

Initial run from `./check.sh bench` on the shared machine follows.
The median of the eight totals was 6.103 ms for Rust and 4.640 ms
for K. VmHWM covers the combined benchmark process. These measurements
apply only to the pricing kernel on this input.

```
price128 rust_ns k_ns checksum
0 6104422 4769447 26046800000
1 6133796 4659111 26046800000
2 5973886 4597639 26046800000
3 6135539 4620723 26046800000
4 6122630 4756707 26046800000
5 6100896 4789486 26046800000
6 6018412 4572089 26046800000
7 6089340 4571829 26046800000
VmHWM:	    2232 kB
```

On compiler 2f0700f0 and Rust 1.100.1 the median times were
12.453 ms for Rust and 16.562 ms for K. The combined high-water
mark was 2,224 KiB. K took longer in this run. Both columns varied
on the busy host, so the two runs cannot isolate a compiler effect.

~~~
price128 rust_ns k_ns checksum
0 10864539 28919591 26046800000
1 18228843 18175603 26046800000
2 14042109 16123453 26046800000
3 22071681 10103426 26046800000
4 19729446 17001491 26046800000
5 9540161 20002937 26046800000
6 10077077 8170825 26046800000
7 10005369 8134781 26046800000
VmHWM:	    2224 kB
~~~

The post-audit run of the same benchmark gave medians of 9.190 ms
in Rust and 7.990 ms in K, with a combined high-water mark of
2,232 KiB. No speed claim follows from these shared-host samples.

~~~
price128 rust_ns k_ns checksum
0 9249467 8477997 26046800000
1 9222666 8213191 26046800000
2 9083147 8207652 26046800000
3 8791719 7762694 26046800000
4 9177978 7977126 26046800000
5 9294554 8003596 26046800000
6 9174393 7873290 26046800000
7 9202166 7807912 26046800000
VmHWM:	    2232 kB
~~~

The update 4 run on the shared machine gave medians of 20.201 ms
in Rust and 16.535 ms in K, with a combined high-water mark of
2,232 KiB. Load varied sharply across pairs.

~~~
price128 rust_ns k_ns checksum
0 27789221 26891644 26046800000
1 34524404 19903793 26046800000
2 23098489 27179647 26046800000
3 20566558 18843221 26046800000
4 19834929 14226369 26046800000
5 10444962 8603417 26046800000
6 10509419 8630808 26046800000
7 10046002 8678900 26046800000
VmHWM:	    2232 kB
~~~

On compiler 3214567e the same 200,000 calls per sample took a median
11.408 ms in Rust and 10.148 ms in K. The combined high-water mark was
2,228 KiB. All eight paired checksums matched.

~~~
price128 rust_ns k_ns checksum
0 12333887 10428898 26046800000
1 10819855 10719303 26046800000
2 11572515 10252203 26046800000
3 11318863 10043288 26046800000
4 12653467 11354237 26046800000
5 11496801 9799232 26046800000
6 10536729 9572051 26046800000
7 11298623 9666072 26046800000
VmHWM:	    2228 kB
~~~

With checked pricing available, the release benchmark on 3214567e
gave medians of 12.554 ms in Rust and 8.885 ms in K. VmHWM was 2,232
KiB. The checksums matched on all eight pairs. The separate comparison
uses both values of debug-assertions with each overflow-checks setting.
Both unchecked builds returned 29 answers. Both checked builds returned
24 answers and panicked on five inputs. K detects overflow before
publishing either word. Each case checks both output words.

~~~
price128 rust_ns k_ns checksum
0 21610042 13914539 26046800000
1 12504372 8897127 26046800000
2 12107837 8173831 26046800000
3 12533326 8522224 26046800000
4 12610792 8873832 26046800000
5 12574118 8915455 26046800000
6 12737442 8649505 26046800000
7 11867757 14476252 26046800000
VmHWM:	    2232 kB
~~~

## Queue

The Rust recorder imports the test file with the queue type redirected to
a recorder delegating to the stock queue module. It records all calls,
including debt arguments, packet sizes, request digests, reply values and
step tickets. Consecutive zero-filled requests use a count and an implied
zero suffix. The integrated adapter passes the original full byte vectors.
The six seeded streams also exercise nonzero bytes, refusals and settle.
Rust retains the opaque generic reply value at K's request. Neither a
Rust deque nor the original scheduler is used by the adapter.

The 25 traces cover 685 steps and 1,533 calls. Four streams added
after the second review pay for a retry at the eight-read limit.
Changing the debt after maintenance among 0, 1, 2 and u32::MAX
changes whether the ninth read precedes the paid retry. The initial private budget
test exposed a Pilot/native difference on inline pushes. All arenas now
use arena_new(0). K enforces a fresh-word limit before allocation. The
private tests check rollback on a 4 KiB input and a nine-byte input
with one word available. An eight-byte retry reuses that word. A
rejected partial push can leave reusable space in the arena. The owner
releases high-water storage at destruction.

The Wasm queue uses u32 indices in caller-lent slices. K allocates
four-word node slots and two-word payload cells, tracks high-water
marks, releases chains and reuses slots. Native and Wasm share all
selection and retry code. oracle/publication.py substitutes only the
two storage parameter types and joins native_store.lsrk or packed.lsrk.
The Wasm harness expands every request and replays all 9,413 pushes
through the public functions. One trace holds 8,001 requests at once.
This tests a caller-sized capacity. It makes no claim about OOM parity
with Rust.

## Source, page and view

The unmodified Rust packet oracle supplies the catalog, descriptor
diagnostic, reply bytes, bad requests and a correlated lease trace.
The local catalog is a counted K constant. The sibling port supplies
schema checks, packet readers, UTF-8 validation and projections. A
failed structural decode never reads a head. A semantic failure retains
the decoded identity for a repeated delivery. A probe cannot publish a
commit. Oversize pricing takes precedence over engine failure.

ch_read, ch_source, ch_applied, ch_lifetime, ch_view, ch_take and ch_view_finish
issue commands to the external Engine and consume its results. The
adapter uses Rust Wire to transport typed arguments and bare record
bodies across the dependency boundary. K encodes the option and row
frame from the separate shape, version and fields. It writes the bare
coverage choice and all envelopes, selects the lease from the receipt
and translates refusals with the vendored remedy table. The engine owns
persistence, receipt generation, movement and repair. Five unedited
native source tests and six schedule streams passed. The schedule
harness checks raw answers against the native reference and uses its
consumer for the displayed window. The quiet step checks the empty
arrival queue. This does not execute the JavaScript frame or OPFS.
The stock comparison compiles the original Wasm-gated modules with
their cfg enabled for a native memory store. That is a host test.

| Reference schedule | Steps matched per path |
|---|---:|
| generated descriptor edits | 55 |
| pages and marks | 322 |
| window and credit 260 | 333 |
| window and credit 2080 | 333 |
| ticket handover | 43 |
| view handover | 46 |
| Total | 1,132 |

### Replacement pages

The original collection API checks each new primary key against all
previous keys. page.lsrk keeps the vendor source unchanged. The batch
path uses its source, collection, span, projection and ordered-key
functions and a local max heap of key handles. Adjacent equal keys in
extraction order reject the page. Scratch is rewound after validation,
the wire row order is unchanged, and the number of key comparisons is
O(n log n). Fifteen Rust vectors cover empty, unsorted, repeated, out of
range and malformed pages. The native harness also compares a 32 KiB
lookup key and five descending pages.

These single observations use the same release profile and include
Engine construction, decoding and the provider response. They measure
the host apply path on a fresh memory store, without a prior page
grant. They do not measure storage throughput.

| Rows | Prior adapter ms | Updated adapter ms | Rust ms in updated run |
|---:|---:|---:|---:|
| 250 | 2.727 | 0.831 | 0.158 |
| 500 | 5.752 | 1.510 | 0.284 |
| 1,000 | 20.734 | 3.419 | 0.570 |
| 2,000 | 74.999 | 6.720 | 1.180 |
| 4,000 | 282.750 | 13.847 | 2.323 |

## Worker and dependencies

The 160 K files vendored from Laser e8e8008207 match the sibling ports
at that revision. At aa4e82d684, five unused web and files sources
have newer versions. The joined sources match, including base. There are 3 store API files, 4 files from
store/files, 92 web files, 30 collection files, 30 collection API files
and base/text.lsrk from snapshot 007 (also identical to 005 and 006). The
source join in oracle/order uses the store constants, UTF-8 helpers
and selected collection API files. The units
use fixed joins for the shared scheduler, which substitutes slice
storage for arenas, and for access to private dependency helpers.
The local linked FIFO, word free list and zero-fill representation
replace VecDeque and Vec ownership. The base snapshot does not supply
this combined queue. The request storage and scheduling pattern follows
directory.lsrk and layout_graph.lsrk. Neither original was changed.

Both canonical and projected modules include the queue, source and
view APIs, carrier, backend and routing table. The two roots select
different projected request policies. ch_host checks the outstanding
request before exposing its handle, grant, epoch or packet charge.
ch_store_done advances commits through charge and serve, or through
share refusal on Busy. A served error is pending preparation. The
closed-session checks now use ch_submit and ch_turn directly. A second
test drives an open turn across debt, early held transfer, barrier
retry, cancellation and reclaim.

The closed-worker oracle instantiates both stock release Wasm binaries
in Node. Its file imports throw on use. It records 26 template lookups and
38 closed-session requests. Status 7 alone hides three possible
diagnostics. The harness now reads the pointer and length after push
and after result, before preparation can clear the fields. K keeps
the closed command in the failed payload and writes the corresponding
message into a caller loan. Both K roots replay their own 32 rows
and a successful view using a supplied engine completion. The test
clears the input after submission, copies it back from the FIFO,
routes the demand, checks every receipt byte and the projected lease
delta, then ends the grant. These observations overlap the three-build
worker vectors.

The upstream collection port now supplies native engine and window
owners. Its full engine has no freestanding Wasm session provider
here. The upstream coverage owner can now use a call-local Wasm
arena, and the collection lane has caller-backed persistent buffers.
No store/web-host K session is published in this checkout. K requests one store
operation at a time. Node supplies fixture completions and the native
harness calls the pinned Rust engine. Neither path tests actual OPFS,
the synchronous browser exports or a live file pool. The four standalone
Wasm modules are worker, source, canonical and slab. Browser replacement
requires a bridge between the worker's pointer ABI and the K requests.

### Session lifetime and input transfer

combined.lsrk attaches a provider handle to fresh loans, rejects
a second attachment, resets queue, view, backend and reservation on
detach and returns the handle for the provider to release. New input
clears the old count before allocation, including on refusal. A
successful push transfers the buffer once. Bad requests retain it
and a short queue table can be grown and retried. The differential
fixture oracle/input.mjs drives 18 Rust cases across both Wasm roots
with zero-filled bodies, repeated submissions, invalid headers, size
refusal and interleaved calls. The K replay also checks short loans
and an outstanding operation during teardown.

Update 4 allows general internal Wasm arenas. Retrying the owner
build still reports `--target requires check, verify, build or native
test on a source file`. A probe of the synchronous export showed
`undefined function 1` for the expected name, generated name and
generated arity. The import probe reports `K line 1: expected fn or
pub fn`. This leaves the general browser host and the session ABI
outside the port. No host files or browser APIs were simulated as
successful OPFS calls.

## Build admission

The standalone build checks the published catalog before producing the
libraries. The gate uses the catalog's own final binding. Its separate
join in oracle/admission.order includes the vendored diagnostic renderer
without adding those tables to the Wasm worker. K returns the ordered
Cargo directives and formats the rejection. The outer tool owns I/O.
Changing the binding to 999 prevents admission. A second test compares
code 110 and the full diagnostic, including the build prefix, to the
Rust oracle. A truncated prefix fails that comparison.

## Misses and friction

The first rustc invocation reported E0514, an incompatible rlib.
Resolve the toolchain from the Rust checkout. The first three-build
queue attempt reported 19/20, with test_ch_private returning true in
Pilot and false in both native builds. A one-row probe reproduced
the inline arena budget mismatch. The direct field index store
`nodes[list.ticket].next=p` was rejected as an invalid assignment
target. A local index works. The first directive comparison kept
a slice loan live across the next write, rejected with LSR1003.
Scope each comparison inside its own block. The compiler refused
`--owner ChQueue --target=wasm32` with `--target requires standalone
check, verify, build or native test`. The lane blocker report includes
minimal examples. No compiler or dependency source was patched.

## Silent-result audit and subsequent misses

The admission build included wire.lsrk without its records provider.
The old compiler accepted unresolved ca_decode_structure and ca_packet
calls in ca_roundtrip. The previous descriptor check never traversed
that export. Adding records.lsrk and a four-byte Busy round trip
exercises both calls. A new audit rejects unknown calls, duplicate
names, nonliteral eq_at needles, f32 use, signed i64 slices, exported
arenas, nonzero arena budgets and large fixed locals in these joins.
No other production hit was found. The largest portable test arrays
fit well below the Wasm stack limit. Compiler 2f0700f0
added cross-module record arguments and Wasm graphs. The joins still
support testing private helpers and substituting the two storage types.

During the storage split the first queue mutation stopped at
`AssertionError: words.len>=limit` after 23/23 tests passed. The
length access is now ch_words(words). The same off-by-one fault is
rejected at the new expression. Two development probes ran before
their test artifacts were in place. Node reported `Error: no tests`
when pointed at the production module and `Cannot find module` for
the unfinished linked.mjs driver. The final driver runs the generated
test module and both standalone roots separately.

The earlier probe used compiler 378c10b8 and Rust 1.100.1.
On this compiler, removing records.lsrk in a scratch copy yields
LSR0102 for exactly ca_decode_structure and ca_packet. The original
one-byte arena repro passes all three arms. The shared audit flagged
oracle/admit.py as a candidate. Its literal helper emits a byte-string
literal directly into K. The test checks the full diagnostic and
rejects a prefix change. The K session ABI probes remain in repro/.


## Generated comparisons and adapter checks

oracle/generated.rs uses a seeded xorshift stream to generate framed
requests for the original source and view modules and the K adapter.
The same input and grant reach two separate memory stores. Compare
the exact payload or diagnostic, deferral or refusal, uncertainty,
packet, view lease and receipt. Each of the twelve request opcodes
gets one million inputs. Each round also issues two unsupported reads and takes a receipt.
The unsupported calls cycle through every excluded u8 value with
lengths from zero through eight, including command numbers in use
elsewhere. The view lease must stay unchanged. The streams
include empty, truncated, extended and bit-flipped frames, all tag
bytes, invalid UTF-8, nested edits, spans, tokens, anchors and numeric
values. Reset both engines every 1,024 rounds. The generators sample
the protocols and do not exhaust the possible states or frame lengths.

The first generator attempt tried to write a non-finite value and
stopped with an Err value of Number at the Rust Wire writer. Finite
numbers are now used for constructing the initial frame. Corruption
happens on the serialized bytes. An early scratch gate filename with
a hyphen triggered clang's expected ';' after top level declarator.
Using gate.lsrk works. A first mutation survey invoked by sourcing a
shell loop computed the root from the shell name and failed with
FileNotFoundError for /price.lsrk. The committed Python driver uses
the crate working directory supplied by check.sh.

oracle/generated.mjs checks one million generated submissions for each
worker against stock release Wasm. It compares the reserved width,
header bytes, initial body bytes, admission, step and ticket. This is a closed-store test.
It cannot validate browser file imports.

oracle/bypass.py introduces early returns in disposable adapter copies
and checks the original queue suite and the generated comparison.
The ten unmodified queue tests alone still passed with settle skipped.
A new test settles an empty queue, steps it and compares the result to
Rust. This check is separate from the ten original cases. The new
suite refuses 21 bypasses. The borrowed engine accessor performs no K
operation and is excluded. Adapter bypasses and the native named edits
are counted separately from the three-build mutations.

The direct-read, Busy, price and diagnostic failures are recorded in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md). The source and view adapters
also run against a K library with ten changed results. Both valid
and invalid public reads must expose each particular change. A scratch
copy substituting stock Rust passed the normal comparison and failed
with `K faults hidden by adapter`. This is a separate negative control.

The second review found that an unchanged answer could evade the
first five fault probes through several other entry points. The
additional probes cover the apply, coverage, begin, cancel and take
paths. A second adapter test instruments temporary generated bindings
after successful K calls. oracle/calls.rs checks a fresh list for
each of the original 23 paths and a repeated error query. Handwritten
adapters are unchanged in that build.
All five Rust substitutions from the second review failed at their
first missing K call. The test only instruments the pinned compiler's
binding signatures. A future change to that format can require a
corresponding harness change.

Two development builds failed with `invalid assignment target` after
a missing letter in a let binding and `E0689` on to_be_bytes before
the generator seed was explicitly declared u64. Both were corrected.

## Compiler mutation survey

### Third review and bounded survey

The trace recorder compiles the stock queue module with its wasm32
configuration enabled on the native host. The last two traces cover
both sides of close with the same store. Debt is 1 for the 64-byte
packet. The open queue holds ticket 40. The closing queue immediately
replies with 680, skips packet debt, and subsequently idles. The two
end_source controls discard source work while preserving a barrier.
The packed replay checks that reads outside a wait reset the counter
and that an oversized copy loan fails. The owner replay also passed
all 25 streams through oracle/mutation.py owner.

The apply table crosses Busy and HostFailure with conflicting commit
results. It checks the raw outcome and the conversion from refusal
tags. For read 4, missing the last ID byte must fail before the
operation check. For default apply and framing, ch_schema now supplies
the actual words. The Rust static identifies the Engine and the
standard case. A caller's explicit descriptor remains an input.

Each adapter result probe starts from fresh state. It compares with
a stock answer, changes a successful K output in a temporary binding
and requires a changed answer from the caller. For operations without
a return value, the probe observes the subsequent step or a live
ticket. The scratch adapter can restore the stock result after K
runs. All 26 substitutions failed the specific observation, as did
the separate B1 resume edit. The driver also verifies both normal
and altered catalogs. The scratch and output buffers grow up to the
u32 slice limit. The boundary tests exercise capacity calculation
without allocating several GiB. Fields have four-byte wire lengths.
Aggregate frames must fit a single K slice. The harness makes no
claim about larger native-only aggregates or allocation failures.

The bounded survey used compiler 3214567e, seed 1 and two jobs.
Both stages first passed on the unmodified copy. The fast stage
runs the packed Wasm replay for queue, the price table for price
and the message vectors for source. The fallback runs the original
unit check on a copy. No Rust oracle or generated million is rebuilt
per fault. The first run had no timeouts.

| File | Seeded | Fast refusals | Additional full refusals | Refused by added cases | Equivalent |
|---|---:|---:|---:|---:|---:|
| price.lsrk | 40 | 39 | 0 | 0 | 1 |
| queue.lsrk | 40 | 33 | 3 | 3 | 1 |
| source.lsrk | 40 | 37 | 1 | 2 | 0 |

Only the five nonequivalent survivors were replayed after adding the
new cases. Both changed copy refusals and the changed wait counter
failed the packed replay. The switched catalog failed the read scratch
usage comparison. Skipping the ticket reader failed the byte comparison
against the original page ticket. Four sentinel nodes cannot hold any
item. The price increment cannot be zero modulo 2^64. The precise
arguments are in mutation-survivors.tsv.

mutation-inputs.json separates the three current results from 21
historical entries. Each active digest includes the compiler pin,
joined K, vectors, imported scripts and vendored files. Five temporary
changes to a K file, queue trace, source guard, base and join script
were all detected before the full run. For each historical result
the archived digest covers the K, oracle and vendor trees at its
listed revision. The check verifies the unchanged implementation file
and the recorded counts. No historical survey is claimed as a run on
the current tree. The retained 20 entries from 7220e85169 and one from
fdac52a2a4 account for 105 older samples, 98 refused and seven
equivalent. The earlier totals below describe their respective runs.

### Earlier surveys

The update 4 survey ran kmutate on every one of the original 23 implementation
files. The limit was six faults per file, seed 1. The checks run an
unchanged copy before mutating each unit. This is a sample. Three
files had no fault sites, including the two tiny publication roots.
The manual suite exercises the root selection directly.

The first sample exposed missing checks for receipt preparation,
closed cancellation, unfinished service, raw handles, active copies
with truncated tables, initial queue state, catalog diagnostics,
a malformed receipt, the encoding diagnostic for resume, the resume
frame itself and the linked catalog. Two initial price survivors were
already covered by the main check. The sampler now shares that replay.
The sweep also checks an invalid descriptor through the real gate.

On the post-audit run, three new surviving edits changed the
borrowed-error test, the view port guard and the caller descriptor
guard. New tests isolate those fields. The link baseline failed with
`duplicate declarations ['ch_request']` after the source split.
The linked build had an existing function with that name. Renaming
the source helper to ch_source_request and rerunning link restored
the expected redundant-guard survivor. The failed baseline was
discarded. The first audit repair sample refused 106 of 111 mutations. The other five have
no effect on the available interface. Three change ignored private
success values, one toggles an exemption for a holding the catalog
does not contain, and one removes a redundant guard before more
specific guards. See mutation-sample.tsv and mutation-survivors.tsv.
The totals are separate from the hand-seeded suite and can overlap it.

### Compiler update 4

The second independent review confirmed all 12 rows and identified
six edits that survived the earlier check. Five change reachable
behavior. The upper endpoint edit cannot change a result. The ordered
representations of a row and a cut end in different bytes. Rust
vectors at Before(3) and After(3) now exercise both possible outcomes.
See AUDIT-RESPONSE.md for the individual checks and the delegation
experiments.

During development a scripted newline in the probe list caused
`SyntaxError: unexpected character after line continuation character`.
Fixing the line break restored the Python harness. The first combined
session signature applied edit to only the first of four grouped
parameters. The compiler reported `LSR1003 cannot write to read-only
slice parameter port`. That also invalidated one concurrent link
baseline. Giving each slice its own edit annotation restored both
worker and linked builds. The link baseline and sample were rerun.

The update 4 survey used kmutate on all 23 implementation files
and refused 111 of 117 sampled faults. All six survivors are
equivalent. Five match the previous survey. The sixth skips a
check after ca_span returns zero. The failure is sticky in h[1],
so the following ca_vec fails before any read of the missing
bounds. A12 is recorded separately as an equivalent reviewer edit.
Replaying all 14 reviewer edits independently rejected the other
13, including the zero-id cancellation edit in the unit itself.

The first clean check at 9b4c84852 reached the worker test build
and failed on compiler 9d7587d8 with
`error: wasm32 Lean certify gate failed (609/938 sites Lean-certified)`.
Both test_ch_input_0 and test_ch_input_1 reported
`Lean cutpoint check failed. Function not proved.` The reduced case
with one bounded loop and one call passes with 30 slice arguments
and fails with 31. Binding the fixture loop end to a local did not
fix the original case. The generator now emits an explicit zero check
and write for every byte in each short sample. It keeps all 18 Rust
observations and leaves the production loops unchanged. The worker
test module built with LEAN 703/1092 and ran 15/15 tests on Node.
The source and view test module built with LEAN 1595/2779 and ran
14/14. These counts include the fixtures. The table above measures
the implementation joins separately.

## Compiler update 7

Before any lane changes, the full check in a clean archive at
e8e8008207 passed in 14 minutes 52 seconds on compiler
3214567e49a7c269f30b969994aa3e2fde1541a2. All counts and outputs
except the compiler and Lean counts matched the previous evidence.
Lean approved one additional site each in admission (967 approved,
983 residual), source and view (1,081 and 1,171), canonical (1,385
and 1,289) and projected (1,386 and 1,289). No count fell. Every
laser test invocation names one file and checks the process status.
The original 23 implementation files retain their mutation samples
from 9d7587d8ff26367b49c573e7b913cfbdd79e2d64.

### Worker reply lifetime

Previously the linked worker recorded opaque addresses in the
current, held and receipt slots. Its driver had to keep all named
payloads alive. payload.lsrk now owns the bytes in one growable
caller loan. ChPayload names a range and its descriptor. No Rust
record mirrors it. Replacing a slot compacts the other two in
ascending source order so neither copy overwrites unread input.
A one-based offset survives relocation. ch_payload_result converts
it to a linear address at publication.

ch_complete_view builds a temporary port, encodes the engine body
or chooses the remedy, retains the bytes, and then installs the port
and projected lease delta. A short destination leaves the prior
port and published bytes intact. The four new tests in each linked
root check retained and overlapping ranges, exact and one-short
loans, a large offset, failed retries, held transfer, receipt
replacement and the opened Rust vectors. The older address API
remains available to providers that guarantee stable storage.

oracle/opened.mjs runs both unmodified Rust workers against
memory-backed file imports. It opens a new store with epoch 1 and
grant 17. On the K side it supplies a bare empty-window receipt from
the packet oracle with the next lease, a duplicate-open refusal or
an empty completion. The generated inputs determine this schedule
before the Rust call. The Rust worker supplies the external debt
observation. K runs the queue, copies the request, decodes it,
frames the answer and retains it across the next step. The runner
overwrites the engine and framing buffers before reading the reply.
It compares bytes, lease delta, ticket, result, preparation and
receipt. The 32 fixed observations include two cycles per root.
The generated streams add one million requests per root. They
exercise the same empty-store pattern with changing request IDs,
leases and velocity bits. This leaves real file persistence, other
engine states and browser OPFS outside this comparison.

The float probes inject +0, -0, both infinities, a quiet NaN and the
smallest positive subnormal as raw big-endian f64 bits. This bypasses
normalization by the typed writer. The native harness checks a
numeric key and three demand operations per bit pattern. The Wasm
worker refuses -0, NaN and infinities and admits +0 and the subnormal.
The public answers are integer codes or bytes and compare exactly.

### Adapter and mutation controls

The first repeated diagnostic trace failed with
`source.error_again bypassed ch_reason, observed []`. The native
adapter had a OnceLock per code. It now calls ch_reason on every
invocation. To satisfy the reference static lifetime it borrows an
exact match for the returned bytes from the two immutable K sources.
The trace sees 24 paths, including both calls for the same reason.

The update 7 sample of payload.lsrk used seed 1 and a six-edit
limit. Five failed the three-build tests. Changing the capacity
guard from or to and still returns CH_SPACE because neither 13 nor
63 has diagnostic text. The next guard detects the zero length
before changing the port or any reply. See mutation-survivors.tsv.
Together the two compiler pins cover 24 implementation files,
123 sampled changes, 116 rejected and seven equivalent. The reviewer
edit A12 remains separate. All five additional targeted faults
failed, including the wrong projected lease and the lost short-loan
refusal.

### Remaining provider

The reduced owner in repro/websession.lsrk builds natively.
Combining --owner with --target=wasm32 reports
`--target requires check, verify, build or native test on a source file`.
The two original ABI probes still reproduce. The scalar signature
can be adapted with --wasm-shim repro/abi.c. The example returns a
constant. A real collection_raw must give the worker a stable
web-host Session across calls. At aa4e82d684, store/web-host contains a rate
implementation and lists src/session.rs as untouched. It has no
K Session provider. The reduced owner, import, scalar export and
shim results were reproduced after the merge. The 136-line boundary in the 477-line worker includes
the already ported header and result handling. The row stays partial.
