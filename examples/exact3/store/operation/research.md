# Store operation port

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3, Interop
**Author:** Codex
**Date:** 2026-12-14

[observed] Hex slice. A separate digit pass keeps failed writes invisible.
The macOS system archive tool rejected the static library flag with
`ar: illegal option -- D` and `ar rcsD failed (exit status: 1)`.
Link the emitted C object directly. The pinned ABI includes safe Rust slice wrappers.

[observed] Initial harness link failed with `error[E0514]: found crate exact_operation compiled by an incompatible version of rustc`. Use the toolchain selected in the Exact3 checkout for the harness too.
[observed] The system linker then reported `ld: could not parse bitcode object file` (LLVM 23 producer, Apple 21 reader). Thin LTO in the matching Rust compiler resolved it. All 1,280 hex comparisons passed.
[observed] Streaming SHA uses 26 u32 words and no heap. The three FIPS cases pass including split padding. K requires explicit bindings for unit calls and u64 counts on shifts of u64.
[observed] The manifest lists build-only serde_json and sha2. K accepts the concrete ordered JSON grammar at the pin, checks all scalar layouts and tag sets and emits 32 Rust-equivalent constants and 13 instruction widths. Digest 17923411978058691225 agrees. The codec is specialized to this grammar. A new layout needs a codec edit.

[observed] Decode and re-encode passed the Rust generator with all 100,000 seeds.
The first three-arm replay passed 29 entries. Validation precedes publication of the
offset count. The checked copy and borrowed form share the checker, so the Rust
refusal comparison is important. This first replay sampled the generator. The full stream below supersedes it. No language change needed for wire reads.

[observed] The full native evaluation differential includes the Rust tree oracle,
lazy retries and 2,048 UTF-8 cases. K uses a snapshot table rather than a stored
callback. This makes row lifetimes explicit and adds validation and lookup work.
Repeated proposals preserve first mention order. The 31-entry three-arm replay
also checks seeded faults and excessive work. K requires a separate edit marker
on each writable argument. Grouping two yielded `[LSR1003] cannot .set(...) on read-only in Slice`.

[observed] After the coordinator merge the compiler pin stayed at af0e038d.
There was no numbered base snapshot. The adapter and vector checks use the
local UTF-8 and receipt codecs. The initial catalog helper combined execution
and output loops and failed Lean cutpoint 56. Splitting the loops into
op_matches kept all assertions. A first oracle edit inverted the nonce and
evaluation parameters on probe (E0308, expected Option<u64>). Correcting the
argument order passed the Rust tests.

[observed] The callback ABI issues explicit requests and consumes completed
answers. Each new call recomputes a prefix using the saved answers, including
receipt hashing. Each snapshot operation is issued once. Rust retains its
public value types and loans. The initial overlay compile reported
`error[E0432]: unresolved import Instruction` from work.rs. Restoring the
type import under cfg(test) was enough. No changes to the tests.

## Reassessment after the steering change

[observed] The round 1 environment specified dc92ac9b. It can import an integer
record declaration. The only shared record here crosses the helper
boundary as a value. op_value returns OpValue and op_compare takes two.
The new import capability cannot remove that join. There is still just
one private definition, in snapshot.lsrk. There was no numbered base
snapshot available. Local helpers cover UTF-8 validation, hex, little
endian fields and limits, ordered key comparison, the build-time JSON
subset and the bytewise SHA-256 transcript. No other workspace crate
was needed. No new language proposal or sub-RFC. The lane excludes
reviewers, leaving Astra, Fable and Neon seats open.

[observed] The scratch harness replaces calls in copies of the reference
integration tests. The linked library stays original. The three cases
without operation inputs check the Cargo manifest twice and calibrate
the Rust global allocator once. The latter cannot see native K allocations.
The allocation mutation yielded `op_finish failed certify no_alloc`.
The harness suspends allocation accounting for its own vector writes.
The independent integration run preserves the original tests, allocator,
manifest and assertions. The adapter's Cargo build warns about unused
build dependencies sha2 and serde_json because K performs that work.

[observed] Reversing signed less-than initially survived the small
replay with `signed 0` and `{"ok":true,"passed":32,"failed":0}`.
The full generator had no guarantee of reaching that operation in
the focused subset. Added 18 Rust programs using the six comparisons
on signed extrema, a negative value and equality. These contribute
18 decodes and 18 executions. Other additions include prefix truncations,
seeded corruption, UTF-8 overlongs, surrogates and out-of-range scalars.
A K-only suspension test checks request identity, no publication, error
and successful reuse. The generator suite checks 32 constants against
the Rust output and the two generated artifacts across three backends.
A new schema needs a review of the fixed header, field offsets, numeric
tag ranges, and array sizes even if the table parser accepts it.

[observed] The full stream retains duplicate trials and retries. Frame
counts measure calls, not distinct inputs. It covers the 100,000 byte
generator seeds, 20,000 model seeds and 2,048 note cases. The stream
compares observable state and ordered outputs. It does not prove every
possible interleaving of field callbacks. The request test, Rust work
bounds and unmodified integration tests check ordering and work directly.
The original fault injection corrupts the decoded Rust view's count.
K rejects the mismatch with its cache. The separate K test corrupts a
private offset to reach the interpreter's fault path.

[inferred] Passing the functional gate leaves integration costs open.
The native API consumes a contiguous blob and validates the snapshot
on entry. The Rust callback path packs unrelated strings and recomputes
prefixes, including SHA work, for each suspension. The work bounds
count logical steps and observable calls. They exclude recomputed
steps. Preserving a continuation would avoid that repeated work.
A future comparison should isolate snapshot packing, validation,
callback replay and hashing before optimizing any one component.
There is no adoption decision in this lane.

## Timing rule

Run `./check.sh bench` once. Alternate the order of optimized K and
shipping release Rust in five pairs of 10,000 rename decodes and dry
runs. Both check verdict, changed counts and all receipt bytes. Use
the paired ratios and their range as a smoke test. No inference of
parity or stable regression from one run on the shared machine.
The Rust provider branches over one immutable row. K scans the same
prepacked row and checks the byte view. Neither arm includes staging,
the Rust compatibility overlay or transport. The interface differences
and shared host limit any conclusion about service performance.

## Pre-audit checks

[observed] An accounting check using Python splitlines stopped at
`AssertionError: .../rust/store/operation/build.rs`. Each assigned
file has one final newline. Splitting on LF and counting the trailing
entry reproduces every brief row, 5,197 in total. wc -l counts 5,183.
Coverage uses the brief's numbers.

[observed] The full three-arm run passed 611,982 decode cases and
368,512 executions in 28,135 chunks across 115 batches. The focused
suite passed 36 tests including the callback retry, also on wasm32.
The 215,255-byte wasm test module includes fixtures. Its size is not
a library footprint. Nine generator checks passed. The focused suite
caught the revised signed mutant with 35 passes and one failure.
See evidence.json for per-case call counts and mutation outcomes.

[observed] All 37 runtime mutations failed an assertion, the retired
tag edit failed a generator test and the allocation edit failed at
compile time. The Lean gate reported 232 approved and 97 residual
sites for the generator, 602 and 619 for the testable core and 633
and 664 for the core with the ABI bridge. Those are overlapping
builds. Residual checks remain in place. The integrated build passed
22 no_alloc certifications. The overlay passed the unmodified 33
exact-operation and 19 exact-agent-mcp tests. No reviewer rung claimed.

## Pre-audit rename sample

[observed] One invocation on macOS arm64 with compiler dc92ac9b and
Exact3 fa6a2bcc produced the following times in ns per 10,000 calls.

```csv
sample,rust_ns,k_ns
0,10112541,9176375
1,10290750,8654666
2,10527709,8541917
3,10189666,7907833
4,10108459,7840375
```

[observed] The median paired K/Rust ratio was 0.811, range 0.776–0.907.
Separate medians were 854 ns per call in K and 1,019 ns in Rust. K
times fell over successive pairs. The range is descriptive, with no
independent-run uncertainty estimate. This result cannot establish
parity on the other workloads. Keep shipping Rust.

[observed] Evaluation<u32> and the 452-word K output each occupied
3,616 bytes, exclusive of the 32-byte receipt. K also uses a 388-byte
instruction cache, a 192-byte operand stack and 104-byte SHA state,
among other locals. These are layout sizes, not measured peak stack.
The integration shim reserves 98,304 bytes inline for copying form and
text bytes and up to 320 words for replies, plus loan and policy
staging. It can allocate on larger input. The output-buffer tie
does not imply equal total memory use.

## Independent audit follow-up, 2026-12-15

[observed] The preceding results describe the pre-audit port. The
[audit response](AUDIT-RESPONSE.md) records what changed. After
merging 4c2a6677, snapshot 002 supplied the shared byte validation
and hex routines. The files in vendor/base are unchanged. The join
drops only standalone export markers. Base SHA is one-shot. The
crate still needs incremental updates for its transcript and the
Exact3 SHA tests. The build grammar emits two languages and checks
retired tags, work outside the base JSON interface.

[observed] The original layout generator emitted OP_MAX_STACK=13
on the audit edit. The thirteenth push yielded
`slice.set(12) out of bounds (len=12)` in Pilot and status 1 in
both native arms. The nine new capacity cases initially gave
`{"ok":false,"passed":9,"failed":9}`. The generator now refuses
mismatched capacities before publishing either output. This guards
the overlap between reads and groups as well as array bounds.
Reader and writer generation is still partial. The K packet codecs
specialize the pinned layout by hand. The committed constants allow
a K-only build. Changing the table requires explicit regeneration
and review.

[observed] The old probe effect and diff field tests were unable to
establish that the adapter reached K. The adapter now services
requests from op_probe and op_diff. K decides prefix length and
publication, selects proposals and returns borrowed handles. The
shim consumes the K entry to construct Rust enums. Checked::new
allocates destination storage and calls op_checked. Describing the
copy incurs another validation. The diff iterator stages a 452-word
view with opaque references. Both are extra integration costs.

[observed] A trial inversion of the candidate ID produced
`test agent::seeded_affordance_probe_separates_ready_and_refused ... ok`.
The original test checks affordances. The new probe_id_and_prefix
test compares IDs and verifies fail-stop output and the callback
count. Its negative control fails with the same edit. The integration
controls for effect, old field and checked bytes use the original
Rust tests unchanged.

[observed] The first translation of a10 into the base codec yielded
`AssertionError: a10_hex survived full native replay`. Widening the
upper bound made G produce 16, the existing invalid sentinel. The
outer check rejected it. The corrected edit returns a valid nibble
for G. It preserves the audit's observable defect. The native replay
also validates both the original and the collection and byte-zero
mutations on all recorded files, regardless of their focused results.

[observed] The audit reported a Homebrew linker failure,
`unknown target arm64e.x1-macos`. The macOS setup now resolves native
Clang via xcrun. The first relocation command ran git archive from
the crate subdirectory and extracted an empty tree, yielding
`no such file or directory: ./operation/join.sh`. Running git archive
at the checkout root extracted the intended tree. The relocated
K-only build passed with RUST_TREE and the lane variables unset.
The compiler update on this merge still limits record arguments
and returns across files. Joining remains necessary.

### Revised smoke sample

[observed] After changing the shared UTF-8 path, one invocation
of the same rename benchmark on a fresh archive gave these raw
nanoseconds per 10,000 calls. The concurrent build and shared host
make this a functional check of the comparison only.

```csv
sample,rust_ns,k_ns
0,13306125,10070875
1,12504041,10574916
2,9972292,7950417
3,12937459,7759791
4,12333625,8045917
```

[observed] Median paired ratio 0.757, range 0.600–0.846. Individual
medians were 805 ns per K call and 1,250 ns per Rust call. Both
evaluation outputs were 3,616 bytes. The packed snapshot omits
callback replay, copies and the 98,304-byte inline transport storage.
Larger pools can allocate and the adapter explicitly rejects overflow
at the u32 ABI limit. No adoption or service-level inference follows.

[observed] On the revised build, Lean approved 233 generator sites
with 106 residual, 692 core sites with 705 residual and 723 bridge
build sites with 750 residual. The integrated module passed 24
no_alloc certifications. The wasm32 test module included all 42
focused tests. The original 30 public cases plus four extra Rust cases
produced 611,988 decodes and 368,516 execution frames across 115
batches. The large native cases and negative integration checks are
counted separately in evidence.json.

[observed] All 20 audit edits and 41 other runtime edits failed the
focused suite. Two schema edits and one allocation edit bring the K
total to 64. Four additional integration controls failed the expected
Rust assertions. The unmodified 33 crate and 19 dependent tests
passed on the adapter. The flagged build file is partial at rung 3,
as the integrated adapter consumes the generated declarations but
the pinned reader and writer bodies remain handwritten K.

## Round 2 verification

[observed] Rust and K agreed on the new inputs. The first draft of
the eight-row test got Stored at field 4 because the fixture supplied
no old value. Supplying integer zero at fields 5 through 12 produced
Changed with eight rows and 64 fields before denial. A wrong approval
takes precedence over both zero budgets. The raw request path can
carry invalid values that the typed Rust trait cannot produce.

[observed] The wasm32 ABI passes the address of a slice descriptor.
One page reserved above the initial memory holds the descriptor, a
24,900-byte workspace and a disjoint result byte. The harness fills
the workspace with 0xa5 before each loan. All 32 generated tests and
23 other focused tests passed on wasm32 and the three native test arms.
A new receipt case initially attempted to mutate a still-borrowed
input and failed LSR1003. The test uses a separate destination. I
discarded the affected sweep attempts and repeated them on fixed copies.

[observed] Cargo's default release library produced “requires panic
strategy `abort` which is incompatible with this crate's strategy of
`unwind`”. The test build's JSON identifies the compatible library,
even when a target directory contains multiple builds. The schema
mutation once failed nine tests. With the added unknown limit name
it fails ten. The K compiler provides no version subcommand. The gate
checks the deployment revision when available and records executable
digests before and after the run. The earlier timing sample remains
historical. This audit adds no adoption or timing claim.

[observed] The final run passed 611,993 decodes and 368,517
executions in 28,137 chunks. All four Round 2 mutations failed
one focused test each. The mandatory gate rejected 65 runtime edits,
two generator edits, an inserted allocation and four extra integration
controls. The crate passed 33 tests on both surfaces and the dependent
passed 19 on the adapter. The separate source sweep and the four
equivalence arguments are recorded in AUDIT-RESPONSE.md.

## Published module

[observed] The Metal table has seven requests for device and manifest
types. Its header was copied into the store operation request list.
There is no operation dependency in Metal. The only direct Cargo
dependent is exact-agent-mcp. Its source join already includes the
operation implementation. The new EXPORTS.md records the public names
and the lifetime of each loan. No GPU layout was introduced.

[observed] The standalone K file builds with RUST_TREE unset. Its 16
exported C signatures match those from the larger source join. The
test join includes the whole vendored base to retain its regression
suite. The distributed file needs only UTF-8 validation and hex. A
byte comparison during the build ties it to the same source and a
separate signature list fixes the API.

[observed] The base refresh from 002 to 007 changes the leading digit
accepted by base_unhex. A plus sign before a hex digit is now legal
there. Exact3 rejects it at every position in a receipt. The new test
failed on all three arms before the receipt guard and passed on all
three with it. The decoder checks for a plus at each pair start before
publication. The native differential also compared one million forms
and one million receipts with Rust against both the test and distributed
modules. The new compiler's test report distinguishes rejected files,
invalidated runs and failed tests. The reader now requires each named
entry to complete, even for the mandatory runtime mutants.

[observed] The separate source sweep on compiler 3214567e seeded 40
edits each in receipt.lsrk and the two updated base files. It refused
110, timed out on zero and left ten. Reapplying the survivors after
expanding the boundary cases gave nine failures and one equivalent
scratch-size edit. See oracle/seed-refresh.tsv. The Round 2 table
records the files as they were at compiler 378c10b8. Its receipt
scratch declaration moved from line 11 to line 14.

## Round 3 measurements

[observed] The packed rename run alternated first mover and compared
the receipt and verdict on every call. Each row gives total nanoseconds
for 10,000 calls to the shipping Rust crate and the K ABI.

| Pair | Rust | K | K / Rust |
| ---: | ---: | ---: | ---: |
| 0 | 24506583 | 9615292 | 0.392 |
| 1 | 49289083 | 13888667 | 0.282 |
| 2 | 10646041 | 9523458 | 0.895 |
| 3 | 12452875 | 9436333 | 0.758 |
| 4 | 30688833 | 9718833 | 0.317 |

The median paired ratio was 0.392 with range 0.282–0.895 during
concurrent replay. Both evaluation buffers occupy 3,616 bytes. This
small sample has high variability and excludes the adapter's inline
98,304-byte pool, possible heap growth and callback replay.

[observed by the independent auditor] A preview with eight keys on
one text argument, 39 Bool field requirements and a set caused 48
callbacks. At 1 MiB Rust took 0.115 s and the adapter took 7.42 s.
At 16 MiB Rust took 2.03 s and the adapter took 109.6 s. These were
single samples on a Linux host at load above 250. The 54–64× gap
is a reason to retain Rust. Each resume validates arguments and hashes
the prefix again. A future integrated comparison should keep K's
instruction cursor, stack and SHA state across reads, count callbacks
and measure the additional live storage. No parity claim follows here.

## Full build output

[observed] The earlier generator emitted the adapter's types and K
constants. The new code also emits Cargo's entire operation.rs. No
generated Rust algorithm enters the adapter. The reference side uses
the custom-build executable from Cargo's artifact records with its own
working directory and OUT_DIR. It compares every byte with K, including
the digest, the header codecs, both enum dispatch tables and every
instruction read and write. A second schema changes the enum and field
sets, an instruction name, a tuple type and a tag, then retires the old
tag. Two more inputs reverse the top-level keys and sort all object keys.

[observed] The reversed and sorted objects originally failed on all
three arms. K now orders the structural keys before validation and
retains the original loan for SHA-256. Sorting map keys for Rust
emission happens separately. An early prototype trapped on eq_at
when the needle exceeded the field name. Length tests now precede
the comparison. An array of 8,192 two-word records exceeded the
compiler's 4,096-byte local record allowance. A u32 stores both token
offset and length since each is at most 8,192. The arrays for the
reordered input and token offsets cost 8,192 and 32,768 bytes on the
build path. The runtime entry points do not use them.

[observed] After integrating the generator, five more paired samples
gave the following totals in nanoseconds per 10,000 calls.

| Pair | Rust | K | K / Rust |
| ---: | ---: | ---: | ---: |
| 0 | 21699167 | 16335875 | 0.753 |
| 1 | 13786458 | 10953208 | 0.794 |
| 2 | 23586792 | 13651250 | 0.579 |
| 3 | 14847834 | 15658333 | 1.055 |
| 4 | 21662625 | 19229583 | 0.888 |

The median ratio was 0.794 with range 0.579–1.055. The generator
runs only at build time. The comparison used the same two 3,616-byte
evaluation buffers under concurrent compilation. The samples cannot
establish a speedup for the integrated adapter.
