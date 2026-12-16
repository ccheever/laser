# Apple ordering research

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Validation

[observed] The resumed parse slice accepts the five inline failure
fixtures and both successful byte sequences. All 48 tests agreed on
three arms. Scratch pairs can be discarded on refusal. The caller owns
the transferred bytes. Base 006 text supplies Rust-compatible UTF-8
and whitespace. The group uses portable lengths per LLP 0041.004.

[observed] In [nine paired 50,000-call batches](oracle/parse-baseline.jsonl)
on this shared Mac the median paired K/Rust ratio was 5.25, range
1.82–10.07. Each array gives elapsed ns then process peak RSS in bytes
(2.74–2.82 MB across arms). The noise arm repeats shipping Rust.
The provisional projection reconstructed Strings from span pairs.
This is weak evidence about allocation and strong reason to keep Rust.

[inferred] The repeated Unicode scans deserve an ASCII fast path after
integration. The slice format suffices. No language change proposed.
The lane brief disallows reviewers, so Astra 6.3, Fable and Neon seats
remain open. All assessments here are the author's.

## Address verification

[observed] The verifier indexes the requested names in K arenas and
fills each slot only once. It compares scalars including replacement
characters on invalid map bytes. The differential now checks exact
diagnostics. The private scratch test covers the two-cell boundary
missed by the original parser mutations. A locally named copy of the
symbols group's Debug transitions supplies Rust string quoting.

[observed] [Eleven pairs per workload](oracle/baseline.json) with the
Rust API projection gave median ratios 3.32 for parse, 2.75 for map
and 3.07 combined. Arrays contain elapsed ns and peak process RSS
in bytes. Ratios include 95% bootstrap intervals and repeated Rust
controls. The comparison links the original module with rustc -O.
The surrounding Swift link and filesystem work are outside this timer.

[inferred] ABI projection and repeated decoding may dominate these
tiny fixtures. Keep the first-address rule and check larger inputs
before considering design changes. No grammar extension needed.

## Private stages

[observed] The K stage tracks collision count, pending identity,
unwritten bytes, cancellation and release. It issues mkdir, exclusive
open, write, flush, close and remove requests. The Rust shim retains
the file handle and allocates process tickets. A rejected completion
does not move the write cursor. Closing after a failed write preserves
the first error. The native replay exercises all 64 collisions and
the late cancel path, including cancellation after close.

[inferred] A completion record is easier to read than indexed words,
but the shared deconstructed format lets the link group consume this
job without ABI changes. No new syntax or compiler change proposed.

## Initial Rust test inputs

[observed] The core graph replay supplies both complete Cargo tree
outputs at run time. Schema fixtures use vendored kernel/schema
routines. Plan replay takes the complete encoded bytes from the
Contract compiler at the exact test boundaries, including the one-byte
source edit, then computes the budget result and error text in K.
The compiler and ledger TOML are Rust test setup. Apple stamp supplies
the plist renderer. The tool fixture owns only projections for canonical
JSON launch and world inputs. It uses base 006 pull, with extra fields
and numeric conversion in the test graph only.

[observed] The Swift host builder, the before-compilation refusal and
the private options construction are outside the ordering surface.
The fixture oracle includes a copy of the private Rust options and
manifest helpers in scratch. It runs the original launch tests as
Rust too. Their success gives no evidence of porting the Swift text
generation. The initial checkpoint left the file partial. See the Update 6 replay below.

[inferred] Keep the small helper projections test-only and remove
them as the publication and Swift groups supply the real interfaces.
No language extension needed for these cases.

## Integrated baseline and decision

[observed] The [check.sh bench run](oracle/integrated-baseline.json)
used the complete K archive and optimized Rust with the shipping
order_file.rs module. One process per arm repeats 50,000 calls, including
Rust public value conversion and destruction. The two implementations
share a binary. Each pair alternates the first arm. A third Rust sample
estimates noise. Raw arrays are elapsed nanoseconds and maximum resident
bytes from getrusage on macOS. The columns below show medians over
eleven pairs and a paired 95% percentile bootstrap with 2,000 resamples.

| Workload | K/Rust | Interval | Repeat Rust/Rust | Rust RSS bytes | K RSS bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Parse two symbols | 3.46 | 3.35–3.55 | 1.04 | 2,785,280 | 2,785,280 |
| Check two addresses | 2.87 | 2.69–2.97 | 0.92 | 2,719,744 | 2,736,128 |
| Parse then check | 3.31 | 3.23–3.49 | 1.00 | 2,850,816 | 2,883,584 |

[inferred] Keep Rust. These timings include both the format conversion
and the algorithm. Peak RSS describes the process and does not measure
allocation counts. Neither a complete Swift link nor a large live map
has a timing result. A later optimization pass should separate scalar
decoding, index allocation and the cost of projecting Vec<String> into
bytes and spans. Compare an ASCII path and direct span reuse on that
larger workload before changing the language.

## Checks that initially missed a fault

[observed] The first bypass run stopped with
`ValueError: undetected bypass at_ordering_size`. The parser's own
guard produced the same error. The independent size boundary now tests
the exported size result. K mutations also exposed insufficient checks
for a short span list, name prefixes, a leading blank line, private
directory capacity and filesystem messages. Added small replay cases.
Two equivalent edits are documented in mutation-survivors.tsv.

[observed] The first Wasm log reader expected native CheckIr text and
raised `AttributeError: 'NoneType' object has no attribute 'groups'`.
It now reads both formats and checks the Wasm runtime results.
An early fixture join tried to include unrelated font and asset
selectors and failed with LSR0102 for plan_is_portable_asset_path,
base_ascii_eq and cl_serialize_custom_font_stacks. The fixture join now
includes only the exact helper bodies used by the stamp renderer. The
vendored files remain byte-identical.

[observed] The lead's combined.build joined 207 source files in scratch
from controls, diagnostics, symbols, ordering, selection and seeds.
Lean approved 7,441 of 11,823 sites. All other checks remain at run
time. No shared record changes were necessary. The native production
archive was byte-identical in the standalone rebuild and the Cargo
overlay. Of 60 sampled operator and condition changes, 58 were
refused. The two equivalents are a redundant sign branch on a packed
length and a trailing CR at EOF. The escape transition data had zero
operator sites, so the check separately compares 1,831 transitions
computed from every Unicode scalar by the pinned rustc.

## Repository gate

[observed] The combined npm run check timed out under shared load.
The budget scan passed. The remaining output was

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.04s.
```

[observed] All four components passed individually. The cap scan
checked 12,694 source files and seven budget categories. The cap tests
passed 22/22 and the issue formatter passed. The reference checker
reported 328 LLP documents, 2,171 references and 49,152 files with
zero errors and zero unchecked references.

## Ownership at the host boundary

[observed] The K call returns checked spans into an immutable byte
loan. AtValidatedOrderFile and AtStagedOrderFile in the shared file
describe handles for a caller that stores those loans. The scalar ABI
does not pass either record. The Rust overlay materializes its required
Vec<String> from the spans. It drives the public calls in sequence,
unpacks argument frames and keeps the retained file path live. The
only process-global state is the host's atomic ticket. Operation 28
requests it. The K job owns retry and publication decisions.

[observed] No declaration was duplicated. The join retains private
helpers for text, validation, the live index and writers. Record imports
cannot replace the host's process-global atomic counter. The four
standalone original tests and four adapter tests passed. Probes compared
frozen input after replacement, exclusive collision and cleanup,
environment absence, empty and missing paths and a configured order.
The eligibility of the source row rests on K owning the algorithm and
requested effects. The host and its Rust data projections earn no
additional source credit.

## Initial integration result

[observed] The checks ran in stages. Both Cargo examples reproduced
the committed vectors byte for byte. The separately rebuilt archive,
bindings and test sources agreed before combining the results. All
nine schema files and three stamp files compared byte for byte with
kernel/schema and apple/stamp. The 86 ordering and 40 fixture tests
each passed on optimized native, ASan/UBSan, Pilot and Wasm. The
generated comparisons matched for 1,000,000 parses and 1,000,000 maps,
including 254,684 successful map checks. All 15 skipped ABI exports
and seven fixture changes were detected.

[observed] The overlay passed all 12 assigned tests. Four inline tests
called K. Four launch and four external tests used the surrounding
Rust crate. The external and launch K evidence comes from the separate
fixture replay. The macOS dependent passed 128 tests across 14 suites,
with 77 ignored. There is no claim that those tests call ordering.

[observed] The wider library run and a stock control with the original
Rust module and no adapter build script failed at ratchets_tests.rs
line 119. Both returned Cargo status 101. The diagnostic was

```
ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
Swift has 23066 lines, ceiling 23000; reduce its source
test result: FAILED. 423 passed; 1 failed; 43 ignored; 0 measured; 1 filtered out
```

The stock control ran just that failing case and filtered 467. See
[evidence.json](evidence.json) for both outputs. No ceiling was changed.
The one excluded library test calls terminate(1) outside the process
fence. The rest of the crate's external suites were outside this
group run. No rung 3 claim. The normal checker propagates failure
after writing evidence. Only the build and benchmark modes passed
as standalone commands.

## Update 6 launch replay

[observed] The full pre-change check on 335a4d45 reproduced the
earlier ordering and fixture counts. The stock control and the
overlay still failed the Swift ceiling. The adapter and production
ordering sources were unchanged in this pass. The assigned overlay
tests passed again after the temporary oracle was removed.

[observed] All four launch tests now replay. The old fixture began
with serialized Rust plist fields. The new input is the manifest,
identifier and call arguments. K builds a table of container extents
and decoded strings, sorts world entries, checks launch types and
defaults, constructs the app scheme and appends registration and query
schemes. The K stamp renderer receives K-built fields. The original
Rust methods run in a sibling test in scratch and supply the reference
results. No source extraction or Rust serde derive runs in an adapter.

[observed] K checks the original app schema and three modified schemas.
The preflight compares the JSON pointer and suggested type from the
real build refusal. A valid link value reaches the missing contract.
K checks windows, router strings and Prop bindings from both compiled
plans. Its Swift output is the set of complete declarations observed
by the four cases, with the absence checks also compared to the entire
Rust Swift output. This is a local test projection. It does not supply
a general Swift emitter or replace the Contract compiler. Rust supplies
compiled columns, the schema bytes and all oracle answers.

[observed] The launch archive received 1,110 approvals and retained
701 checks. The 126 launch vectors include the original cases and
generated boundary examples. The combined fixture replay passed 142
tests per arm. Wasm retained 699 checks after 1,279 approvals.
The native differential checked 1,000,000 JSON documents through
the schema and manifest entries. Of these 949,447 parsed and 50,553
were refused by both sides. The schema predicate accepted 24,243.
The generator includes every tag byte, invalid UTF-8, a lone surrogate,
control characters, the nesting limit, an escaped pair, duplicate
schemes, whitespace and an 8 KiB query forcing an output resize.
On 1,000,000 additional plan comparisons the Prop and Style cases
agreed with supports_multiple_scenes. The new interface has no
floating-point parameter. Each of the three skipped calls failed its
own comparison. The oracle owns no production entry.

[observed] The first run reported 137 passed and one failure on
test_hooks_11. The split declaration requires both window hosting and
a split. K initially checked only the split. Added the missing gate
and an enabled case. The first combined scene mutation run missed
test_scenes_3 and test_scenes_7 because the changed property predicate
could accept an unrelated binding. The checker now tests the two
branches separately. The initial mutation script also referred to
the old parameter name out, which K refused with LSR0002. Renaming
it result_buf fixed the call sites and the mutation targets.

[observed] The first sampled pass exposed unchecked short storage
at the four-byte field length, WorldView and the shared app declaration.
The private tests now stop at those boundaries. The remaining world
comparison mutation changes which empty buffer is compared when the
map has zero entries. See mutation-survivors.tsv. The 29 named mutations
include before-compilation refusal, scheme order, list membership,
view selection, window creation and tested Swift lifecycle output.

[inferred] Keeping the decoded pool local and lending scalar spans
makes ownership clear. The world map uses ordered row indices and
insertion sort for these small manifests. This is unsuitable evidence
for scaling to arbitrary app catalogs. A shared record file or callback
would add no value to this single-owner replay. There is no duplicate
record definition or stored Rust callback. No compiler change proposed.

## Updated paired sample

[observed] The [new eleven pairs](oracle/update6-baseline.json) repeat
the earlier protocol on the same shared machine. Each median is a
paired time ratio with its 95% interval. RSS is peak process bytes.

| Workload | K/Rust | Interval | Repeat Rust/Rust | Rust RSS | K RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| Parse | 3.91 | 2.57–5.54 | 1.02 | 2,768,896 | 2,785,280 |
| Map | 2.82 | 2.68–3.09 | 0.99 | 2,719,744 | 2,736,128 |
| Combined | 3.15 | 2.94–3.22 | 0.98 | 2,818,048 | 2,883,584 |

[inferred] The wide parse interval limits precision. None establishes
parity. These are ordering benchmarks. Fixture generation and a Swift
link are outside the timer. Keep the shipping Rust implementation.

## Final verification

[observed] On the final fixture suite the sampler rejected 11 of 12
edits, including both short Swift writes. The unchanged production
files rejected 58 of 60 on the pre-change run. All three survivors
are listed with their reasons. The final standalone run passed 86
ordering and 140 fixture checks on each target. The two live Cargo
graphs raise the fixture count to 142. All 12 assigned Cargo tests
passed using the restored ordering overlay.

[observed] The repository commands ran separately under the compiler
team's shared-load guidance. The budget scan passed all seven categories
across 12,693 source files. All 22 cap regressions and issue formatting
passed. The reference check reported 328 LLP documents, 2,171
references, 49,163 files, zero errors and zero unchecked references.
The earlier aggregate timeout remains recorded above.

## Independent audit follow-up

[observed] The old duplicate chain took 63, 458 and 1,983 ms for
5,000, 10,000 and 20,000 copies of `a` with the same number of
identical rows. These single trials on a busy machine only reproduce
the problem. The chain included every position, including already
resolved duplicates. The revised index keeps one address per distinct
name. A separate arena retains the ordered row indices. A hash bucket
can still contain distinct colliding keys. With one repeated name the
work is linear in the requested bytes, map bytes and positions. The
scale check observes one row even for a million requests.

[observed] A sparse 4 GiB map caused `OverflowTrap` at the adapter
unwrap before the old binding read a byte. A separate K call now
continues the scan over bounded map and name loans using u64 offsets.
It can resolve an early match without touching the rest of that map.
No scalar or header straddling the window is decoded prematurely.
A short final header initially caused `BoundsTrap` on generated case
189. Checking length before each eq_at fixed it. The million-input
rerun exercised windows from 12 through 47 bytes. The ABI edge test
uses reduced thresholds to cross the name-pool and span-count limits
without allocating a 4 GiB set of Strings. No fully populated multi-GiB
string or physical 4 GiB Rust reference conversion ran on this host.

[inferred] The fallback trades time for bounded extra storage. It
can scan the entire map once per request, except for adjacent identical
names covered by a single loan. Profile large distinct-name maps
before extending this path. No language extension proposed. K owns the
scanner state and the oversize path needs no callback or borrowed Rust
collection. The host lends bytes and assembles the requested public
value. Names are opaque even when they contain the placeholder bytes.

## Audit paired measurements

[observed] The [raw pairs](oracle/audit-baseline.json) use the same
optimized shipping module and public adapter, 11 alternating pairs
and 2,000 paired median bootstrap resamples on 3214567e49. The first
three batches each run 50,000 iterations. The last measures one
verification with 100,000 copies of `a` and 100,000 live rows at
increasing addresses, excluding input preparation. RSS is median
whole-process peak bytes, including input creation. The last two
columns and the repeat control use separate process runs.

| Workload | K/Rust | 95% interval | Repeat Rust/Rust | Rust RSS | K RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| Parse | 3.70 | 1.46–5.13 | 0.65 | 2,768,896 | 2,785,280 |
| Map | 3.15 | 1.96–5.47 | 1.62 | 2,703,360 | 2,686,976 |
| Combined | 3.47 | 3.28–4.91 | 1.21 | 2,801,664 | 2,867,200 |
| Repeated | 0.96 | 0.68–1.36 | 0.99 | 9,814,016 | 11,649,024 |

[inferred] The repeat controls show substantial scheduling noise.
The repeated workload has no clear winner. Ordinary verification,
parsing and the combined path remain slower. Keep Rust. The combined
path includes the public projection but no full Swift link or separate
shipping app timing. A future profiling pass should separate the cost
of packing spans from hashing and scalar decoding.

## Audit verification details

[observed] The compiler matched the configured Update 7 pin 3214567e49.
On the old source the native approval count rose from 317 to 318 of
455. On the revised program it reached 355 of 512. The launch archive
rose to 1,148 of 1,868. The checker joins a single entry per test file,
requires the version 2 entry to be complete and compares the reported
names with the declared tests. The new assertions on the hash, window
reuse and completion identity increased the ordering Wasm approval
count from 889 to 903 with 289 residual checks. The number of tests
stayed at 104.

[observed] The first probe without a window-specific witness accepted a
bypass of at_ordering_window. An inversion through the 12-byte adapter
now requires its exact Rust error. Omitting any of 16 entry points
fails. The fixture checker independently rejects three launch bypasses.
The four batches of 12, 9, 6 and 2 fixture edits failed 50, 60, 52 and
3 tests respectively. The fresh map, format and stage sweeps rejected
47 of 48 faults. The only new survivor was the first of two identical
end-of-window checks. See AUDIT-RESPONSE.md for the initial misses.

[observed] The combined npm run check again exceeded its 60-second
budget. The caps test, issue and reference steps reported ETIMEDOUT
and the wrapper reported four failures in 60.16 seconds. Unmodified
individual runs passed all seven budget categories (15,352 source
files), 22 cap tests and issue formatting. The reference checker
reported 337 LLP documents and 2,288 references across 58,247 files
with zero errors and zero unchecked references.

[observed] An archive of the committed group at 36f0768e09 in an
empty directory with a new target passed `./check.sh differential`.
AT_BASE_SNAPSHOTS named the checkout's snapshots. The tracked evidence
in the copy remained byte-identical to the starting file. This
macOS arm64 run used the same production source hash as the full
integration run. The last ordering test assertions were added while
that longer run was already underway. The committed evidence uses
the clean replay's rung 1 and 2 results and the full run's integration
results. Linux was not exercised here.
