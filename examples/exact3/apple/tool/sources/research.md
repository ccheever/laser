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
one local Arena of u32 values, released on return. Shifted pointers,
CRLF, comments, duplicate counts, a missing opening parenthesis and
the exact Session.h output are compared as bytes. Error emission
suppresses earlier declarations. The dry pass protects a short loan
even on a late failure. base 007 provides search and UTF-8 validation.
The only input for the shipping entry is the pinned valid header.
The job holds three u32 cells through synchronous file completions.
The resident provider still owns canonicalization and recursive copy.
Generation and sequence checks reject stale completions before progress.
The bridge still performs path joins. No compiler change proposed.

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
