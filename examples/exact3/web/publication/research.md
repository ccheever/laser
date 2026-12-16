# Publication study

K 3214567e49, Exact3 fa6a2bcc0b, rustc 1.100.1. This group has three
partial source rows. The helper benchmarks exclude a settled
plan and integrated filesystem publication. Retain shipping Rust.

## Counting findings

[observed] The audit found quadratic time on distinct IDs. Reproducing
the old loop from 16f743634 on this compiler with oracle/summary.rs gave
the following single-pair baseline. The new measurements use eleven
alternating pairs at each size, repeating Rust after each pair. Every
pair compares bytes. Descending input is also checked outside the timing.
The Rust control counts borrowed keys in BTreeMap and joins the formatted
entries. The K call includes packing the borrowed IDs, offsets and error
flags, allocating the destination and validating the returned UTF-8.
The median of paired ratios can differ from the ratio of medians.

| Distinct IDs | Old K ms | Old Rust ms | New K median ms | Rust median ms | K / Rust paired median [Q1, Q3] |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 7.509 | 0.169 | 0.102 | 0.198 | 0.61 [0.50, 0.71] |
| 10,000 | 1,647.595 | 1.698 | 1.081 | 1.558 | 0.66 [0.65, 0.70] |
| 40,000 | 19,716.586 | 7.149 | 4.594 | 7.909 | 0.67 [0.55, 0.70] |

K validates all rows before allocation. An error triggers bottom-up
merge sort over indices, then one count pass. Equal keys may change
order because only the count is printed. The separate refusal sort
must remain stable. Doubling stops before overflow and each pass merges
bounded runs, giving O(n log n) byte-string comparisons. Shared prefixes
affect the cost of a comparison. Two K arenas use 8n logical bytes for
the indices, 320,000 bytes at 40,000 rows, plus allocator overhead.
For these fixed eleven-byte IDs the adapter also packs 16n bytes and
reserves 27n output bytes. The actual output is 639,998 bytes at 40,000.
Rust allocates map nodes and strings. These helper measurements alone do not establish integrated parity.

[observed] The whole-harness maximum RSS includes compilers. A separate
measurement ran one implementation per fresh process with the same
input allocation and compared all output bytes. See summary-rss.json
for eleven alternating pairs and Rust repeats per size. These peaks
include process startup and the input. They measure the full helper path,
including host allocations, and cannot separate individual arena costs.

| Distinct IDs | Rust median RSS bytes | K median RSS bytes | Rust repeat median RSS bytes |
|---:|---:|---:|---:|
| 1,000 | 2,785,280 | 2,670,592 | 2,818,048 |
| 10,000 | 4,440,064 | 3,555,328 | 4,440,064 |
| 40,000 | 9,584,640 | 6,144,000 | 9,551,872 |

## Script rewriting

[observed] The 70-byte input shrinks to 23 bytes. The 688,156-byte
activation repeats two JS statements 16,384 times. The benchmark uses
the original Rust helper and release K from the same executable in fresh
processes. Both return strings. K gets a zeroed input-sized output.
Compare all bytes outside timing and alternate the first arm across
eleven pairs, each with a Rust repeat. RSS includes input and startup.

| Input | Calls | K time change, median [Q1, Q3] | Rust repeat median | Rust / K median RSS bytes |
|---|---:|---:|---:|---:|
| 70 bytes | 1,000 | -64.8% [-67.7%, -62.1%] | -0.6% | 2,654,208 / 2,572,288 |
| 688,156 bytes | 2 | +260.3% [+196.6%, +286.5%] | +0.0% | 8,716,288 / 6,045,696 |

The earlier script copied the whole activation through most of 33 passes.
At 256 bytes and above the current writer indexes adjacent pairs in 256
bytes. An absent pair rules out a match. Collisions use the ordinary
ordered rewrite. Materializing a pass invalidates the index, since even
a deletion can introduce a match. The tests include 255, 256, 257 and
1,024 bytes and a shape requiring a further rewrite.

[observed] Substituting script.lsrk from 8d44ec635 into a scratch copy
and running the current bench at the same pin gave a large-input median
of 15.36 times Rust in footprint-before.json. The current median is 3.60
times Rust. Both runs were noisy. Tags in the in-process batch changed by
+0.4% [-2.4%, +1.0%]. These workloads cannot represent an application
distribution. Profile the integrated publisher separately, including
allocation, UTF-8 validation and copying, before considering adoption.

## Correctness and ownership

[observed] The initial JS template differed at byte 543. Rust removes
indentation after a continuation. Explicit newlines and exact indentation
restored all three linked module vectors. The fixed vectors supply a key.
The generated comparison computes the actual deployment key from name,
pattern and parent rows. Early script tests caught a reverse search that
stopped too soon on short JSON. Empty, one-byte and eight-byte cases,
multiple closing tags and adjacent replacements remain in the replay.

The 006 base files are identical to snapshot 007. The plan debug table
is checked against rustc. The haptic installation text remains local.
K owns helper arenas and attempt state. The caller owns the real session,
filesystem, plan, ordered asset frames, file tables and typed errors.
Compilation, page settlement, receipt staging and release are incomplete.
The identity helper currently needs a contiguous u32-sized frame.
Incremental hashing could reuse its common prefix. No persistent owner
can be released by merely resetting its handle.

[observed] The 34 bindings in scale.json each have a default-return and
a Rust-answer control. A successful call is perturbed in scratch, then
the caller must see the difference. The alternate build supplies the
independent Rust answer at the comparison boundary. For missing it
installs a Rust entry implementation inside the forwarding module
after dropping K's answer. The four map checks demand the exact changed
key after decoding. Five build wrappers now forward K choices to
build_for. The 44 comparisons stop at the argument tuple, with recording,
development, fragment, cold and measurement choices varied. The effect initializer once allowed
a request at epoch zero. K now checks epoch, serial, operation and handle
before completion. The tests include synthetic duration overflow,
malformed records and isolated cache and commit transitions. A million
generated sheets exercise the exact Rust expression and output helpers.
K decides whether to use split CSS or a covering rule. Rust queries the
plan for tab panels only when needed and retains edit sheets.

[observed] The second audit reproduced a storage refusal at 700 MiB. See
AUDIT-RESPONSE.md for fixes and failure accounting. Mixed Cargo tests
exercise a subset of K alongside Rust. The separate peer tests supply
admitted rows and filesystem replies. Neither proves that a complete
K publisher can accept an app or exercise every binding in every test.

## Shared publication files

[observed] Phase boundaries follow the mutable Rust calls in lib.rs.
K batches emitted pages in producer order and resolves duplicate paths.
Snapshot routes override routes.json before pages are inserted. The
split stage may change document membership. A second K root uses the
returned membership to choose tab scripts, append document endings and
form the scripted set. The remaining roots implement the lazy 404 entry
and development provenance. The provenance derive and serde_json in
file_compare.py belong only to the Rust reference. The live path packs
three field ends and four integers per location. K writes all JSON.

[observed] The native generator checks the same forwarding code installed
in the disposable Rust tree. One million deterministic sequences compare
four successive results, including the two name sets, with BTreeMap and
BTreeSet and the original tab, document and JSON helpers. Boundary cases
include a missing-document panic, truncated lengths near u32::MAX,
repeated one-MiB binary bodies, empty paths and long escaped strings.
The audit also found that changing the snapshot allowance to the
input length plus two survived. Both fields now contain all 32 C0
controls in the new vector. The Rust probe first supplies an exact
output loan so a broken allowance fails before any doubling loop.

[observed] Previously the input, scripted body and closed document
accumulated in one arena. The 700 MiB tab case returned −4 before
this change. The index now borrows each original span and seals into
the caller's final output. Only the scripted name set uses the shared
append-only map. No loan outlives the call. The following single runs
compared every byte to Rust after each K call. They include setup
and comparison, so they do not measure relative throughput. RSS for
the adapter includes both Rust maps and flat buffers.

| Document MiB | Direct elapsed s | Direct RSS bytes | Adapter elapsed s | Adapter RSS bytes |
|---:|---:|---:|---:|---:|
| 256 | 0.79 | 539,426,816 | 0.70 | 1,076,543,488 |
| 700 | 0.62 | 1,470,562,304 | 1.22 | 2,938,798,080 |
| 1,000 | 0.93 | 2,099,724,288 | 1.70 | 4,197,089,280 |
| 1,300 | 1.34 | 2,728,869,888 | 2.08 | 5,455,364,096 |
| 1,500 | 1.44 | 3,148,283,904 | 2.81 | 6,294,241,280 |
| 2,048 | 2.26 | 4,297,637,888 | 2.85 | 8,592,670,720 |
| 4,095 | 3.08 | 8,590,508,032 | 7.42 | 17,178,427,392 |

After the full run, use file_compare in the scratch publication directory
with the size in MiB as its first argument. Add adapter as the second
argument to include both host conversions. The default check includes
the direct 700 MiB case. Inputs and results must each fit a u32 loan.
The whole pipeline still lacks a split transfer for larger frames.

[observed] file-cost.json measures collecting 256-byte pages and document
names from borrowed rows in fresh processes. Rust clones names and bodies
into a BTreeMap and BTreeSet. K includes input framing and both conversions
back to Rust types. Both sides check every byte and key after timing.
Each workload has eleven alternating pairs with a Rust repeat. Peak RSS
includes the source rows, process startup and result checks.

| Pages and order | Rust ms | K ms | Paired K / Rust median [Q1, Q3] | Rust / K peak bytes |
|---|---:|---:|---:|---:|
| 128 sorted | 0.026 | 0.138 | 5.27 [4.14, 7.41] | 2,719,744 / 2,965,504 |
| 128 reverse | 0.022 | 0.156 | 5.96 [3.91, 11.39] | 2,736,128 / 2,949,120 |
| 1,024 sorted | 0.254 | 0.771 | 3.32 [2.93, 3.62] | 3,506,176 / 4,702,208 |
| 1,024 reverse | 0.139 | 1.148 | 7.51 [6.58, 9.18] | 3,489,792 / 4,685,824 |
| 4,096 sorted | 1.123 | 3.572 | 3.67 [2.77, 3.83] | 6,111,232 / 11,452,416 |
| 4,096 reverse | 0.595 | 5.441 | 8.17 [7.90, 11.53] | 6,045,696 / 11,632,640 |
| 16,384 sorted | 4.363 | 16.267 | 3.77 [2.89, 3.92] | 16,236,544 / 33,325,056 |
| 16,384 reverse | 2.396 | 25.499 | 10.35 [8.82, 10.77] | 16,285,696 / 33,619,968 |
| 65,536 sorted | 19.399 | 71.219 | 3.65 [3.41, 3.83] | 56,803,328 / 121,716,736 |
| 65,536 reverse | 10.003 | 131.375 | 12.17 [10.97, 13.41] | 56,770,560 / 122,863,616 |

The old insertion loop shifted every later descriptor on each reverse
insert. At 4,096 reverse pages the earlier run took 41.31 ms. The new
one took 5.44 ms. Already sorted unique input needs one scan. Otherwise
bottom-up stable merges use O(n log n) key comparisons, moving 16-byte
WebFile rows. An equal run keeps its last descriptor. The merger visits
each sorted asset and page once. K still pays for framing, copying and
rebuilding Rust maps. The equivalent Rust control clones the borrowed
rows. Shipping Rust can move owned buffers. Keep shipping Rust and
profile an integrated publisher before considering adoption.

[observed] The first sample of 20 file map mutations accepted a stricter
comparison on the start of a provenance row. Empty URLs can begin
and end at the previous end. Two rows with empty URL, path and file
must collapse to a single # key. A following row whose start moves
backwards must fail. At the earlier revision six file tests passed the original and
one test failed under that mutation. The Rust oracle also compares
the empty case against the pinned Provenance derive.


[observed] The new files.lsrk sweep sampled 40 faults. Three survivors
left the result unchanged. The three others each failed a new test on
all-arm replay. See file-sweep.tsv, mutation-survivors.tsv and the
commands in mutations.json. The performance-only change on line 18
still sorts strictly ascending rows, with additional scratch cost.

## Publication decisions on 3214567e

[observed] One million generated cases each exercised the page writer,
the warning text, cache transfer and embed admission. The oracle extracts
the original page expression and private Rust writers, warning loops,
session wrappers and cache take and restore statements, and embed entry.
It gives both session wrappers the same synthetic compiler completion
and observes the next cache, the lookup response and the exit code.
The embed terminal records the actual arguments passed to build_for.
This leaves the compiler, source lookups, storage and site publication
outside these generated comparisons. The mixed Cargo suites exercise
the host path separately. None of the new K interfaces takes floats.

[observed] The initial cache vectors could miss a failed operation that
modified the job before rejecting it. The regression requires a stale
compiler to leave the phase unchanged so the rightful owner can still
close the loan. It also checks the wrong phase, an occupied return
slot and development-mode embeds. Of 40 sampled edits, 35 failed on
fixed Wasm vectors, four more failed the new cases and one repeated
a validity check without changing the result. Both possible edits to
the repeated operator on line 46 were checked. The 13 other K files
retain the recorded samples, inputs and compiler pins. The verifier
also reconstructs the previous order and mutation driver for files.lsrk.

[observed] Eleven pairs in handoff-cost.json measure 12,000 each of
cache loans, finding lists, embed requests and page renders, with
12,000 total pages divided equally across the three renderers.
Each process consumes the results. The order alternates, followed by
a Rust repeat. K includes the adapter and Rust includes the original
private expressions. The test excludes real compilation, I/O and
engine settlement. It cannot establish shipping parity.

| Measure | Rust | Mixed K | Rust repeat |
|---|---:|---:|---:|
| Median time in ms | 40.943 | 57.405 | 48.525 |
| Median peak RSS in bytes | 3,358,720 | 3,162,112 | 3,375,104 |
| Median ratio to first Rust with quartiles | 1 | 1.43 [1.33, 1.64] | 1.27 [1.06, 1.80] |

[proposed] Profile frame allocation and the copies of script and
preload bytes once the projection producer can lend a shared byte
store. The measured slowdown and Rust repeat spread justify retaining
Rust. Separate comparisons should include the actual compiler cache
and filesystem operation before any adoption decision.

[observed] WebDevSession suffices for one synchronous compiler loan.
It leaves the compiler payload and Arc storage in Rust. A generation
at u32::MAX cannot be advanced safely under this interface. The page
and diagnostic frames also need u32 lengths. The generated cases do
not prove the absence of capacity failures for larger Rust inputs.

[proposed] Extend borrowing of initialized arena storage to u32 offsets
on the same terms as local byte storage. The current page writer accepts
caller-provided scratch and uses a requires clause for capacity. A typed
borrow should prohibit mutations while the view lives and should pass
the same length and stale-loan checks on native and Wasm. This is a
language research question for the coordinator. The port does not
depend on it. The lane brief excludes outside review and changes to
the repository LLP directory.
