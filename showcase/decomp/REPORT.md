# Decompressor S0 — Draft, 2026-10-31 UTC

[inferred] Recommend **independent LZ4 block decoding** as the next words-level
showcase. Keep a strict malformed-input claim, but explicitly resolve the
reference API exception below before funding a proof. No proof, arm (d),
compiler change, validator change, commit, remote command or dependency download
was performed in this lane. All new artifacts are under `showcase/decomp/`.

[observed] Orientation covered root LLP 0000, the empty foundation overlay,
the current overlay, [LLP 0002.003 §3 and §11](../../llp/0002.003-validated-native-backend.rfc.md#3-the-showcase-design),
[the JSON stop record §§3–6](../../llp/0002.003.002-json-showcase-record.research.md#3-decisions),
and [FRAGMENT.md](../FRAGMENT.md). Only the implemented v0/fragment surface
binds the code. The active constraints are the shared boundary and interleaved
measurement discipline of §3.3/§3.6, a bar proposed from S0 under §11.2, and
the 1,500-line source cap. The later LLVM-free theorem and entry ABI remain
future work. No governing LLP is changed here; the orchestrator's handoff is
the explicit API-exception decision and later registration of the bar.

## Format recommendation and owner relevance

[observed] A read-only survey of `~/projects/exact2`, finished within the
30-minute allowance, inspected HEAD
`e71038b88f17742db0f36f746a57a5d51c7a00a9`. It used `git -C ... grep` over
source paths and `git show HEAD:<path>`; it did not build exact2. Findings:

| Evidence at that revision | Actual format and reason |
|---|---|
| [observed] `apps/excord/discord/gateway.ts:4–6,105–175` | JSON over **zlib-stream / DEFLATE**, `fflate.Unzlib`; one inflater/dictionary per connection, sync-flush packet boundaries. This is a live decoder path. |
| [observed] `apps/excord/live.ts:23–37` | The source records roughly 40 ms per inflated MB for fflate on an M1 Max, a 3 MB READY inflate/parse/apply at 129 ms, and a larger busy-M5 cost. The client chunks inflation to bound a turn. These are historical source comments, not measurements rerun here. |
| [observed] `host/render/src/encode.rs:1–7,118–176`, `stream.rs:95–146` | The origin **stores/serves Brotli and gzip variants**, plus dictionary-compressed Brotli; quality 5 for live Brotli and best compression off the request path. These are encoders; the browser/client is normally the decoder. |
| [observed] `host/linux/src/image/png.rs:243–246` | The PNG path accounts for a zlib lookback window and inflater tables in its decode memory budget. This is an additional DEFLATE consumer, within a larger image codec. |

[observed] The focused search found no LZ4 or zstd decoding hot path in
`kernel`, `vm`, `data`, `host`, `server`, or Excord's gateway source. This is
search evidence within those paths, not a claim that every owner repository
or every asset codec was exhaustively surveyed.

[inferred] LZ4 is the better **next proof rung**: byte-oriented LZ77 sequences,
no Huffman tables, no FSE state, and a small, pinned, allocation-free reference
with an honest block-to-bytes API. It isolates the new store/copy/capacity
obligations. It is not evidence that exact2 should change its stored format or
Excord's wire protocol. The strongest immediate product follow-on is
**streaming DEFLATE**, which adds bit reservoirs, fixed/dynamic canonical
Huffman tables and their malformed-tree rules, a persistent 32 KiB history,
resumption at arbitrary chunk boundaries, zlib framing and Adler-32. A zstd
showcase would additionally introduce FSE and Huffman stages and more frame/
dictionary state; the survey did not establish a project need for it.

## Boundary and a necessary exception

[inferred] [CONTRACT.md](CONTRACT.md) compares blocks, frames and DEFLATE, fixes
the strict parser/refusals and defines all observations. Recommended claim:
independent blocks, no dictionary, exact decoded bytes/count or refusal,
caller buffers, nonnegative lengths/capacity at most 1 GiB, no allocation or
recursion. Primary timings supply the known decoded size as capacity. There
are **zero readable bytes beyond compressed length and zero writable bytes
beyond capacity**. No frame parser or checksum is inside this S0 claim;
`LZ4F_getFrameInfo`, `LZ4F_decompress` and `XXH32` name the outside work if a
later frame shell is added. A frame headline would need its header, block
limits, dependency policy and checksum refusals covered too.

[observed] `LZ4_decompress_safe`'s public header promises bounds on malicious
packets and refusal on **detected** malformation. Its API does not require
complete format validation. The supplied block specification explicitly calls
offset zero invalid while describing the reference's zero-fill behavior.
The raw-reference exceptions include offset zero and ending conditions masked
by spare capacity (last-match distance < 12, or fewer than 5 final literals).
Witnesses:

| Source bytes, hex | Capacity | Raw safe result | Strict result |
|---|---:|---:|---|
| [observed] `14 00 00 00 50 61 62 63 64 65` | 14 | 14 bytes accepted | Refuse zero offset |
| [observed] `10 00 01 00 50 61 62 63 64 65` | 74 | 10 bytes accepted | Refuse last-match end condition |
| [observed] `1f 78 01 00 00 40 61 62 63 64` | 24 | −6 (refuse) | Refuse fewer than five final literals |
| [observed] `1f 78 01 00 00 40 61 62 63 64` | 25 / 26 / 100 | 24 bytes accepted | Refuse fewer than five final literals |
| [observed] `1f 78 01 00 00 50 61 62 63 64 65` | 24 | −6 (refuse) | Refuse capacity |
| [observed] `1f 78 01 00 00 50 61 62 63 64 65` | 25 / 26 / 100 | 25 bytes accepted | Accept twenty `78` bytes, then `61 62 63 64 65` |

[observed] The first witness uses exact capacity and otherwise valid ending
distances; the conflict is not caused by added slack. The second is refused
when capacity is reduced to its exact decoded size of 10. The same
object built from the hash-verified archive was used for
[api-witnesses.json](bench/recorded/api-witnesses.json).

[observed] The four/five-literal twins are directed differential cases at
capacities 24, 25, 26 and 100, with raw return codes and bytes pinned
independently of the strict oracle. All single-byte seed substitutions also
run with 64 bytes of spare capacity. The complete discrepancy inventory in
[`validator-lz4/agreement-raw-disagreements.jsonl`](../../validator-lz4/agreement-raw-disagreements.jsonl)
covers the generated test cases, rather than all possible blocks.

[observed] Review-follow-up validation (2026-10-31) passes all eight harness
tests, the guarded Lean build, and 2,074,954 strict specification comparisons.
The expanded full differential passes 1,037,477 cases, 99,597,792 bounded
calls and 238,680 guard-page calls with zero unexpected disagreements; its
raw exceptions are 338,944 offset-zero calls and 787,680 ending-condition
calls (16 pattern combinations per logical case). These follow-up results
are in [`validator-lz4/harness-agreement.json`](../../validator-lz4/harness-agreement.json);
exact commands and the logical-case inventory are in
[`validator-lz4/SPEC.md`](../../validator-lz4/SPEC.md#reproduction-and-validation).
The earlier frozen timing and differential records below remain historical evidence.

[inferred] Therefore **full malformed refusal and raw-reference acceptance
equality cannot both be delivered**. The contract resolves disagreements in
favor of strict format refusal. `b-safe` stays unmodified and remains the speed
denominator; `b-strict` is a separately named and timed strict structure-only
preflight followed by raw safe decoding. All ordinary/strict arms agree with
that facade. The differential retains raw-reference disagreement counts rather
than relabeling those cases successes. An API-compatible theorem would be a
different, weaker malformed-input claim. This unresolved choice must be made
explicit in any later registered contract.

[observed] Wild 8/16/32-byte copies go beyond individual **logical runs**, not
beyond the safe API's buffers. The reference uses guards and tail paths to
stay inside capacity; it does not require external padding/slack. Bytes beyond
the decoded end but inside capacity and partial output on refusal are
unobserved. Increasing-byte overlapping matches are inside the strict claim;
whole-range `memmove` snapshot semantics would be wrong when a match generates
its own source bytes.

## Arms and correctness

| Arm | Implementation and boundary |
|---|---|
| [observed] (a), `a-rust` | Straightforward safe Rust, literal byte loop and increasing-byte match loop, checked lengths/bounds/end conditions. Zero external crates. |
| [observed] (b), `b-safe` | Unmodified LZ4 1.10.0 `LZ4_decompress_safe`, built from the hash-verified supplied tarball, `clang -std=c11 -O3 -mcpu=native -DNDEBUG -g -fPIC`. |
| [observed] `b-strict` | Strict structure-only preflight plus the raw reference, both timed. Same strict acceptance boundary as (a)/(c). |
| [observed] `b-fast` | Deprecated but still exposed `LZ4_decompress_fast`; reference only, exact decoded size, already safe-validated immutable generated blocks. Never called on malformed input. |
| [observed] (c), `c-o3` / `c-o0` | Ordinary Laser v0 source, C emitter, identical C compiled at `-O3` / `-O0` with `-mcpu=native`. The bridge only adapts descriptors and checks allocation counters. |
| [observed] Diagnostics only | Eight copy masks for each Rust/reference decoder, plus reference exact-length copies. Not decoder arms and not proved images. |

[observed] Apple's Arm64 `LZ4_FAST_DEC_LOOP` is enabled in the upstream source.
The built raw safe entry has 603 disassembled instructions, including 37
Q-register/vector instructions: Q loads/stores, Q pairs and repeated-pattern
copies. It therefore **uses NEON/ASIMD through clang's compiled copies**, even
though this source path is not written as explicit NEON intrinsics. The
all-copies-retained diagnostic has the same instruction/vector counts; its
timing control ratio is reported below. See
[reference-code.json](bench/recorded/reference-code.json).

[observed] The generic fragment checker accepts and prints the entire
`decomp` closure: **one function; only `main` outside**. The source is 72 lines,
uses bounded `while` loops with invariants/ranks, has no recursive calls or
allocation, and writes into the caller's borrowed `List<u8>`. The main driver
allocates outside that closure. No missing v0 feature blocked this baseline;
mutable byte output uses a borrowed List descriptor because mutable views are
not part of this fragment surface. This is source-shape evidence, not a new
decompressor `ProgramContract` or a lowering theorem. Record:
[fragment-check.txt](bench/recorded/fragment-check.txt).

[observed] The full differential passed **516,682 cases, 41,334,560 bounded
arm calls and 1,700 guard-page calls**, with zero unexpected disagreements.
It checks every generated block against the original corpus bytes, all 16
padding/output-pattern combinations, rotating 0..31 alignment, every block at
capacity one short, corpus truncations, exhaustive small truncations and all
255 alternative bytes at every position of the small seeds. Directed length
streams include an encoded size above 2^32, rejected by capacity checks before
machine-word overflow. Guard pages test exact starts and ends with no slack.
The six unit tests pass, including the raw API witnesses and overlap/capacity
checks through both emitted C builds.

[observed] The raw reference disagrees on **155,696 offset-zero calls** and
**1,760 ending-condition calls**; these are pattern-expanded call counts, not
unique inputs. All are refused by the strict contract and `b-strict`. No other
raw acceptance class, decoded-byte mismatch, output canary violation, guard
fault or Laser trap was found. The raw failures are explicitly reported in
[differential-all-patterns.json](bench/recorded/differential-all-patterns.json), not counted as strict
successes. Fast reference decoding is checked on generated valid inputs only.

[observed] After all timed recordings, three **differential-only** sampling
counts changed from `4/4/1` to `16/16/16`, closing the full Cartesian pattern
matrix for corpus capacity-short and truncation cases. No decoder, bridge,
timing, input-selection or profile source changed. The measured binary is
preserved separately from the final test build; all timed-source hashes still
match the original receipt. [coverage-update.json](bench/recorded/coverage-update.json)
records both binary/source hashes and the exact three-line delta, with the
[original test module](bench/recorded/differential-at-freeze.rs.txt) retained for
reproducing the measured build. [build-provenance.json](bench/recorded/build-provenance.json)
pins the compiler, emitted C and native objects. The final expanded matrix passed all 16 patterns for every case; no timing
is attributed to the new binary. Studio A should build and validate the final source before its official
recording.

[observed] A copied harness binary ran the Laser check outside its Cargo output
location. `otool -L` lists only `/usr/lib/libSystem.B.dylib`; all LZ4 and Laser
objects are linked into the binary.

## Unofficial Studio B measurements

[observed] Inputs are the supplied Silesia archive, twelve files, compressed at
default fast level and HC9, each as independent 64 KiB blocks and whole-file
blocks. Both supplied archive SHA-256 values are checked; no upstream source
or dataset bytes are tracked. [corpus-hashes.json](bench/corpus-hashes.json)
records every raw-file and generated-pack hash. Six files are parity and six
different files are held out, fixed in `inputs.mjs` before timing. No held-out
file was used for tuning; no algorithm tuning was performed on this baseline.
The [freeze receipt](bench/recorded/freeze.json) precedes the accepted held-out
recordings. One incomplete initial timing session was discarded after review
found that raw safe acceptance was too weak a precondition for the unchecked
fast API. The corrected harness requires an untimed strict check before that
entry. This correction came from the documented malformed API witnesses,
without inspecting held-out speed results; no decoder algorithm changed.

[observed] Both sessions completed nine interleaved rounds: **5,184 main
measurements**, 48 packs x six entries x eighteen rounds. Each process uses
three batched timing samples after warmup/calibration. Every input/arm group
has exactly nine rounds per session and every recorded binary hash matches the
freeze. All generated-byte prechecks passed. Session times (UTC):

- [observed] `studio-b-1.jsonl`: 2026-10-31T03:40:14.140Z to 2026-10-31T04:17:37.902Z.
- [observed] `studio-b-2.jsonl`: 2026-10-31T04:17:37.979Z to 2026-10-31T04:55:07.012Z.

[observed] One-minute load sampled at timed invocation boundaries ranged from
**1.82 to 7.71**, on the Apple M5 Ultra's 36 logical CPUs.
Median per-input/arm round max/min was **8.5% above one**;
the largest span was 1.36x. These are shared-machine,
unofficial recordings. The report combines the two session geometric means
geometrically, with equal weights on the twelve file/settings observations per
set/level in each session. Parentheses are **decoded GB/s**, also geometric
means; time ratios are relative to **unmodified `b-safe`**.

| Set / level | (a) Rust: time (GB/s) | (b) raw safe: GB/s | (c) C `-O3`: time (GB/s) | (c) C `-O0`: time (GB/s) |
|---|---:|---:|---:|---:|
| [observed] parity / fast | 4.8x (1.23) | 5.9 | 6.65x (0.888) | 260x (0.0227) |
| [observed] parity / hc9 | 5.44x (1.3) | 7.08 | 7.92x (0.894) | 308x (0.023) |
| [observed] heldout / fast | 4.67x (1.41) | 6.58 | 7x (0.94) | 277x (0.0238) |
| [observed] heldout / hc9 | 4.78x (1.22) | 5.83 | 6.31x (0.925) | 252x (0.0231) |

[observed] The largest between-session change in the four-cell ratios of
(a)/(c) was **1.07%**. The C emitter's `-O0`/`-O3` gap is
**38.9–40.0x** across those cells. This measures the
checked C-emission deficit, not an S3 floor. The baseline is far from the
proposed parity bar; these measurements do not justify starting its proof.

| Set / level | Strict reference facade: time (GB/s) | Deprecated fast, valid inputs only: time (GB/s) |
|---|---:|---:|
| [observed] parity / fast | 1.97x (2.99) | 3.96x (1.49) |
| [observed] parity / hc9 | 2x (3.54) | 4.52x (1.57) |
| [observed] heldout / fast | 1.99x (3.31) | 3.7x (1.78) |
| [observed] heldout / hc9 | 2.04x (2.86) | 3.82x (1.53) |

[observed] The strict facade includes its full structural preflight in timing.
The deprecated fast API is substantially slower here despite its name; it is
not the denominator. Its untimed strict-input precheck is regression-tested on
both malformed API witnesses in [fast-precheck.json](bench/recorded/fast-precheck.json).

| Set / level / blocks | Rust relative time | C `-O3` relative time | C `-O0` relative time | Raw safe GB/s |
|---|---:|---:|---:|---:|
| [observed] parity / fast / 64k | 4.65x | 6.33x | 244x | 5.22 |
| [observed] parity / fast / whole | 4.96x | 6.97x | 277x | 6.66 |
| [observed] parity / hc9 / 64k | 5.53x | 8.01x | 308x | 7.08 |
| [observed] parity / hc9 / whole | 5.35x | 7.84x | 308x | 7.08 |
| [observed] heldout / fast / 64k | 4.59x | 6.25x | 241x | 5.38 |
| [observed] heldout / fast / whole | 4.75x | 7.83x | 318x | 8.05 |
| [observed] heldout / hc9 / 64k | 4.88x | 6.4x | 253x | 5.91 |
| [observed] heldout / hc9 / whole | 4.68x | 6.21x | 252x | 5.75 |

[observed] Complete per-session, per-input and per-block-setting values are in
[session 1 analysis](bench/recorded/studio-b-1.jsonl.analysis.json),
[session 2 analysis](bench/recorded/studio-b-2.jsonl.analysis.json), and
[timing-summary.json](bench/recorded/timing-summary.json). Each source JSONL
retains every load sample, round, arm order, build version and hash.


## Profile: copying versus serial parsing

[inferred] The profile is a counterfactual attribution, not a sampled partition
of retired cycles. All eight literal/small-match/large-match copy subsets are
timed on parity inputs only, with cursor updates and compressed-token parsing
retained. The parser share is `T(no copies)/T(all copies)`. Three Shapley copy
contributions average marginal costs over every other-copy subset. Their sum
plus parsing is one; negative effects are retained. Elision changes code
layout, alias checks and memory traffic, so the controls and two-session noise
below are material to the conclusion. Raw ablations are retained in each
profile's `.analysis.json`, not hidden by normalization.

[observed] Mix counters, equal-file means, already show why byte shares alone
cannot answer the time question:

| Parity level / blocks | Literal bytes | Offset<16 match bytes | Offset>=16 match bytes | Decoded bytes/token |
|---|---:|---:|---:|---:|
| [observed] Fast / 64 KiB | 18.4% | 4.7% | 76.9% | 12.7 |
| [observed] Fast / whole | 26.9% | 3.5% | 69.7% | 17.8 |
| [observed] HC9 / 64 KiB | 16.7% | 2.1% | 81.2% | 18.9 |
| [observed] HC9 / whole | 13.2% | 1.6% | 85.1% | 19.8 |

[observed] Offset<16 is the profile bucket requested; it does not imply every
such short match overlaps. In pooled event counts, only 26–29% of fast small-offset match events and
7–9% of HC9 events have `length > offset`. The counters distinguish that
property for large offsets too. See [mix.json](bench/recorded/mix.json) and
[mix-summary.json](bench/recorded/mix-summary.json).

[observed] Two nine-round parity-only sessions completed **9,072 profile
measurements**: 24 packs x 21 diagnostic/control jobs x eighteen rounds. Full
copy-mask and exact-copy outputs matched the source corpus before timing.
The following are equal-file means, averaged arithmetically between sessions;
all values are **estimated percentages of full-mask time**.

| Arm / level / blocks | Token/length + checks/control | Literal copies | Offset<16 copies | Offset>=16 copies |
|---|---:|---:|---:|---:|
| [observed] Rust / fast / 64k | 21.7% | 24.9% | 3.6% | 49.8% |
| [observed] Rust / fast / whole | 19.2% | 28.9% | 3.4% | 48.5% |
| [observed] Rust / hc9 / 64k | 17.7% | 28.0% | 1.4% | 52.9% |
| [observed] Rust / hc9 / whole | 17.9% | 25.1% | 1.0% | 56.1% |
| [observed] raw reference / fast / 64k | 91.5% | 0.7% | 2.3% | 5.6% |
| [observed] raw reference / fast / whole | 86.6% | 3.8% | 1.9% | 7.7% |
| [observed] raw reference / hc9 / 64k | 86.1% | 1.0% | 1.2% | 11.7% |
| [observed] raw reference / hc9 / whole | 84.8% | 0.9% | 0.3% | 14.0% |

[inferred] The broad answer is **serial token parsing after the reference has
made copying cheap**. Its combined parsing/control estimate is
**89.0% fast / 85.4% HC9**, while copying accounts for about
79.6% / 82.2% of the ordinary Rust baseline. The fact that
70–85% of logical bytes come from large-offset matches does not make those
copies the reference's dominant time cost. Wide-copy design can remove most
of the baseline's deficit; a competitive word image must also preserve the
reference's inexpensive common-sequence parsing/control path.

| Parity level / blocks | Exact-copy strategy / wild-copy reference | Reference +64 capacity / exact capacity | Rust +64 capacity / exact capacity |
|---|---:|---:|---:|
| [observed] fast / 64k | 4.328x | 0.990x | 1.005x |
| [observed] fast / whole | 4.381x | 0.987x | 1.003x |
| [observed] hc9 / 64k | 5.085x | 1.010x | 0.998x |
| [observed] hc9 / whole | 4.816x | 1.000x | 0.999x |

[observed] The reference's exact-length-copy diagnostic is **4.35x slower on
fast inputs and 4.95x on HC9**, despite keeping its token parser. This measures
the copy strategy, including replacement loops/calls and changed layout, not
an isolated memory-bandwidth share. In contrast, adding 64 advertised output
bytes changes the reference's combined time to 0.989x / 1.005x.
The large gain comes from wide/fixed copies with logical-run overshoot **inside
existing buffers**, not from granting external writable slack. The roughly
percent-scale extra-capacity effects are within this experiment's layout/load
noise; no extra-capacity speed headline is claimed.

| Level | Rust parse-only / raw full reference | Reference parse-only / raw full reference |
|---|---:|---:|
| [observed] fast | 0.962x | 0.886x |
| [observed] hc9 | 0.960x | 0.864x |

[inferred] The Rust parse-only diagnostic already uses about 0.96x of the raw
reference's *whole* time. This is not a proved lower bound, because elision
changes scheduling/cache behavior, but it leaves little room for copying at
1.10x. The next prototype needs wide stores, overlap handling and a fast
combined short-sequence path; merely proving the current byte loops would
preserve a large performance deficit. The profile supports testing the parity
headline, not assuming that a new source-shaped lowering will reach it.

[observed] Noise/control limits: profile one-minute load was
**3.80–4.94**; median nine-round max/min spread was
**7.3%**, worst 1.23x. The largest change between
session-mean shares was **1.89 percentage points**.
Full-mask/original controls range from 0.996x to 1.035x in the
combined block-setting means, and reach 3.9% deviation in an individual
session mean. There are **30 negative per-file copy estimates** across both
sessions, minimum -2.55 percentage points; none was clipped.
Consequently the reference's 1–3% literal/small-offset shares are not cleanly
resolved as separate positive costs. The large contrast between Rust's copy
cost and the reference's parsing/control cost survives these controls; exact
small-share percentages should not be treated as cycle accounting.

[observed] Complete shares, unmodified ablations, controls, negative estimates
and session differences are in [profile-summary.json](bench/recorded/profile-summary.json),
[profile 1 analysis](bench/recorded/studio-b-profile-1.jsonl.analysis.json), and
[profile 2 analysis](bench/recorded/studio-b-profile-2.jsonl.analysis.json).


## What reaching proved words would require

[observed] UTF-8's hand-written validator had no stores. The lexer proves
16-byte token-record output; that does not supply arbitrary variable-length
byte-copy or overlap theorems. The scalar source checker accepts this decoder,
but [JSON's Floor](../json/proto/STAGE2.md) documents the still-lexer-specific
`EntryShape`, ingress region lengths, scratch partitions, compiler ABI guard
and exporter. Those do not instantiate this four-argument decompressor ABI.
The UTF-8 lowerer takes a different register-level tree. **There is no measured
proved floor here**; C `-O0` is not that floor.

[observed] The current source confirms the floor's restriction:
[`Compiler.lean:55`](../../validator/Validator/Lower/FragmentV1Alloc/Compiler.lean#L55)
rejects an incompatible `EntryShape`; the next guard rejects `lane128` locals.
[`FragmentV1Relation.lean:141`](../../validator/Validator/Showcase/FragmentV1Relation.lean#L141)
requires the seven lexer parameters and three size results, with lexer-specific
padding and region layouts in `ProgramContract`. The store instruction model
being available does not make vector leaves callable from this scalar producer.
An entirely handwritten register-level route could avoid that producer, but
would still need a new entry contract and its own composition/word theorem.

[inferred] The next route needs all of the following before a whole-image claim:

1. An independent total block specification and a decision between strict
   format rejection and raw API compatibility, including the resource limits.
2. Wide scalar or vector stores and frame lemmas for variable output prefixes.
   A 16/32-byte copy must preserve every byte outside its permitted footprint;
   logical-run overshoot inside capacity must be allowed explicitly and proved
   irrelevant to the returned prefix, including on refusal.
3. Overlap proofs: offsets 1/2/4 can use repeated patterns; other offsets below
   a stripe width need sequential production or a proved expansion. For an
   offset of 16, two 16-byte copies must remain load/store then load/store,
   rather than loading both sources before the first store. Long matches at
   larger offsets can overlap too. No whole-match `memmove` substitution.
4. Input/output remaining-capacity and non-wrapping address invariants; length
   accumulators; proof that each match source byte is already initialized or
   was generated earlier in that match; exact malformed-input refusals and
   termination. Pointer/slice alias assumptions must be in the entry contract.
5. A generic entry/ingress/export instantiation for `(src,n,dst,cap)->result`,
   disjoint source/output regions and caller scratch for spills if needed,
   constant SP, an explicit clobber/callee-save convention and an artifact
   manifest. S0's C ABI adapter is not this verified entry construction.
6. A competitive unverified word-shaped decoder before proof work, then exact
   word decoding, ABI/bounds audit and whole-function composition. Reuse the
   scalar loop/control proofs and existing byte/Q-store semantics where they
   apply, not the lexer entry theorem by analogy.

[inferred] A candidate public register convention is `x0=src`, `x1=n`,
`x2=dst`, `x3=cap`, with a signed 32-bit count or `-1` in `w0` and return to
the caller's `x30`. Upper return bits are unobserved. The source `Out` record's
projection into this result must be inside the word theorem. If spills require
a scratch argument, publish its register, extent and alignment before freezing
the entry; include all accesses/initialization in the call. Preserve constant
SP and the declared reserved/callee-save frame. S0's C adapter demonstrates
the call shape but does not establish this convention for a proved image.

[inferred] The memory relation must also account for speculative **reads** of
future output bytes by fixed-width copies. Either the entry supplies readable
output capacity with arbitrary initial contents, or the relation must represent
ignored junk reads safely. The lexer's initialized-prefix read rule cannot be
reused unchanged. Do not silently assume zero-filled output; if initialization
becomes required decoding work, include it in timing. S0 initializes caller
buffers before calls and tests four different contents, but does not prove
independence from those contents for every input.

[observed] The cheap decoder audit used a source-byte-matching warm model and
`lean --run`, never `lake` or a validator build. It tested 33 exact instruction
words: **21 decode, twelve intentionally do not**, with every expected outcome
matching. Scalar byte/wide stores, X-register pairs, single Q loads/stores and
post-index Q accesses are present. Missing: unscaled byte store, unscaled Q
load/store, Q-register load/store pairs and post-index single-vector ST1.
Halfword/word/doubleword DUP and LD1R replication loads are also absent;
byte DUP and two explicit 64-bit lane inserts are present. A repeated 2/4-byte
pattern can be assembled in a scalar register and inserted twice, subject to
its own equivalence/performance check. The
actual reference uses `LDUR Q`, `LDP Q` and `STP Q`, so its exact clang image
cannot simply be presented to this pinned decoder. Single-Q operations and
explicit address arithmetic can express the same intended memory work without
those forms; their speed and proof price remain unmeasured. Evidence and model
hashes: [model-audit.json](bench/recorded/model-audit.json).

[observed] One incidental unqualified `lean --version` command outside the
validator directory invoked Elan's global latest-release lookup; it failed
under the network restriction and fetched nothing. The audit itself is now
explicitly pinned to the existing Lean 4.34.1 executable and refuses a missing
cache instead of invoking Elan. The 33 probes were rerun through that direct
binary with the same results. No remote source or dependency was obtained.

## Proposed bar and price

[inferred] Proposed, **not owner-registered**: the strict block word theorem,
plus **geometric-mean time <=1.10x raw `LZ4_decompress_safe` on each of the four
set/level cells** (parity/held-out x fast/HC9), with 64 KiB and whole-file
results reported separately. <=1.00x is the bold version. The timed boundary
includes every length/offset/capacity/refusal check and every output store;
there is no unproved copy helper or format preflight outside that theorem.
The raw reference acceptance exception remains explicit. A guarded-reference
ratio is supplementary, not a replacement for the raw denominator.

[inferred] This proposed threshold is recorded before inspecting held-out
timings or profile results; it follows the RFC's parity convention rather than
fitting the held-out set. The profile findings must decide whether to invest in
a prototype capable of it. Do not fund a word proof until an unverified
word-shaped prototype, with a complete strict differential and entry/bounds
audit, first reaches the parity-set gate. Freeze that prototype before one
held-out confirmation. If it misses, report/stop or seek a new directional
decision; beating S0's naive C `-O3` alone is not the decompressor headline.

[inferred] A rough **80–160 lane-hour** price after an unverified prototype
passes the performance gate: 12–24 h for specification/algorithm refinement,
16–32 h for the shared entry/export work, 24–48 h for wide-store/overlap/frame
proofs, 16–32 h for capacity/termination and word composition, and 12–24 h for
audit, differential expansion and independent review. These sum to the total;
they are estimates, not work performed or a promise. They assume existing
instruction forms can meet the bar. Adding missing ISA forms, attempting to
prove clang's optimized image directly, or choosing streaming DEFLATE requires
a fresh price. JSON and the decompressor can share generic ABI work, but no
shared implementation is claimed by this lane.

## Risks and reproduction

[inferred] The main risks are the raw API/strict-spec acceptance conflict,
serial token dependencies that copying alone cannot remove, short-offset
production ordering, hidden writes into future output, and assuming a source
checker success buys a generic S3 entry. Counterfactual profile layout effects
and Studio B load make the speed numbers unofficial. Silesia covers varied
binary/text data but not Excord's persistent zlib stream; it does not establish
that LZ4 is the owner's best production format. The held-out split reduces
search leakage and does not replace an independent specification or proof.

[observed] Copyable build, input-generation, check, differential, two-session,
profile, audit and self-contained-binary commands are in
[bench/README.md](bench/README.md). The orchestrator owns the official Studio A
run and the commit. Shared-index writes are denied in this lane's sandbox;
the repository gate includes new files through an ignored temporary index and
object directory, with the real index left unchanged. The orchestrator must
stage files and force-add this ignored report.

[observed] Final validation commands/results:

- `RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/decomp/harness/Cargo.toml --release --offline`: **6/6 unit tests passed**; [log](bench/recorded/tests-all-patterns.txt).
- `showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/all.txt`: **516,682 cases; 41,334,560 calls = 80 per case; 1,700 guard calls; zero unexpected disagreements**. The raw API exceptions remain explicit.
- `cargo run --manifest-path showcase/decomp/proto/fragment-check/Cargo.toml --offline`: **PASS**, one checked/printed function; no decompressor entry theorem.
- `python3 showcase/decomp/bench/audit.py`: **21/33 accepted, all 33 expected outcomes**; explicit cached pinned toolchain.
- `cargo fmt --manifest-path showcase/decomp/harness/Cargo.toml --check` and the corresponding fragment-check command: **passed**.
- `npm run check`, through the root-scoped private-index adapter in [bench/README.md](bench/README.md): **passed**; [final log](bench/recorded/check-final.txt). Fixture repositories use their own indexes; the real worktree index hash is unchanged.

[observed] [self-contained-check.json](bench/recorded/self-contained-check.json)
records the copied final binary's valid-byte checks, both malformed fast-input
refusals and its sole dynamic dependency, `libSystem.B.dylib`. No worktree
commit was made; no real-index staging was possible in this sandbox.
