# Core Text port study

## Update 7

[observed] The [second audit response](AUDIT-RESPONSE.md) describes the
three stale peers, the missing table and proof observations, and the
native table limit. The current [coverage](coverage.csv) still has two
complete sources at rung 2 and five partial sources. The check compares
vendored peers before compilation. The matching base snapshot was 007.

[observed] The custom stack cache formerly kept packed u64 rows in a
Rust vector. CtSession now keeps the plan and face in an arena. Its
lookup returns a separate presence bit so even face 0xffffffff can be
stored. Replacing a plan reuses its slot. Re-registering a stack
compacts every style of that stack out of the arena. System refresh
clears the owner. The host supplies the actual CTFont handles. The
catalogue comparison exercised lookup, insertion and invalidation and
matched 480 stock requests. This does not cover every font API call.

[observed] The archive at 751da5b679 used compiler 3214567e. Optimized
native, ASan/UBSan, Pilot and Node Wasm passed the same 110 ordinary
checks and 32 compiled controls. Lean approved 1,240 of 2,408 native
sites and 3,561 of 5,509 Wasm sites with tests. The version 2 report
listed each test once. The check also built the session by direct
import and as part of the joined implementation. A separate run with
no Rust tree passed all replay checks and exited 2 with incomplete
status. An earlier portable run on the same Mac compared the raw Rust
parsers and passed 141 replay checks before the font-capacity addition.
Neither portable run provides a Linux result.

[observed] The live oracle regenerated the committed binary inputs. The
fixed table observations compare every glyph. Generated observations
check the flags and probe every two-byte field as a possible glyph in
addition to boundary values. They do not exhaust every glyph on every
generated table. Per table family, one million inputs came from bit
changes or truncations and one million from field generation. The
latter vary both ends of a range and choose matching code points for
format 12, including sums that wrap to a nonzero glyph. A separate
test exercises 1,048,576 buffers in each CF decoding mode. Computed
NaNs compare by class. Other float results include the sign of zero.

[observed] The release [recorder](oracle/record.rs) produced these
[eleven timing pairs](oracle/bench-update7.txt) on the shared machine.
Rust took a median 20.80 ms per 32 passes and K took 153.49 ms.
The storage capacities were 56,960 bytes for Rust and 50,116 for K.
This measures refill with reused storage and excludes the copy into
u16 CFString storage. These capacities do not measure peak memory.
The timings varied substantially with system load.

[observed] The [verification summary](AUDIT-RESPONSE.md#update-7-verification)
records the failing integration gate. Stock and mixed agreed on source
failures and diagnostics. The two plan-specific Apple tests completed
41 and 38 distinct K calls. All 107 independent bypasses were refused,
including the table preflight and the new resolution operation.
The [case ledger](oracle/cases.tsv) counts only completed calls.

## Update 6, historical results

[observed] On compiler 335a4d45 the unmodified baseline in a fresh
archive passed 106 replays per target and refused 95 skipped calls.
Lean approved 1,114 of 2,060 release sites. The Apple gate exited 1.
The stock and mixed failures agreed. The earlier direct arena export
reproductions tested the wrong interface for persistent storage.
The generated native session can keep a K arena between calls.

[observed] The K session stores full keys in sorted `CtEntry` rows.
Values grow into a new span when the old one is too small. A replacement
can leave unused capacity until the next reset. The scalar cache resets
at 2,048 keys. Word insertions, upgrades and full clears follow the
directory operation. The live 8,213-operation trace reads each hit back
through the generated owner and compares the saved count with Rust.
The bounded-push tests in `oracle/pressure.py` exercise rollback after a
partial write and a failed publication without exhausting machine memory.

[observed] `CtWindow`, `CtRun` and `CtGlyph` live in separate arenas.
The fifth window compacts all four surviving text and glyph spans.
Exact matches consume a run. A substring advances its own cursor before
the host can request the next overhang measurement. No persistent Rust
window, scalar template or packet vector remains. Reallocation during
the Wasm bank test detached the JavaScript result view. Reopening the
view after the call preserved both the ABI status and boolean checks.

[observed] Numeric font records, names, stack kinds and bundled paths
now cross the boundary during registration and retrieval. Sorting
and storage happen in K. The owner can take bytes and words, while
the ordinary source mapping export accepts a typed `Slice[CtSource]`.
The adapter still projects Flow cells and CF runs into those inputs.
The ABI projection and copies have a cost. The UTF-16 timing does not
measure the session or the end-to-end shaper.

[observed] Varying the line metrics independently exposed a signed-zero
error in a face maximum. `ct_max64` and `ct_min64` now handle zero ties
and unordered inputs. A generated probe varies each direct float argument
over 14 values, including ±0, ±infinity, NaN and both signs of the least
subnormal. It compares raw bits against the original private helpers
where callable and against expressions from the pinned line implementation
otherwise. Those expression probes do not establish full differential
coverage for `ParagraphLines`. A separate 393,216-case test compares CF
buffer termination, malformed sequences, truncation and strict path handling
against Rust string conversion.

## UTF-16

[observed] The first slice uses base snapshot 006 text.lsrk unchanged.
The record program consumes the glyph and paragraph TSVs and engine
captures read by fast_path, certify and judge. It compares the two public
arrays and every byte and unit position with Rust, then records the arrays
and sampled queries for the three execution modes. The 419 strings include
empty text, NUL, surrogate pairs and scalar boundaries. This is evidence for
conversion only. It does not replay the containing layout tests.

[observed] [Raw paired samples](oracle/bench.txt) show a loss in all 11
pairs. Median times were 5.50 ms in Rust and 49.44 ms in K per
32 passes over 419 inputs, about 9 times as long. The two-pass K writer validates and sizes before writing, where
Rust starts with a valid str. Capacity reflects Rust growable buffers
versus caller-preallocated K storage, excluding the adapter's u16 copy.
K writes four bytes per code unit. Neither peak memory nor a speedup
can be inferred from the smaller capacity on this particular sequence.
The machine was shared. The measurement times refill and length
consumption after a full equality pass, excluding index lookup.

[observed] On this Mac the default lld invocation failed to locate system
symbols including bzero and printf. The SDK clang driver in oracle/env.sh
keeps sanitizer flags and omits only the lld override. Cargo's optimized
objects require a matching ThinLTO link.

[observed] The [update 4 repeat](oracle/bench-update4.txt) lost all 11
pairs again. Median wall time was 6.41 ms for Rust and 45.44 ms for K.
The same storage capacities were reported. These are separate runs on
a shared machine. Their difference does not isolate a compiler effect.

[observed] Running `record bench` from the earlier release comparison
produced [eleven more pairs](oracle/bench-steer.txt). Median Rust time
was 3.11 ms and median K time 27.70 ms. Rust won every pair. Retained
capacities were unchanged. The benchmark includes neither CFString
creation nor the K adapter's u16 copy.

[observed] The [audit repeat](oracle/bench-audit.txt) from the refreshed
release recorder matched the same vectors and capacities. Median time
for 32 passes was 5.90 ms for Rust and 33.10 ms for K. All 11 pairs
favored Rust. The machine was running other checks during this sample.

## Face certificate

[observed] K uses six 1024-word bitmaps for the entire CGGlyph domain,
then three words for decision flags and the two optional IDs. The 49,176
byte loan replaces sparse vectors and two linear membership searches.
The left and right lists are private membership sets. Their insertion
order is not exported. Explicit pair coverage streams through each set
without expanding potentially overlapping ranges. Class-zero values,
an ignored base glyph and the outermost backtrack coverage affect
different proofs. Truncated class indices follow the reference's
comparison with Some(0), which differs from rejecting every short read.

[observed] The harness links the original crate for font data and compiles
its unedited private certify modules beside the observer. Native differential
checks compare every published bit on the fixed vectors and real font tables.
Seeded generated inputs compare acceptance and flags for layout tables, both
the glyph and mask for cmap. They also check sampled members in every published bank for each accepted layout. They do not compare every bit of a generated
layout set. The K replay reconstructs all public sets on synthetic inputs.
A failed table parse leaves unpublished scratch that the next call clears.
The adapter keeps native CF lifetimes, grows the borrowed overhang storage
and projects the test-only membership views.

## Shaping

[observed] The layout API validation, paragraph storage and shared
records, layout units, text engine whitespace and shared records, and
typeset paragraph protocol and types are vendored verbatim. The join
removes two import lines from the build stream. Layout records have
nested fields and floats beyond the sibling import subset. There is
no private fork of a shared type. The typeset trait and its callback
remain Rust at the host boundary. No local stand-in is used.

[observed] Shaping uses the layout validator. A single K predicate for
a cut handles Thai marks and barriers, hyphens, CJK and spaces. The first
pass requests sorted unique missing bounding rectangles. A second pass
over the same glyphs observes the updated cache. This recomputes candidate
cuts. The Rust adapter still copies the run into scalar lanes and owns
CF extraction. The native scalar comparison covers every Unicode scalar,
the portable replay checks both ends of each constant range. Geometry
vectors use actual system face runs with perturbed widths.

[observed] CF token locations and lengths now enter K as signed pairs
in 64-bit lanes. K converts start and end to clamped byte positions
before sorting and deduplicating. This matters for a boundary inside a
surrogate pair. Two UTF-16 offsets can name one byte offset. The mixed
fast-path oracle compares actual tokenization with the uncached host.

## Word cache

[observed] The directory, packed 64-byte keys, probes, safe upgrades,
8192-entry eviction, lookup and batch selection now run in K. Each insert
asks for a storage length before publication. Rust lends the index array. The K session stores the packets in its
word arena, indexed by one-based slot. The directory has a 64 KiB initial index,
then 88 bytes per word before glyph payloads. The first bucket scan is
linear. A borrowed owner arena cannot yet produce the slice consumed
by the directory kernels. The native trace checks
8213 operations against the unmodified WordCache including a full clear.
The portable vector checks the first 16, plus refusal and retry tests.

## Font selection and line breaking

[observed] K selects weighted ranges, expands compact and styled names,
checks normalized family matches and emits generic candidates. Forty
requests observed the generic cache slot and resolved PostScript name.
They reached the installed first candidate where one exists. Fallback
candidates are weaker evidence. Rust retains the catalogue and handles.

[observed] The reference wrap function yielded 380 answers covering all
360 primary combinations plus mixed-style and secondary refusals. Unit
conversion includes non-finite values and rounding boundaries. K also
takes line starts, Core Text suggestions, advances and exclusion results
and returns requests and decisions. The later placement pass below moves tab overflow, discretionary
hyphen choice and glyph coordinates into K.

[observed] The harvest cursor now tracks byte, glyph, cluster, previous
failure and the candidate being measured. The K driver resumes after the
host supplies a missing overhang. It retains earlier published words on
a later space mismatch. Assembly produces an ordered sequence of payload
slots and cluster bases, then K rebases the host's glyph rows. The fallback
window search in K distinguishes a consumed run from a certified slice.
It validates both adjacent clusters before requesting a bound. The later cascade pass below replaces the first Rust selection loop.
Window retention remains a Rust operation.

[observed] The seeded UTF-8 generator produced 566095 valid strings and
433905 malformed ones. It compares both arrays and two sampled conversions
on valid input and rejects malformed inputs before publication. The three
portable arms now include cache-limit, previously measured overhang and
name-normalization regressions. The fault runner derives single-function
variants from K, redirects a copy of the vector test to each and requires
both the original success and the changed test's failure. This supplements
the separate kmutate samples. The suite alone cannot establish that every
branch has been exercised.

## Sessions and line records

[observed] The catalogue's sized fonts, attribute dictionaries, met
addresses, metrics, custom stack indices and the shaper's scalar and
cascade lookups use K sorted directories. The host keeps CF payloads
in stable Rust slots. For these handles a key has three 64-bit fields
and a fourth field gives the ordinal. K owns numeric payloads directly. Insertion moves subsequent keys and leaves their associated
objects in place. This trades hash lookup for binary search and linear
insertion. A fallback row now compares the size bits as well as the face
index. A negative case with different size bits guards that correction.

[observed] K handles the coalescing dialogue, missing-word selection,
partitioning and overhang requests. It also computes the spans of equal
style, soft-hyphen candidate, which face and glyph to try, line box, tab
overflow, cluster ends, glyph movement and interval order. The shared
hidden-character and hyphen display rules come from the text engine,
including that lane's Unicode trie dependency. Rust still constructs
the Flow and level array and asks the engine for the Following category.
The engine's same_text_item and opens_inline_at are private. Its phase-one
job takes editable arenas. Passing the Rust engine's owned Flow through
that ABI is outside the available binding surface. No replacement rule
has been inferred for those functions.

## Mutation sampling and evidence limits

[observed] In addition to the deterministic negative tests, the individual
kmutate samples used seed 1, with 12 UTF-16, 5 each for tables, cmap,
certification, shaping and word cache, and 3 each for fonts and typesetting.
These are samples from successive implementations. Some syntactically
invalid mutants failed compilation. The parser audit first exposed missing
coverage of the first class definition, offset 65535, an out-of-range glyph
and the last CJK and Thai scalars. A repeat refused all five table and all
five certificate mutations. Later samples exposed the boundary deduplication
comparison, a cached bound, trailing punctuation in a short family name,
word length, full batch capacity and the two-glyph edge. The replay has
regressions for all six. The equivalent changes are
listed in [mutation-survivors.tsv](mutation-survivors.tsv). No claim is
made for exhaustive mutation coverage.

[observed] Real run geometry and generic names were recorded on this Mac.
Platform or installed font changes can make such a comparison fail.
Synthetic parser vectors and scalar transitions require no Core Text at
replay time. The Apple product needs the product and tier-two cfg values
as well as its Cargo feature. A feature-only build passed runtime tests
without recording any calls from Apple test threads. That is why the
dynamic product is checked separately.

## Window admission and custom stacks

[observed] The final window pass checks that the sorted logical runs
overlap exactly one contiguous visual slice with a common direction
and sized face. K advances the scan cursor even on rejection. The
directional and edge tests refuse isolated spaces, unsafe neighbours,
unmapped single-run edges and RTL slices with ASCII other than space.
An accepted slice lets the host copy the glyph payload. The fifth
window displaces the oldest, and a window over 4096 bytes is refused.
The separate training pass refuses joins and variation selectors.

[observed] A custom stack now asks in order for a bundled family,
then a name, then the next member or generic fallback. A second call
with a face index of zero is a success. A missing face has a distinct
sentinel. The invalidation pass removes all style variants of a replaced
stack. The comparison in [catalogue.rs](oracle/catalogue.rs) runs 480
public requests in the original and mixed crates in one process. It
checks range order, resolved IDs, sizes, PostScript names and seven
metric bit patterns. Two stack indices include the largest u16 index.
Six epochs cover missing resources, a new registration, a separate
family change and a reset. The bundle refusal is real. Successful file
loading in a packaged application remains untested.

## Reading the Apple results

[observed] The dynamic links select a layout driver without a late
shaper slot. With the tier-two module compiled in, both unmodified
window tests fail during setup even against the stock crate. The boot
target also references an absent function. These failures are separate
from the three default source audits. The dynamic result cannot be used
as evidence that the dependent shaped text in K.

[observed] In a plan-specific product the two tests need different link
tables. The harness uses the same Hello contract as the first test and
extracts the second test's inline modal contract. The pinned contract
compiler and exact_core_link::emit_tier2 generate the two tables. The
harness compiles the original Apple library and test source once for each
table with exact_core_product and exact_tier2_text. It runs each named
case with its own table. Stock and mixed executions both passed. Named
call traces include ct_shape on both adapted test threads. This is a
real dependent exercise, but it covers just those two product sessions.

[observed] Cargo reused a previous build script's output across two
scratch overlays, causing a link failure for the newer K exports. The
installer now selects a script and archive named by the archive digest
and declares the ABI directory as an input. The 30 focused adapter,
certification and fast-path tests then linked and passed. A separate
fresh overlay was used for the wider rerun.

## Recheck on the updated compiler

[observed] The join checks duplicate declarations. Dynamic byte windows
use a bounded byte loop, including tests for truncation and mismatch.
The wasm linker reserves 1 MiB for the test stack. The active class map
uses one bit per glyph, reducing the 65,536-byte temporary to 8,192
bytes. The release build has 1,112 approved sites and 948 residual
checks out of 2,060. The portable test build has 2,679 approved and
1,385 residual out of 4,064. The residual checks remain enabled.

[observed] The original Rust modules accepted five of eleven installed
faces and refused six. The K request driver agreed on every terminal
state and all 3,604,480 proof queries across the full glyph domain.
It matched 110 cold and warm bounds queries. The Rust scalar oracle
checks all 1,112,064 Unicode scalar values, including the three
certification predicates. Each of kern, GPOS, GSUB and cmap now has
a separate million generated inputs. The 98 fixed layout records
include the class, version and truncation cases found by mutation.

[observed] On update 4 the [samples](oracle/mutation/) cover 40 single
faults for each of the eight implementation files. Across 320 edits,
312 were refused and eight preserved behavior. The [equivalence
ledger](mutation-survivors.tsv) also retains explanations from earlier
samples. The tool counts compilation failures as refusals. Its own
timeout count was zero. A ten-second alarm in the native runner stops
a non-progressing binary search when the UTF-16 loop uses an inclusive
upper bound. One cmap worker was paused for scheduling during its sample.
The elapsed times are unsuitable for benchmarking.

[observed] Separately, 21 deterministic negative controls must compile
and return the expected boolean alongside the ordinary checks in native
O3, ASan/UBSan, Pilot and Node wasm. The [audit response](AUDIT-RESPONSE.md)
records ten independent edits replayed without those controls. The
headless comparison ran on macOS using the portable path. Testing on a
Linux machine was outside this lane.

[observed] The K session and resource jobs now choose reset order,
system face slots, option slots, bundled file actions and first-error
termination. Cached glyphs and cuts use K packets. The line pass
distinguishes source-free cells, explicit tab spans and inherited
zero-width positions. The host supplies the original Flow's cell
classifications, handles platform calls and publishes typed records.

## Update 4 audit history

[observed] The ledger matches 26 Rust paths and their 13,164 physical
lines. The mixed suite, release measurements and selected product
sessions together exercised 87 distinct K exports on 55 named threads.
All 47 named inputs in the seven replayed test files called K. The
remaining threads come from five judge cases, the private library test
and two Apple sessions. All 61 required exports appeared in the named
traces. Removing each one from the trace failed the completeness check.

[observed] A separate audit enumerated every K entry used by the
installed overlay, including operations reached only by the catalogue
comparison. Each subprocess returned early from one generated binding
before calling K. All 95 subprocesses failed, printed the skip marker
and recorded no completed call to the skipped symbol. The audit used
81 adapter cases, two library cases and 12 catalogue runs, counting
one process per entry. These checks detect bypass. The value comparisons
and mutation tests provide the behavioral evidence.

[observed] A clean export passed all 106 checks per execution mode.
A portable run compared the raw parsers live. A second run reused its
scratch without a Rust tree and reported no live comparison. Both
returned incomplete status and left the exported files unchanged. The two plan-specific mixed Apple sessions called 36
and 33 distinct K entries respectively, including ct_shape in both.

[observed] The stock and adapted suites each reported 57 Core Text
passes and one failure, plus 73 Apple passes and two failures. The
six ignored Core Text cases passed separately in release, including
the product selection test. The foreign source audit counts 55 unsafe
blocks where it expects 53. Apple reports 23,066 Swift lines against
a 23,000 ceiling and a static variable in ModuleCarrier.swift. All
three are present before installing the adapter. The full gate stays
red even though runtime comparisons agree.

## Update 6 file boundaries

The native `--owner` route works on 335a4d45. Earlier direct arena
export failures did not establish a limit on persistent storage. The
session now keeps the window history, scalar and cascade entries,
word packets, metric values, language identities, stack members and
bundled paths across calls. K also normalizes both kinds of cluster
input without a generic Rust visitor.

The table reports identical physical lines in ordered matching blocks
between the pinned file and the installed overlay. It includes comments,
declarations and blank lines and excludes new adapter lines. Each
capability blocks a direct implementation of part of the boundary.
The retained count measures the file's remaining exposure. It cannot
predict how many lines a compiler feature alone would remove.

| Rust path | Retained lines | Direct interface still missing | Reproduction |
|---|---:|---|---|
| src/ffi.rs | 966/1,014 (95.3%) | Native u16 unit and CGGlyph buffer loans to CFStringCreateWithCharacters and CTRunGetGlyphs | [units](repro/units.lsrk) |
| src/shaper.rs | 344/1,147 (30.0%) | Typed CTRun row slices crossing a persistent method. The adapter projects positions, advances and glyphs into words. | [window](repro/window.lsrk) |
| src/shaper/word_cache.rs | 325/1,053 (30.9%) | Borrowing the resident arena as a slice for the directory kernels. Rust still lends that mutable index. | [packet](repro/packet.lsrk) |
| src/typesetter.rs | 504/862 (58.5%) | Calling an open, captured Rust Exclusions callback through the K ABI. ParagraphLines currently supplies its segments and holds the engine Flow. | [paragraph](repro/paragraph.lsrk) |
| src/fonts.rs | 233/498 (46.8%) | Returning an owner-backed borrow to the host for CTFont and CFDictionary slot access. The Rust API still lends references. | [owner](repro/owner.lsrk) |

The two remaining source files contain only the Apple framework
declarations in `ffi/sys.rs` (225 lines) and Rust module gates and
reexports in `lib.rs` (16 lines). The 10 untouched test and support
files are Rust audits, controls, helpers and one partially exercised
judge file. Counting a link check or a Rust-only case as a K replay
would overstate the result. See the individual ledger rows.

The reproductions characterize direct binding limits. Flat messages
already work around some of them. More work remains in the host
sequencing, scratch loans, face slots, text engine projections and
line publication. No result proves that every one of those steps
requires a compiler change.

## Update 6 mutation and measurement results

[observed] The [manifest](oracle/mutation/pins.tsv) identifies the K
source hash and compiler per sample. The seven unchanged files retain
280 edits from 9d7587d8. New samples for session, c_string, training
and typesetter used 335a4d45. The declaration-only state_rows had no
candidate edits. Of the 160 new faults, 158 were refused. At line 149
of typesetter, assigning 1 again when height equals 1 is equivalent.
At line 392, the preceding length check rules out the only failure of
ct_source_ends. The [ledger](mutation-survivors.tsv) explains these and
the seven retained survivors. Across the two pins the samples refused
431 of 440 edits with zero tool timeouts. Compilation failures count
as refusals in these samples. The 21 compiled negative controls are
separate. Each must return the expected boolean in every execution mode.

[observed] In the [new paired run](oracle/bench-update6.txt), the median
for 32 passes over 419 UTF-16 inputs was 3.34 ms in Rust and 23.01 ms
in K, a factor of 6.9. Buffer capacities were 56,960 and 50,116 bytes
respectively. This excludes Rust's u16 narrowing copy, K owner storage
and the rest of the application. The machine was shared during the run.

## Update 6 integration result

[observed] A clean archive at 00c45f702 passed 103 ordinary replays
and 21 compiled negative controls in native O3, ASan/UBSan, Pilot and
Wasm. The ordinary native build had 1,218 of 2,330 sites approved by
Lean. Wasm with tests had 3,018 of 4,624. Both owner builds passed
the Lean gate but printed no separate site counts. The Apple run
observed all 47 cases in seven replayed files. Including the custom
catalogue, all 105 individual bypasses failed with the skip marker.
The two selected Apple plans completed 40 and 37 distinct K entries.

[observed] The full gate exited 1. Each backend passed 57 Core Text
tests and failed one source audit. Each passed 73 Apple tests and
failed two source checks. All six ignored tests passed in release
runs. Both generic dynamic builds passed 11 library tests and failed
two window tests. The boot test could not resolve on_interim. Each
backend passed the two plan-specific window tests. See the current
[evidence](evidence.json) for diagnostics and the [ledger](coverage.csv)
for the exact scope of each row. The five partial rows stay partial.
