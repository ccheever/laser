# Sources in the Apple tool

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Study design

The foundation is LLP 0011.000. Current work follows LLP 0042#how-the-work-is-organized,
LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.
Use u32 handles for the pinned static headers. Check both strings, since a
correct tag alone cannot detect a swapped catalogue entry.

Primary microbenchmarks are selection over the 64 six-flag combinations,
image event selection over projected plan rows and vector recipe generation
for both targets. Alternate order on identical inputs, keep outputs observable,
retain raw pairs and measure a repeated Rust control. Use the median paired
relative cost and a bootstrap interval. Require an upper 95% bound at or
below zero on each primary workload and an integrated comparison before
considering adoption. Record output storage and process peak memory separately.
Keep shipping Rust while parity is unresolved. This lane excludes independent
reviews. Astra, Fable and Neon seats remain open.

## Catalogue reassessment

[observed] The Rust selector returns one of 32 distinct byte pairs. Comparing
both strings for every input resolves a unique handle. The first replay
approved 3 of 3 production sites and rejected the admission substitution on
32 inputs. The selector is allocation-free. It adds a u32 lookup at the ABI.
Using one pair avoids returning two potentially inconsistent selections.
The scene providers own generation and the adapter only lends constants.
No change to the language is proposed for this section.

[observed] The first paired run (4096 passes over 64 flags per sample)
measured +135.8% for the K ABI relative to optimized
Rust. Combined peak RSS was 3866624 bytes. This loss
includes call and lookup costs. See benchmark.json for raw samples.

## Image hooks reassessment

[observed] The 221-case run includes the callback fixture, all 92 event
ordinals, kind collisions, style boundaries, the real application plans,
all callback emissions and both path sequences. The handler scan and
two-flag selection allocate nothing after projection. A short destination
preserves every byte. The 33-byte node and 12-byte binding layouts agree
with selection. The overlay projects these on each call, which can dominate
the work for a small plan. The first apple-images event trial measured
−61.4% against the Rust source with existing columns, excluding projection.
The Rust iterator uses dev-built dependencies. This cannot establish
integrated parity. The record and scalar handoff needed no language change.

## Asset and declaration reassessment

[observed] The API scan checks the 36 pinned exports in source order,
then visits semicolon-terminated lines. It indexes candidate offsets in
one local Arena of u32 values. A second byte arena holds one renamed
C line until pointer qualification. Both are released on return. Shifted pointers,
CRLF, comments, duplicate counts, a missing opening parenthesis and
the exact Session.h output are compared as bytes. Error emission
suppresses earlier declarations. The dry pass protects a short loan
even on a late failure. base 007 provides search and UTF-8 validation.
The only input for the shipping entry is the pinned valid header.
The job holds three u32 cells through synchronous file completions.
The resident provider still owns canonicalization and recursive copy.
Generation and sequence checks reject stale completions before progress.
At this stage the bridge still performed path joins. No compiler change proposed.

## Vector and raw path reassessment

[observed] K builds each 24-command catalogue with at_catalogue_target
from catalogue_inputs. The Swift command uses SDK and cache replies,
a local projection of the path mappings from build/paths.rs and one
compiler completion. The adapter passes a display string to argument
generation and raw Unix bytes to path joins. The K image and archive
joins supersede the earlier adapter joins. No generated script runs
during K compilation to reconstruct these assets.

[observed] The first vector survey missed a host with no cache flags.
The Rust probe now replays that completion. The first declaration survey
was discarded. A seeded inclusive end in the line loop stopped making
progress and the mutant process was terminated. Scanning line endings
in a bounded byte loop removed that failure mode. The new tests include
an exact_ name at column zero, an absent status slot and malformed UTF-8.
The SDK and filesystem requests are synchronous. The caller owns the
exclusive job, so generation 1 is local to a single invocation. Refusal
never publishes an archive. No new language feature is needed.

## Cost on this host

[observed] The paired samples in benchmark.json report nanoseconds per
batch as Rust, K and a second Rust measurement. Both sides use the same
generated headers and Swift application fixture. Rust builds the original
module bodies with rustc -O. The pinned dependencies use the dev profile.
The K library uses --release with Lean. Timing includes the generated ABI
and the lookup or Rust vector materialization. These are experimental
measurements under concurrent load. No end-to-end Xcode build was timed.

| Batch | Median paired change | Bootstrap 95% interval |
| --- | ---: | ---: |
| 4,096 passes over 64 scene inputs | +96.8% | +76.1 to +114.8% |
| 32 lists for each of two targets | +8.9% | +7.2 to +12.5% |
| 32,768 scans of projected apple-images nodes | −78.8% | −81.6 to −78.5% |
| 256 event scans including the adapter projection | +6,656% | +5,932 to +8,005% |

[observed] Peak RSS for the mixed process was 27,279,360 bytes.
Static header selection and preprojected event selection have no heap
allocation. Vector output requires a byte buffer in addition to the
returned Vec of strings. The adapter currently copies plan fields that
the image scan does not read. The difference between both event
workloads warrants a separate integrated pass with a plan loan reused
over the whole build. Keep Rust in production.

## Header boundaries and failure propagation

[observed] The C path needs two ordered replacements. A declaration can
contain a pointer with the already renamed symbol in a parameter. The
original single-pass code missed its nonnull qualifier. Keeping the
renamed line in its own arena preserves both occurrences. The regression
vector starts with an asterisk and also contains a different image symbol.
A generated corpus using seed c73b445a compared both output modes on one
million inputs. Of those, 1,486 succeeded and 748,658 returned the same
Rust diagnostic. The remaining 249,856 were invalid UTF-8. Rust rejects
those before its str entry point, and K reported invalid input. Most
generated cases exercise early refusals. The corpus is weak evidence for
header throughput and for large valid declarations.

[observed] Pilot trapped on a short eq_at suffix while optimized and
sanitized native code returned false. The bounded form checks both
lengths before matching. See the minimal example in the lane blockers.
Named arguments catch swapped byte loans. K requires parameter order
even when the names are explicit. The byte loop and release of temporary
storage are expressible today. No syntax change or new language RFC
is proposed. The cross-engine bounds difference needs a compiler fix.

[observed] Temporary line storage can fail during sizing or publication.
The implementation takes two internal workspace limits and uses the full
u32 range for both in production. Tests exhaust the prefix, replacement,
suffix and tail and verify status and publication. Lengths beyond the
single-slice ABI and actual allocator exhaustion remain unmeasured.
The host supplies validated plans, filesystem paths and argv words.
Embedded NUL in a process argument is outside that provider contract.

## Verification boundaries

[observed] The source probe records 138 plans, 64 scene selections,
21 API comparisons, 21 raw joins, 20 Swift argument lists, 16 event
flag combinations, eight asset traces, four event bodies, two path
lists, two catalogues, an edge literal and an SDK name. The independently
compiled API and vector module probes use explicit provider doubles for
resident copy and SDK requests. The integrated overlay uses the ordinary
providers. The byte-control constructor failed before a plan was available.
Its exact Rust refusal stays separate from the vectors.

[observed] For every adapter entry the driver first compares stock Rust
with the linked K result. A second K build changes observable answers.
Fourteen independent Rust builds then call that changed K but substitute
the original Rust result at one entry. Each substitution conceals at
least that entry's changed answer, which the checker rejects. The
immutable image-edge literal has its own byte comparison. This experiment
shows that the probes observe K results. It does not imply that each
untouched acceptance test reaches every one of those entries.

## Outcome

[observed] All 298 Rust vectors and 18 additional K tests passed on
optimized native, ASan with UBSan, Pilot and Wasm. An independent
`./check.sh replay` with a nonexistent RUST_TREE and fresh work
directory reproduced the 316 results. Production Lean approved 280
of 387 sites. The 107 remaining checks execute at runtime. The admission
mutation failed on 32 cases. Of 259 seeded changes across eight files,
258 were refused. The lone equivalent guard is in mutation-survivors.tsv.
A final prefix-only match cannot consume the required nonempty suffix.

[observed] The lead build joined all 259 files in selection,
catalogue_inputs and sources. The 14-group attempt hit duplicated
numeric declarations. Repeating it without sources produced the same
NumDecimal conflict. No source in this group declares that type.
The compiler and other groups remain unchanged.

[observed] The unmodified tests passed through the scratch overlay
with the same outcomes as stock. The library returned 423 passes and
one failure. The four assigned executables had 18 passes and one
failure. The real dependent exact-macos passed all 128 active cases.
There were 139 ignored and five filtered executions per run. The Swift
line ceiling and the missing vector fixture anchor failed in both builds.
The first overlay started before the pointer changes. The final overlay
repeated all three suites against the same stock control and matched
again. The lane did not change the fixtures or run the PID 1 and
loopback cases. These results cannot support rung 3 or adoption.

## Reassessment on compiler 3214567e

[observed] Before editing, the full control reran on this pin. It
reproduced the 316 source checks, the production Lean counts and both
stock failures. Integrating the current lead graph cleared the earlier
numeric collision. The 509-file join now approves 16,822 sites and
retains 9,571 runtime checks. These counts cover the combined graph,
not just these three source files.

[observed] All unfinished rows were Rust tests or helpers. The native
image fixtures need the publisher and selection calls, even when the
build selectors never run. The separate provider builds use original
Rust modules and a Cargo-resolved test graph. Identical stock and
linked names are necessary but insufficient. The trace records a
completed call, then a separate run changes its return and requires
that precise test to fail. All seven publisher cases and both selection
cases rejected the change. One admission case exercises both builds,
giving eight distinct cases.

[observed] The selection-only admission case makes no image publisher
call. A first attempt to change aim_size_start left the same value in
place because the publisher's stock control had precedence. Overriding
that entry exercised the caller's success branch and the unmodified
assertion refused it. Selection performed the native, style-row and
required-input decisions. The publisher built the invalid-size message
and ran the subsequent turn. In the three natural-size cases the K
owner managed take and flight state. Two accessibility cases used the K
projection, revision, acknowledgement and posted-input operations. The
engine, measurement callback, Rust test driver and provider glue still
participate. The new local fixture functions have no float parameters.

[observed] For schema.rs one nested record holds two independent
byte loans. An edit loan on a local array carries the previous state
across 61 ordered revisions. Updates, removals and whole resets occur
inside K. Rust supplies revisions and expected rows. The fixture checks
every published source byte and all 18 words in each present style.
It covers the original single-node workload and makes no claim to
implement a general scene decoder. A synthetic long removal list
distinguishes changes to either the stride or the loop bound. Explicit
offset checks expose stale empty loans. The prior shortcut for empty
rows was redundant. All 40 changes to the revised K were detected.

[observed] The same mutable-record syntax holds the count and write
cursor for literal replacements. K counts nonoverlapping occurrences,
checks the whole output size in u64, then writes the selected matches.
The original Swift seeds and Icon constructor exercise the real byte
strings. Adjacent pairs in aaaa caught mutations missed by aaa.
One million generated texts matched Rust in replace-all, replace-first
or unique-anchor mode. This tests hook construction only. It cannot
demonstrate UIKit event delivery. Two branch changes in the ten survey
records are equivalent. The reasoning is in mutation-survivors.tsv.

[decision] The array edit and bounded replacement loop required no
language change. The existing Pilot bounds issue remains a compiler
finding. Neither a private one-row record nor a scratch write cursor
needs a new shared type. The replay compares byte loans, so there is
no serialization, sorting or caching in a production adapter. The eight
prior surveys retain their original pins and input digests. Only the
new logic used fast Wasm rejection followed by a native fallback.
The K production library and its measured workloads are unchanged.

[decision] Keep the three production files at rung 2. Count schema at
rung 2 and the other three fully replayed test modules at rung 1.
Keep all eleven incomplete files at zero, including the loader helper.
The simulator and service boundaries are listed in BLOCKERS.md.
The lane disallows external review and all reviewer seats remain open.

## Integrated publisher cost

[observed] The paired workload is the seven original image cases with
publisher calls. It omits the selection-only case. Both test binaries
and both versions of exact-apple-images use rustc -O and identical
Cargo test dependencies. The K release arm uses the generated owner
and bindings without the call trace or fault branches. Both binaries
first passed all seven tests. Each timed process runs them on one
test thread, including startup and all Rust fixture work. After two
warmups the order alternates across 21 samples with an extra Rust
control in every sample. The raw nanoseconds and process peaks are in
[provider-benchmark.json](provider-benchmark.json).

[observed] The paired median elapsed change was −24.7%. The bootstrap
95% interval from 5,000 resamples ran from −46.5% to +15.6%. The
repeated Rust control alone moved +21.2%. Median process peaks were
42,352,640 bytes for Rust and 42,221,568 for the K overlay. These
include the engine and test harness. They do not isolate allocation
inside the store. For the fixture projection the retained state is
four u32 fields plus the borrowed byte pool. The two-field patch cursor
operates on caller storage. Neither test-only operation allocates a
second copy of the pool.

[decision] The measurement is inconclusive. Process scheduling, startup
and the dev-built dependency graph limit its use. The benchmark is
specific to the publisher overlay. It cannot establish performance for
a shipping app or for the unmeasured selection-only case. Keep Rust
and profile projection and repeated ABI calls separately before any
adoption decision.
