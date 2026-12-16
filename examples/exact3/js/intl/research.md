# JS Intl port study

The lane pins are in evidence.json. The reference has four inline tests.
The first 27 fraction cases include all four inputs from the defaults
test. Three source edits changing decimal, percent and compact defaults
failed the Rust vectors. This pure projection has no allocation or
verification sites. It says nothing about precision of decimal conversion.
The example target in scratch appends a harness to the exact private
module source and links the unchanged library for public entry points.

## Decimal preparation

Base snapshot 006 number.lsrk supplies the internal shortest digit routine.
Inlining the fields import lets K request even ties without formatting
and reparsing scientific notation. The scale is applied to the decimal point
before rounding, with 660 stack digit slots and a separate 20-byte
significand. The API covers the scales used here (0 and 2). The oracle
includes all ten percent examples, raw extremes, NaN and infinity refusal,
padding to 255, carry and negative zero. The three inline catalogue tests
are represented. Scalar option equality is for well-formed encoded options.

[Raw paired samples](oracle/bench.txt) use 20,000 conversions to owned
UTF-8 strings per sample, optimized builds on this Linux host and a Rust
control after each pair. The first pair warms both arms. Median K time was
5.56 ms against Rust 3.27 ms. All nine pairs were slower in K. The 2,504
KiB high-water RSS includes both arms, allocator and harness. The binding
copies into a String and checks UTF-8. This cannot isolate kernel cost.
Keep shipping Rust.

## Wire format and integration

Base snapshot 006 text.lsrk supplies comparison and UTF-8 validation.
The remaining Postcard subset, sorted insertion, payload interning,
marker index, counts, exact and prefix search, and breakdown are local K.
Each builder edit reads an immutable previous encoding and writes a new
one. This simplifies rollback but copies the whole prefix on each edit.
Expect quadratic packing time. Payload offsets refer into one immutable
source. Callers must keep index and source paired. Duplicate hashes use
the last marker. Ties in Rust byte totals inherit randomized HashMap
order, so ordered comparisons use unequal totals. The index uses u32
offsets and supports at most u32-addressable borrowed input and storage.

The first provider replay failed insert_7 on all three arms. A variable
needle passed to eq_at compiled to length zero. Switching to base_compare
fixed this and a new bad-magic case covers an eight-byte impostor. The
compiler reproducer is in the lane BLOCKERS.md. A loop using a record
field bound required a temporary. The current record import trial does
not carry record arguments through helper calls, so private cursor and
wire records stay together in blob.lsrk.

Integration stages the two original crates in scratch. The stock source
is unchanged. The second build keeps both lib.rs files and the catalogue
test block byte-for-byte, reusing Rust data declarations for the ABI.
The generated bindings have their own crate so the original ban on
unsafe code still applies. The adapter owns Vec storage and conversion
to Rust return types. The collator test only asks for bad magic. The
catalogue tests do not construct any successful locale formatter.

## Embedded fallback

The K reader uses the two singleton marker hashes from the pinned ICU
marker IDs. It reads the three fixed-width likely-subtag maps and
VarZeroVec16 parents from the blob. It normalizes and steps language,
region and script priority with saved variants, subdivision and region.
Nine additional queries compare response bytes and resolved metadata
against a Rust provider constructed with small synthetic maps. This also
caught a mutation targeting the wrong occurrence of the root key. The
runner now requires unique mutation sites. Each repeated output check
uses a scoped view to release the shared loan before the next query.
Malformed cyclic parents terminate with a bounded search.

## Formatting from real data

oracle/pack builds the unchanged packer offline in its own small
workspace. A pruned 118,981-byte blob supplies the same payloads for
both arms. The Rust oracle uses the public IntlCatalogue API, then
projects the corresponding inputs from the provider to keep Pilot
vectors small. K parses ICU decimal symbols and digits, sign patterns,
plural relations and list patterns, including anchored sparse DFA
conditions for Spanish. The 31 groups exercise Indian grouping, Arabic
digits, percent sign order, cardinal and ordinal selection including
non-finites, and list inputs from zero to four items. Twelve mutations
failed. These checks isolate rendering from provider selection and
cache ownership. The K readers implement the pinned binary formats
locally. No external Rust formatter is linked into the adapter.

## State and additional formatters

K maintains FIFO ranges into the immutable blob and a compacting key
pool. No host map or callbacks. A hit does not promote the key. The test
generator emits Rust build count and occupancy after each request,
including failed validation, private extensions, overflow and reuse.
The public consumer in probe.rs exposed 33 mismatches on 2,417 lines.
Four-digit compact significands needed a grouping minimum of two.
The pinned locale parser rejects en_US. Two French failures remained.
Adding 1000 and 1200 exposed an incorrect pattern change when consecutive
powers share a divisor (66/68). A carry now compares the next power.
The replay passed 68/68 and the consumer traces matched byte for byte.

## Dates and provider checks

The original trial projected the static chrono-tz rows at build time.
The current implementation stores the table in K. The 597 names refer
to 339 distinct transition arrays. All 66,175 rows counted by name
matched the earlier unshared projection byte for byte. The oracle reads the same table to
make the UTC and three-zone subsets used by the smaller tests. K finds the transition
by UTC time, floors milliseconds, converts days on a March-based 400-year
cycle, interprets ICU packed Gregorian skeletons, names and glue, and
resolves BCP47 zone IDs and metazones through two ZeroTries. A missed
trie discriminator initially forced 56 localized names to GMT offsets.
Correcting the reader closed all 56 differences. Standalone short time
includes seconds in this reference. Combined short time omits them.
The date vector group replays a projected real blob, spring and fall
transitions, 2100, negative milliseconds, unknown zone, out-of-range
epoch, and per-call cache counters. The broader native trace now matches
on 3,358 lines. Other calendars, extension overrides and historical
timezone edge cases remain outside this evidence.

Blob hashes use the unmodified base 006 codec. Three invalid embedded
fallback tables now join the standalone corruption suite. Typed ULE
values are checked before loading the optional fallbacker. Unvalidated
lookup keys remain raw per ICU. Rust randomizes equal-byte breakdown
ties, so vectors use distinct sizes. K retains input order for ties.

## Case mapping and Gregorian checkpoint

Case conversion now reads the supplied CaseMapV1 CodePointTrie directly.
K validates the fast index and exception row bounds, reads deltas, simple
slots and full mappings, and applies contextual Greek, Armenian, Turkic
and Lithuanian rules. The Greek precomposed property bytes are transcribed
from icu_casemap 2.4.0, under vendor/ICU4X-LICENSE. The consumer compares
upper and lower outputs for every Unicode scalar in English in ascending
1024-code-point batches. This does not exercise every ordering of combining
marks. Twelve focused casing examples share one real provider vector.
The checkpoint had 109 passing groups, 73 refused mutations and 4,496
matching native consumer lines. The native probe includes the pruned
asset's refusal of unavailable calendars. A second asset is needed for
successful use of those calendars.

## Calendar expansion

With all calendar markers packed, the K Gregorian-only planner refused
valid dates. The new planner resolves explicit calendars and region
preferences before publication. calendars.lsrk handles solar and lunar
conversions, Julian-based epochs, Hebrew postponements, tabular Hijri,
Umm al-Qura, Japanese era codes, and East Asian month lengths and mean
solar terms outside the official tables. The first 1,320 English and
French comparisons found 64 differences in narrow eras, leap labels
and Hebrew month numbering. Extending to ten locales exposed numeric
override fields including Japanese first years, Han days and Hebrew
numerals. All 6,600 date lines then agreed. These sample eleven instants
per calendar and style, without exhaustively checking dates or locales.

calendar_data.lsrk transcribes month masks, leap ordinals and civil
new-year coordinates from icu_calendar 2.4.0 china_data, korea_data,
qing_data and ummalqura_data. Year selection and arithmetic run in K.
Marker IDs are the big-endian hashes from the corresponding ICU marker
types. The Persian correction years and calendar mathematics adapt
calendrical_calculations 0.2.4, including algorithms from Calendrical
Calculations by Reingold and Dershowitz. See vendor/CALENDRICAL-LICENSE
and vendor/ICU4X-LICENSE. No external Exact3 implementation is used.

## Locale keys, rollback and historic years

A 562-byte tag with seventy variants was valid in Rust. K rejected it
because its canonicalization workspace was only 512 bytes. K now sorts
subtags in place by reversing adjacent ranges. The caller lends one
byte of workspace per input byte and can grow the persistent key buffer
without changing any row offsets. The vectors check canonical order on
a descending input. The consumer checks parsing and cache construction.

A damaged Latin digit table returned `Ok(())` during K validation.
Rust returned a DecimalFormatter postcard deserialization error.
The K plan builder now checks that all ten strings are single Unicode
scalars before publishing a row. Changing the first byte of the English
list and cardinal rule payloads to 255 exposed the same problem in two
more categories. The old list count was (0, 0, 0, 1, 0), and the plural
count was (0, 0, 1, 0, 0). Rust kept all five counts at zero. K now
checks both joiners and all rule spans before publication. The sparse
DFA and the other ICU schemas still lack full typed validation.

The missing IANA marker in a valid empty provider previously reported
`Intl open status 1`. K distinguishes missing singleton markers from
malformed data. The adapter can now return ICU's marker-specific error
for that case. The native consumer checks full error messages for all
four reproductions. A separate K vector compares error status, cache
counts and builds after the damaged list and plural calls.

Year zero and two earlier dates increased the calendar trace to 8,400
lines. The first comparison exposed 132 uses of the wrong negative
year sign or direction marks in Arabic, Hebrew and Persian. The K
field renderer now reads the locale's negative prefix. A valid modified
English date pattern requests a lowercase Roman year. The supplied ICU
formatter produces mcmlxx, mmxxiv, mmmm and 5000 for the four test years.
The K reader implements the override and the boundary at 5000.

## Repeat timing

[Repeat samples](oracle/bench-repeat.txt) used the same percent2_20000
workload after the option and precision changes. Wall-clock medians were
5.085 ms in K and 3.019 ms in Rust. The Rust control median was 3.022 ms.
Ranges were 4.953–8.106 ms for K, 3.014–6.045 ms for Rust and 2.893–6.023
ms for the control. Eight of nine pairs favored Rust. Shared process peak
RSS was 2,480 KiB. These are two noisy runs of one conversion workload.
They cannot predict the cost of loading a full asset, evicting cache
entries or rendering dates. No shipping change is warranted.

## What this comparison establishes

The reproducible command is `./check.sh`. The Rust reference and adapter
build in separate scratch workspaces using the same Cargo release flags.
The adapter binds the K archive through generated wrappers. Its only
direct dependencies are that wrapper and icu_provider for Rust types and
response conversion. The carrier declarations and standard derives remain
in Rust. The runner retains the original test module and the dependent
sources. The one dependent test exercises a refusal on invalid magic. It
offers little evidence about successful formatting.

Inputs include every call from the inline tests, fixed extremes and a
deterministic xorshift stream. Seeds are 7421 for twelve extra damaged
blob bodies, 0x98bd12 for twenty option tuples and 13409 for nine raw
binary64 samples. Each build replays the unmodified K program and
generated assertions. For mutations only, the runner retains types and the transitively
reachable functions for the matching group. It skips the large zone
constant if the group has no reference to it.
Each source edit must match once and yield a reported test failure.
The runner rejects a compilation error without a test failure report.

The native consumer checks outputs, error strings and state transitions.
It covers twelve locale tags in the first sweep. It also compares case
mapping for each Unicode scalar, grouped in ascending order. The second
consumer uses a 152,877-byte asset, fifteen calendar tags, ten languages,
four styles and fourteen timestamps. These native comparisons overlap
the smaller cross-target vectors. The Wasm test driver instantiates the
compiled K suites directly in Node. The Rust adapters run on native only.

### Validation and workspace changes

The Rust and K consumers now corrupt nine more records in the same packed
asset. They damage percent lengths and UTF-8, compact lengths and row
offsets, currency data, relative day names, date and time patterns and
decimal symbols. Each comparison includes the exact error string, cache
lengths and build count. In each case both consumers report an ICU4X
deserialization error and retain zero builds and zero occupancy.
`validate.lsrk` checks the spans and nested rows before `intl_publish`.
The session carries the failing marker ID to the adapter for error text.

A call borrows separate resizable workspaces for number interpolation,
currency samples or date, time and zone parts. A short write returns -1.
`intl_grow` supplies the next capacity. The host retries on the same state.
Two more native traces enlarge individual payloads in valid blobs. The
percent output is 5,084 bytes with 251-byte grouping separators. The
combined date and time is 537 bytes after adding 514 bytes to the
morning label. Both outputs and cache counters agree with Rust. The
separate K test checks the 4,096-byte intermediate refusal followed by
success with exactly 5,083 intermediate and 5,084 output bytes.
The clock test warms a plan, tries a zero-length output and retries with
space, checking a single successful build across the three calls.

The coverage classification measures ownership. Exhaustive correspondence
with ICU4X for arbitrary damaged nested tables, simultaneous errors and
every BCP 47 extension is unproven. Until the second review, historical offsets in localized GMT
used whole minutes. Calendar extremes outside the tabulated years and
unusual name and era combinations have narrower differential coverage
than current dates. No runtime Rust implementation fills these gaps.

### Key storage growth

A separate native trace, now included in oracle/probe.rs, inserts 67
number keys of 2,886 bytes each, then revisits 66, 3, 4, 1, 3 and 1.
Each key includes 360 variants. A full 64-entry FIFO consumes 184,704
bytes, exceeding the initial 163,840-byte backing allocation. Rust and
K agreed on every validation, count and build total in the 73-line trace.
Both ended with 64 entries and 69 builds. Revisiting 3 before inserting 1
left 3 eligible for eviction. This checks storage growth, compaction and
FIFO order across calls in the native adapter.

## Compiler change during verification

Compiler update 2 changed the lane pin from dc92ac9b to 378c10b8 during
the first expanded run. The command stopped before writing evidence.

```
  File "/home/ccheever/k-port/lanes/js-intl/laser/examples/exact3/js/intl/oracle/run.py", line 232, in <module>
    assert evidence['compiler_pin']==(pins/'compiler-pin').read_text().strip()
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError
```

All results from that invocation are excluded. The runner now records
rustc and the compiler executable SHA-256, and checks that hash as well
as the lane pin at the end. The variable-needle reproducer in BLOCKERS.md
passed 1/1 on the new compiler. Provider comparisons continue to use the
explicit bounded views. All generated eq_at needles are literals.
Record imports still cannot remove this join because private cursor
records pass through helper calls.

The [first update 2 benchmark](oracle/bench-378c10b8.txt) uses Rust
1.100.1. For percent2_20000, median K time was 5.789 ms (5.508–6.072),
Rust 3.544 ms (3.231–3.755) and Rust control 3.399 ms (3.305–3.491).
K took longer in all nine pairs. Peak process RSS was 2,476 KiB.
The earlier measurements are retained as historical results only.

## Update 2 audit

The joined modules have unique definition names and no missing internal
calls. The generated `eq_at` assertions all use byte literals. This boundary
uses raw binary64 bits and fixed-width integer operations. It has no f32
arithmetic, Slice[i64] loans or arena requests. The Wasm tests use a
1 MiB stack. The largest individual test array is 65,540 bytes for the
65,535-byte list joiner. The K-only build can run with both `RUST_TREE`
and `LANE_ROOT` unset.

Each `kmutate` copy runs `oracle/mutate.py` on the sources within that copy.
The Pilot driver lowers the joined program, rejects IR errors and checks
each test with a 5,000,000 fuel allowance. The unmodified program has to
pass before any faults are attempted. The three base modules are unchanged
snapshot inputs. The application sweep covers the local modules including
the static calendar file and the built-in zone entry point.

[The repeat measurement](oracle/bench-workspace.txt) used the same compiler
and Rust 1.100.1 during mutation testing on the shared host. The median
for 20,000 conversions was 3.878 ms for Rust, 13.407 ms for K and
4.189 ms for the Rust control. Peak process RSS was 2,480 KiB. K took
longer in all nine pairs. These measurements include host allocation,
printing to owned strings and the K boundary. They only characterize
this conversion workload. The range of the K measurements was
5.929–21.003 ms, so comparisons across runs are sensitive to host load.

The independent sweep used the default seed 1 and up to 40 faults per
local file. The earlier sweep covered 20 files. Eighteen supplied 40
changes each. The static calendar
data and the forwarding entry for built-in zones supplied zero sites.
Of 720 changes, 697 were rejected and none timed out. The
23 remaining changes preserve the returned
values and state. These are arguments about specific edits. Sampling
does not establish exhaustive branch coverage.

The earlier sweeps exposed missing tests for malformed wire tables,
fallback chains, plural rows, DFA transitions, exact buffer lengths,
invalid date fields, currency affixes and Greek case mapping. The last
cache rerun followed two targeted fixtures for explicit numbering
systems and multi-scalar digits. It reduced three survivors to the
one redundant length check already enforced by `intl_checked`.

A focused cache run stopped because two boundary constants were emitted
twice. The linker diagnostic was `redefinition of 'laser_rom_failed_INTL_TEST_SYMBOLS'`
when reproduced in isolation. The driver now separates the test preamble,
checks declaration uniqueness and surfaces compiler errors even when
there is no JSON. The repaired cache fault failed two of its three groups.
All 59 focused formatter edits were also rejected directly by Pilot.

## Previous evidence

The preceding run used compiler 378c10b8 and
Rust 1.100.1. Each suite verified and built with Lean on both targets.
The native counts describe the library. The Wasm counts include tests.

| Suite | Groups per arm | Rejected edits | Lean native approved / residual | Lean Wasm approved / residual |
|---|---:|---:|---:|---:|
| Blob and fallback | 23 | 20 | 282 / 248 | 589 / 280 |
| Decimal and options | 30 | 11 | 168 / 159 | 257 / 159 |
| Full formatter | 128 | 59 | 1,386 / 1,528 | 2,687 / 1,747 |

All 181 groups passed on each of native O3, native ASan/UBSan,
Pilot and Node Wasm32. Each of the 90 targeted changes produced
a test failure. The four original catalogue tests and the dependent
collator test passed on the Rust reference and through K. The two
native consumers matched byte for byte on 4,587 public results and
8,400 calendar results. The full formatter includes the provider
and decimal functions, so adding the proof counts would double count
shared code.

## Clean checkout audit

The driver stages the pinned Rust crates in a separate writable directory
and uses the Cargo target under `$CARGO_TARGET_DIR/intl-check/cargo`.
A scratch generator run with a shared target reused an older binary and
missed both occurrences of the lower year bound. A fresh build emitted
them. Each run now compares both generated files with the committed
answers byte for byte. A mismatch leaves the newly generated files in
scratch for inspection. The default command writes the report to
`$CARGO_TARGET_DIR/intl-check/evidence.json`.

The toolchain identity comes from the environment pin, compiler hash and
`rustc --version`. Cargo reports library and executable paths as JSON.
The benchmark obtains peak resident memory from the child with `wait4`
and converts the Darwin result to KiB. I ran these checks on Linux x86-64.
The macOS arm64 path still needs an independent run.

### Date failures and cache state

Chrono accepts timestamps outside the range of ICU's ISO calendar.
At the earliest and latest representable instants the old implementation
produced `Jan 1, 262144 BC` and `Dec 31, 262142` and built a formatter.
Rust rejected calendar years -262143 and 262142 with an empty cache.
The expanded native trace caught this with the following check.

```
AssertionError: compare reference.txt and integrated.txt in .../intl-check
```

K now resolves the zone, checks Chrono's range, converts to local
civil time and checks the ISO year before looking up the locale or
building the formatter. The public error carries the signed year.
The ordinary millisecond interval at UTC is [-377705116800000,
253402300800000). The new replay covers both edges, the adjacent
milliseconds, invalid combinations and offsets that move the date
across a boundary. Date rendering reuses the converted fields.

The API returns strings, errors and enum values. It has no floating
result whose NaN payload could vary. Binary64 inputs, including both
signed zeros and nonfinite values, cross as raw bits. Decimal work
uses integer arithmetic and the shared shortest representation helper.
No platform math comparison is needed. The case mapper reads the ICU
payload in the supplied asset. The base snapshot's separate Unicode
case tables are unused by Intl.

### Runtime calls and limits

The provider consumer now covers empty registration, replacement,
duplicate bytes, checksum handling, exact and prefix lookups, missing
markers, counts, wire output and size breakdown. Defaults come from
`intl_default` at runtime. Only the public cache capacity uses a K constant
read during staging. Counts and borrowing accessors expose the current
K index, session words and backing snapshot.

For a separate Linux diagnostic I compiled the emitted `format.c` with
Clang `-O1 -fno-inline -fprofile-instr-generate -ffp-contract=off`, linked
the profiling runtime into the archive and ran the unchanged Rust tests
and both consumers. The first profile showed no calls to `intl_roman`
through the adapter. A Roman year override was already in the K replay.
The native consumer now applies the same valid pattern to years 1970,
2024, 4000, 4999 and 5000. The first four use Roman numerals and 5000
uses decimal. I merged the four profiles with `llvm-profdata` and
compared function counts with the declarations in all local K files.
All 136 local functions ran at least once. Both trace files still matched
the reference. Branch coverage remains unmeasured.

The insertion API cannot return an error. The adapter holds a refusal
until the caller asks for the finished snapshot. `intl_extent` checks
individual host lengths and totals against the u32 slice limit without
adding unchecked operands. Boundary tests use scalar sizes up to the
u64 maximum and short slice loans. They do not allocate 4 GiB.
Rust's internal `expect("just inserted")` follows successful insertion.
No public input tested could trigger that invariant. K returns the
published row directly and checks capacity before updating the cache.

### Mutation follow-up

The first new sweep left three changes in the provider and eight in
the date code. New tests check short and empty indexes, the two-word
empty header, missing date data, invalid name rows, leap labels, the
h11 noon rule, minimal symbol offsets and a short zone-label buffer.
One change in each module preserves the result. A sticky cursor error
also rejects the following length read, and cache row zero is impossible.

The additional sweep of the unchanged snapshot caught a missing
rounding case. The decimal 10^23 is exactly halfway between binary64
neighbors. The even significand accepts that endpoint. I checked the
three adjacent bit patterns against the pinned crate's
`f64_to_decimal_scaled` at scale zero with both precision options absent.
The [helper tests](oracle/vendor-tests.lsrk) include those strings and
the endpoints for UTF-8 decoding, encoding and ASCII conversion.
The snapshot includes unrelated facilities such as Base64 decoding and
parsing decimal text. The survivor table identifies changes in helpers
that no Intl operation can call. Those arguments apply only to this
crate's interface.

The [per-file counts and source hashes](oracle/mutation-counts.tsv)
cover 24 files at seed 1. Every unmodified copy passed. Local changes
account for 695 rejections and 25 survivors out of 720. The copied
modules account for 36 rejections and 84 survivors out of 120. No
mutation timed out. Among the 109 [survivor explanations](mutation-survivors.tsv),
82 concern base functions outside the transitive calls of the Intl
implementation, adapter and tests. The remaining 27 document equivalent
results for the changed operation. The sweep exits nonzero when any
change survives. The main check separately tests the 90 targeted faults.

## Earlier archive results on update 2

I exported the repository root at `af59efad9` with `git archive`
and ran the full check and benchmark on Linux x86-64 with fresh
target and cache directories. The K build also passed in that archive
with the Rust tree and reference pin unset. I compared SHA-256 hashes
and modification times of all 65 exported crate files after each step.
They were unchanged. A second archive at `c88af707d` built both K
targets and the Pilot driver with the Rust tree unset and passed 186
groups plus three snapshot tests. Its crate files were also unchanged.
I did not run on macOS arm64.

That run used compiler commit
`378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.

| Suite | Groups per arm | Rejected edits | Lean native approved / residual | Lean Wasm approved / residual |
|---|---:|---:|---:|---:|
| Blob and fallback | 23 | 20 | 290 / 248 | 597 / 280 |
| Decimal and options | 30 | 11 | 168 / 159 | 257 / 159 |
| Full formatter | 133 | 59 | 1,398 / 1,530 | 2,909 / 1,759 |

Each of the 186 groups passed under native O3, native ASan/UBSan,
Pilot and Node Wasm32. The suite rejected all 90 targeted changes.
The four original catalogue tests and the collator test passed on
both the Rust reference and the K adapter. Two native consumers agreed
byte for byte across 4,616 public results and 8,400 calendar results.
The formatter includes both smaller modules, so the proof counts
overlap. Native verification covers the library and Wasm includes tests.

The [raw samples](oracle/bench-audit.txt) include a Rust control.
The first launcher gave the benchmark a 24,536 KiB high-water mark.
Increasing the parent process allocation by 32 MiB increased the
reported child peak by the same amount. A small C launcher now uses
`fork`, `execv` and `wait4` to separate the benchmark from the Python
driver. I reran `check.sh bench` in an archive of `1acca1cfa`.
All exported crate files retained their hashes and modification times.

For 20,000 paired conversions the median Rust time was 6.920 ms,
K took 12.564 ms and the Rust control took 6.898 ms. Rust was faster
in eight of nine pairs. Peak RSS of the entire benchmark was 2,348 KiB.
This includes both implementations and host allocation. The measurement
covers only this conversion workload on a shared host.

## Independent audit and compiler update 3

The [response](AUDIT-RESPONSE.md) describes the failures, reproductions
and fixes. The current [evidence](evidence.json) supersedes the earlier
runs. Snapshot 006 now supplies the four vendored base files. The
formatter still performs its ICU and Postcard operations in K.

I tested a clean `git archive` of the crate and base snapshots at
`a20ae6240` from outside the crate. The Linux run used compiler
`2f0700f0c59dbe568fb89bcc0548a577065dcede` and
`rustc 1.100.1 (20ddd0171 2026-11-25)` with the existing offline Cargo cache.
The standalone K build, full check and benchmark left the modification
times and hashes of all 73 archived crate files unchanged. A second
archive at `920d79c3f` also built both K targets with an empty output
directory, relative paths and no Exact3 tree or reference pin in the
environment. All 74 files in that archive were unchanged.

| Suite | Groups per arm | Rejected edits | Lean native approved / residual | Lean Wasm approved / residual |
|---|---:|---:|---:|---:|
| Blob and fallback | 23 | 20 | 313 / 262 | 632 / 294 |
| Decimal and options | 30 | 11 | 168 / 159 | 257 / 159 |
| Full formatter | 141 | 62 | 1,453 / 1,588 | 3,095 / 1,839 |

All 194 groups passed under native O3, native ASan/UBSan, Pilot and
Node Wasm32. All 93 targeted changes failed. Native verification
covers each library and Wasm verification includes its tests. The
formatter includes both smaller modules, so proof counts overlap.
The 4 catalogue tests and 1 collator test ran unchanged against
each implementation. The native consumers matched byte for byte on
4,686 public results and 8,400 calendar results. The
instrumented control matched the public trace and each of the
30 independently selected adapter bypasses failed that comparison.

With seed `7259e1c319d6f50a`, the two consumers agreed on
1,000,000 locale validations including 484,989 successes. They compared
both canonical keys for each success. The same run compared
1,000,000 provider decodes (297,199 successes) and 1,000,000
catalogue opens (1,000 successes). The comparisons include exact
public refusal text, marker counts, payload counts and breakdown rows.
Equal-total ties have unspecified order. The tests first check
descending totals and then compare the sets of rows with multiplicity.

The seed-1 kmutate sweep covered all 25 implementation files. All
unmodified copies passed. It rejected 695 of 720 local changes and 32
of 120 vendor changes. The 113 survivors explain the nonzero exit.
There were no timeouts. Of these survivors, 87 touch helpers outside
the transitive call graph and 26 preserve the result. I replayed all
113 on the final joined code and ran the three vendor helper tests
under all three Laser test arms. The targeted changes above are separate.

The descending variant stress test ran 20 validations per size.
The per-call measurements were 57.99µs for Rust and 142.93µs for K at 500
variants, then 383.988µs for Rust and 652.291µs for K at 2,000. Both sizes
also produced the expected sorted keys. This is a timing sample.
The algorithmic bound follows from heap sorting the offsets and
emitting each subtag once.

The [benchmark](oracle/bench-audit4.txt) measured 9 paired batches of
20,000 conversions to owned output. Median Rust time was 2.638 ms,
K took 3.027 ms and the Rust control took 2.639 ms. Rust was faster
in 9 of 9 pairs. The whole benchmark process peaked at
2,380 KiB, including the two implementations and host allocation.
These times describe this workload on a shared Linux host.

I tested Linux x86-64 only. macOS arm64 remains untested. There is no
known implementation blocker. The generated cases sample the grammars.
They cannot establish parity for every malformed nested ICU payload,
combination of failures, historical zone or calendar extreme. At that revision the
localized GMT fallback used whole minutes. The K slice ABI has a u32
length limit. The coordinator's independent re-audit is pending.

## Round-2 audit, mutated providers and compiler update 7

[observed] The round-2 audit refuted `catalogue.rs`. On one million
mutated `minimal.bin` blobs, K's `from_postcard` opened 18,785 of
250,000 that Rust refused (finding A). The datetime path also named the
decimal marker where ICU names the date marker (finding B). Both
reproductions now match Rust byte for byte, and
[the audit response](AUDIT-RESPONSE.md) maps each change to its check.

[observed] Changing the method mattered more than any single fix. The
earlier grammar generator built synthetic frames, and only 1,000 of a
million opened. `oracle/providers.rs` mutates the real assets instead:
181,459 of a million open on seed `b10b5eed0006c0de`. It compares every
call on each opened catalogue. Successive runs found: IANA and CaseMap
deserialization, ICU's datetime load order, payload validation for
patterns, glue, names, eras, list DFAs and currency data,
`CurrencyFractions` rounding, glue literals outside the BMP, and a
regex-automata decode panic.
Each was ported before the next run. After the last fix, seeds
`b10b5eed0006c0de` and `5eed2026c0ffee01` each ran one million cases
with no difference from Rust. Earlier K builds had already run clean on
eight other seeds; the files and logs are in
[the response](AUDIT-RESPONSE.md).

[observed] Rust-judged vectors built from edited real data found what the
stream does not reach. A random mutation rarely produces a valid pattern
field that no locale uses. Edited patterns showed that K wrote the day of
the month for D, F and g, and that K refused a Japanese era without a
name, where ICU writes the era code. ICU's `LeapPattern` month names were
missing entirely. These are ported. A zone field inside a time pattern is
not: ICU formats it and K refuses it. BLOCKERS.md lists that refusal and
four others.

[observed] Authoring friction on 3214567e: no method on a literal, no
`>>` on signed values, no rebinding of derived views, no indexing of a
call result, explicit parentheses across precedence classes, and `out` as
a reserved name. BLOCKERS.md has reproducers. Each turned an ICU reader
that narrows a view into cursor arithmetic over one `let` slice. None
blocked a port.

[observed] Lean on the three groups: blob 330 approved / 273 residual
natively (update 5: 326 / 275), catalogue unchanged at 166 / 161, and the
formatter 1,868 / 2,040 (update 5: 1,513 / 1,640, with about 1,200 more K
lines). No approved count fell.

[observed] The check's variant stress sample measured Rust 61.3 µs and
K 207.5 µs per validation at 500 descending variants, and Rust 398.5 µs
and K 534.7 µs at 2,000. These are single samples on a loaded shared
host. The update 5 sample had K faster at 2,000. [inferred] The change
reflects host load as much as code, since the locale parser is unchanged.
I did not rerun the paired benchmark in this pass. The update 5 batch
result (Rust faster in 9 of 9 pairs) stands as the last measurement.

[observed] Weak evidence: the provider generator mutates three assets
(`minimal.bin`, `pruned.bin`, `calendars.bin`). Damage to data they lack,
such as other locales and attributes, is covered only by the Rust-judged
vectors. The two reported panics are
compared as panics, not by message.

## Second independent audit and compiler updates 4 and 5

The second review covered `3b5476346`. The current
[audit response](AUDIT-RESPONSE.md) explains F1 through F11 and the
three newly guarded edits. The compiler changed to
`9d7587d8ff26367b49c573e7b913cfbdd79e2d64`. I refreshed the four
vendored base sources from 006 before implementation work. Their
contents already matched. I made no edits to compiler or reference sources.

During the initial rerun the shared compiler changed to
`91ed8193ec878057442a32463ff2c33e4a7b57be`. All comparisons and 30
adapter bypass checks completed, but the final compiler digest assertion
failed. I discarded that run for evidence. The next export used copies
of the update 5 compiler and Lean checker verified byte for byte against
the installed binaries. The matching compiler sources for the Pilot
came from a Git archive of the update 5 pin. I stopped the preliminary
sweep when Cargo reused an earlier Pilot artifact and started it again
with a dedicated empty Cargo target directory. My first source
archive lacked `std/fmt_bytes.lsr`, required by the IR crate. Adding
the pinned `std` directory to the archive fixed the offline build.
To reduce disk writes in the second sweep I linked unchanged fixtures,
documentation and the constant zone table in scratch to identical
files from the clean export. Each trial mutated a private source copy
and joined its own K files. I rechecked every survivor separately.

### Observed failures

The fixed calls in `30cc6dd1f` produced 176 different rows before the
K changes. The initial exhaustive fallback comparison had 15,109
different lookup results. Of these, 15,015 were absent parent values
with nonzero padding. The remaining 94 were changes to the search path
through the key arrays. The first binary search revision still returned
`Some(DataLocale{en-001})` for parents byte 38 bit 0 where the reference
returned `Some(DataLocale{und})`. The fixed-width search keeps a
midpoint in the upper half, while the variable-width one removes it.
Using the corresponding algorithm for each table reproduced both
payloads and locale metadata on all 142,890 initial lookup cases.
The final check adds a fourth request per table change, with no root
entry, to exercise `IdentifierNotFound`.

The first 400,000 generated formatting cases after these fixes had
24 differences, all for a Hebrew date with a negative year and a
clock. For example, the date at -329388777496035 ms in PST8PDT needed
U+200E before the minus sign. A date-only formatter with Hebrew
numerals falls back to plain decimal for negative years. Adding a
clock loads decimal formatting, so the same negative year uses
localized sign and digits. K now pads before the significant digits
without computing a power of ten above the integer range.

Two new synthetic tests initially failed while under construction.
`test_intl_dates_flexible` expected the last transition an hour early.
The supplied high byte 4 encodes hour 19. The clock fixture in
`test_intl_dates_padded_year` retained the digit span from its previous
fixture and trapped with `slice.take(20) out of bounds (len=3)`.
The test clears that span before changing the source. I repeated the
mutation runs for all six changed files against the finished tests.

The first full run stopped at a stale mutation after the region map
changed. The assertion reported zero matches for `let n=t.regions`.
The replacement passes zero as the region count to the new binary
search. All 102 targeted changes failed their focused Pilot tests
before the clean run restarted.

A direct style value of 2 was insufficient to expose the compact style
guard. The next call also rejects scale 4. The separate compact ABI
test now supplies 2147483648. The checked product in the mutant traps
with `integer overflow: 4294967296 outside Scalar(U32)` under Pilot.
The unmodified function refuses the input with -2. I repeated the
compact sweep with that test enabled.

### Reproduction and scope

`oracle/domain.rs` calls the two public implementations independently.
The fixed regressions precede seeded generation. The date generator
uses every name in the committed zone table. The reference consumer
does its own name and offset resolution. Number inputs include bitwise
binary64 samples and neighbors of decimal power changes with several
currency and precision options. The domain check compares returned
strings or errors. The separate grammar check still covers a million
calls each to locale validation, blob decoding and catalogue opening.
The adapter bypass tests and fault sampling remain separate checks.

I tested a clean `git archive` of the crate and base snapshots at
`df7148ce7` from outside the crate. The Linux run used compiler
`91ed8193ec878057442a32463ff2c33e4a7b57be` and
`rustc 1.100.1 (20ddd0171 2026-11-25)` with the existing offline Cargo cache.
The standalone native and Wasm build had no Rust tree or reference pin
in the environment. The K build, full check and benchmark preserved all
77 crate file hashes and modification times. The compact ABI sweep
extension also has its own three-arm test.

| Suite | Groups per arm | Rejected edits | Lean native approved / residual | Lean Wasm approved / residual |
|---|---:|---:|---:|---:|
| Blob and fallback | 23 | 20 | 326 / 275 | 645 / 307 |
| Decimal and options | 30 | 11 | 166 / 161 | 255 / 161 |
| Full formatter | 159 | 71 | 1,513 / 1,640 | 3,322 / 1,891 |

All 212 groups passed under native O3, native ASan/UBSan, Pilot and
Node Wasm32. All 102 targeted changes failed. Native verification
covers each library and Wasm verification includes its tests. The
formatter includes both smaller modules, so proof counts overlap.
The 4 catalogue tests and 1 collator test ran unchanged against
each implementation. The native consumers matched byte for byte on
4,686 public results and 8,400 calendar results. The
instrumented control matched the public trace and each of the
30 independently selected adapter bypasses failed that comparison.

With seed `7259e1c319d6f50a`, the two consumers agreed on
1,000,000 locale validations including 484,989 successes. They compared
both canonical keys for each success. The same run compared
1,000,000 provider decodes (297,199 successes) and 1,000,000
catalogue opens (1,000 successes). The comparisons include exact
public refusal text, marker counts, payload counts and breakdown rows.
Equal-total ties have unspecified order. The tests first check
descending totals and then compare the sets of rows with multiplicity.

The additional public comparison used seed `c6af785ed67231a3`.
The two implementations agreed on 200,384 date rows including
validation, 200,188 number rows and 190,520 damaged-table
lookups. The generator used both assets and 597 time zone names.
The Rust and K streams have SHA-256
`79702991c48108fb8547c5dc15e4c4aeafa2e2f800fad4c7ebb1562bf1758e00`.

The seed-1 kmutate sweep covered all 25 implementation files.
Every unchanged copy passed. It rejected 694 of 720 local changes
and 32 of 120 vendor changes. The sweep exited nonzero because
114 mutations survived. None timed out. Of these, 87 touch helpers
outside the transitive call graph and 27 preserve the result. I replayed
the surviving changes under Pilot and checked the three vendor tests
and the extra compact ABI test on all three Laser arms. The 102 targeted
changes are separate from the sample.

The descending variant stress test ran 20 validations per size.
The per-call measurements were 46.572µs for Rust and 85.038µs for K at 500
variants, then 344.368µs for Rust and 313.363µs for K at 2,000. Both sizes
also produced the expected sorted keys. This is a timing sample.
The algorithmic bound follows from heap sorting the offsets and
emitting each subtag once.

The [benchmark](oracle/bench-audit6.txt) measured 9 paired batches of
20,000 conversions to owned output. Median Rust time was 2.706 ms,
K took 3.270 ms and the Rust control took 2.662 ms. Rust was faster
in 9 of 9 pairs. The whole benchmark process peaked at
2,332 KiB, including the two implementations and host allocation.
These times describe this workload on a shared Linux host.

I tested Linux x86-64. macOS arm64 remains untested. No known
implementation blocker remains. The generated cases sample the public
domain and cannot establish parity for every combination of malformed
nested ICU data, simultaneous failures, historical zones and calendar
extremes. The K ABI uses u32 slice lengths. The coordinator's
independent re-audit is pending.
