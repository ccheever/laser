# Publication study

K 3214567e49, Exact3 fa6a2bcc0b, rustc 1.100.1. This group has three
partial source rows. The two helper benchmarks below include neither a
settled plan nor integrated filesystem publication. Retain shipping Rust.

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
| 1,000 | 7.509 | 0.169 | 0.071 | 0.132 | 0.54 [0.49, 0.57] |
| 10,000 | 1,647.595 | 1.698 | 1.051 | 1.565 | 0.66 [0.58, 0.67] |
| 40,000 | 19,716.586 | 7.149 | 5.139 | 6.745 | 0.73 [0.66, 1.30] |

K validates all rows before allocation. An error triggers bottom-up
merge sort over indices, then one count pass. Equal keys may change
order because only the count is printed. The separate refusal sort
must remain stable. Doubling stops before overflow and each pass merges
bounded runs, giving O(n log n) byte-string comparisons. Shared prefixes
affect the cost of a comparison. Two K arenas use 8n logical bytes for
the indices, 320,000 bytes at 40,000 rows, plus allocator overhead.
For these fixed eleven-byte IDs the adapter also packs 16n bytes and
reserves 27n output bytes. The actual output is 639,998 bytes at 40,000.
Rust allocates map nodes and strings. The largest time ratio interval
spans one. No parity claim follows.

[observed] The whole-harness maximum RSS includes compilers. A separate
measurement ran one implementation per fresh process with the same
input allocation and compared all output bytes. See summary-rss.json
for eleven alternating pairs and Rust repeats per size. These peaks
include process startup and the input. They measure the full helper path,
including host allocations, and cannot separate individual arena costs.

| Distinct IDs | Rust median RSS bytes | K median RSS bytes | Rust repeat median RSS bytes |
|---:|---:|---:|---:|
| 1,000 | 2,801,664 | 2,670,592 | 2,785,280 |
| 10,000 | 4,374,528 | 3,555,328 | 4,358,144 |
| 40,000 | 9,437,184 | 6,045,696 | 9,437,184 |

## Script rewriting

[observed] The 70-byte input shrinks to 23 bytes. The 688,156-byte
activation repeats two JS statements 16,384 times. The benchmark uses
the original Rust helper and release K from the same executable in fresh
processes. Both return strings. K gets a zeroed input-sized output.
Compare all bytes outside timing and alternate the first arm across
eleven pairs, each with a Rust repeat. RSS includes input and startup.

| Input | Calls | K time change, median [Q1, Q3] | Rust repeat median | Rust / K median RSS bytes |
|---|---:|---:|---:|---:|
| 70 bytes | 1,000 | −30.4% [−74.1%, −1.1%] | −0.6% | 2,654,208 / 2,572,288 |
| 688,156 bytes | 2 | +452.5% [+251.0%, +539.7%] | +3.0% | 6,963,200 / 6,586,368 |

The earlier script copied the whole activation through most of 33 passes.
At 256 bytes and above the current writer indexes adjacent pairs in 256
bytes. An absent pair rules out a match. Collisions use the ordinary
ordered rewrite. Materializing a pass invalidates the index, since even
a deletion can introduce a match. The tests include 255, 256, 257 and
1,024 bytes and a shape requiring a further rewrite.

[observed] Substituting script.lsrk from 8d44ec635 into a scratch copy
and running the current bench at the same pin gave a large-input median
of 17.33 times Rust in footprint-before.json. The current median is 5.52
times Rust. Both runs were noisy. Tags in the in-process batch changed by
−0.7% [−1.6%, +1.0%]. These workloads cannot represent an application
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

[observed] Returning defaults at 23 bindings or bypassing the tag adapter
fails the corresponding comparison. The effect initializer once allowed
a request at epoch zero. K now checks epoch, serial, operation and handle
before completion. The tests include synthetic duration overflow,
malformed records and isolated cache and commit transitions. A million
generated sheets exercise the exact Rust expression and output helpers.
K decides whether to use split CSS or a covering rule. Rust queries the
plan for tab panels only when needed and retains edit sheets.

[observed] The independent audit reported no wrong answer. See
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
The shared arenas use u32 offsets and retain old body spans. A map or
edit history near four GiB can therefore run out of representable space
before a Rust map would. No result beyond the tested sizes is claimed.

[observed] file-cost.json measures collecting 256-byte pages and document
names from borrowed rows in fresh processes. Rust clones names and bodies
into a BTreeMap and BTreeSet. K includes input framing and both conversions
back to Rust types. Both sides check every byte and key after timing.
Each workload has eleven alternating pairs with a Rust repeat. Peak RSS
includes the source rows, process startup and result checks.

| Pages and order | Rust ms | K ms | Paired K / Rust median [Q1, Q3] | Rust / K peak bytes |
|---|---:|---:|---:|---:|
| 128 sorted | 0.025 | 0.477 | 18.22 [15.64, 63.37] | 2,703,360 / 3,178,496 |
| 128 reverse | 0.025 | 0.667 | 24.59 [14.83, 142.30] | 2,719,744 / 3,178,496 |
| 1,024 sorted | 0.212 | 11.457 | 47.04 [13.85, 60.71] | 3,473,408 / 5,586,944 |
| 1,024 reverse | 0.135 | 11.901 | 32.41 [27.48, 153.14] | 3,457,024 / 5,537,792 |
| 4,096 sorted | 1.660 | 31.826 | 16.43 [11.17, 25.40] | 5,996,544 / 16,596,992 |
| 4,096 reverse | 0.630 | 41.313 | 44.89 [8.67, 68.22] | 6,012,928 / 16,990,208 |

The shared ordered index shifts rows on insertion. Reverse order requires
quadratic row moves. Framing, duplicate buffers and result conversions
also cost time and memory. These samples do not isolate each cost. The
shipping path consumes owned pages and can move their bytes, which may
improve its advantage further. Keep Rust. Profile an integrated K owner
before measuring a bulk sort or changing the shared map representation.

[observed] The first sample of 20 file map mutations accepted a stricter
comparison on the start of a provenance row. Empty URLs can begin
and end at the previous end. Two rows with empty URL, path and file
must collapse to a single # key. A following row whose start moves
backwards must fail. The six K file tests passed unchanged code and
failed one test with that exact mutation. The Rust oracle also compares
the empty case against the pinned Provenance derive.
