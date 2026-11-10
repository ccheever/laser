# DEFLATE S0 — Draft, 2026-11-10 UTC

[inferred] **Recommend no-go for funding the full strict-zlib 1.10× prototype under the unchanged model.**
Raw DEFLATE looks plausible; the checksum and product integration do not yet justify that bet.
This is a funding recommendation, **not a measured prototype failure**; no new decoder words or proof exist.

[observed] **Boundary:** exact2 `c789d844475fdefb1223ad495f445928167cf934` runs Linux PNG through
`png 0.18.1 → fdeflate 0.3.7`, incrementally into sampled rows. Apple/web use platform codecs.
The supplied revision has **no Excord gateway**; gzip server code is encoding, with decoding in tests/build tools.
[BOUNDARY.md](BOUNDARY.md) cites exact files/lines, attacker exposure, sizes and unknowns.

[inferred] **Tier:** (i) raw RFC 1951 one-shot; (ii) zlib header/window/Adler and exact extent.
PNG needs (ii)'s semantics and currently needs resumability; general replacement requires future tier (iii).
A bounded whole-image adapter must respect the 32 MiB decode ledger; it is not delivered here.
[CONTRACT.md](CONTRACT.md) proposes zero padding/slack, 32 KiB scratch and strict refusal rules.

[observed] **Corpus:** 58 streams: 12 original PNG IDAT, two archived gzip payloads rewrapped without
changing DEFLATE, all 11 Canterbury files at zlib levels 0/1/6/9. Source-disjoint parity/held-out split
frozen at 06:01:44 UTC before any timing; bytes stay in `_src/a0/`, hashes/origins in [manifest](bench/corpus.jsonl).

[observed] **Unofficial Studio A timings:** relative time to reused libdeflate-zlib **1.25**, pinned
`c8c56a20f8f621e6a966b716b31f1dedab6a41e3`; clang `-O3 -mcpu=native`. Lower is faster.
PNG/adler are one-shot fdeflate; row8k is a chunking diagnostic; raw omits zlib/checksum; fresh includes allocation.

| [observed] Set / corpus / level | libdeflate GB/s | fdeflate PNG | fdeflate Adler | system zlib 1.2.12 | raw / zlib | fresh / reused | row8k |
|---|---:|---:|---:|---:|---:|---:|---:|
| parity / PNG / original | 5.636 | 1.481× | 1.460× | 1.390× | 0.864× | 1.007× | 1.308× |
| parity / Canterbury / 0 | 42.404 | 2.051× | 2.049× | 2.312× | 0.462× | 1.379× | 1.369× |
| parity / Canterbury / 1 | 1.583 | 1.384× | 1.380× | 1.101× | 0.975× | 1.015× | 1.349× |
| parity / Canterbury / 6 | 1.825 | 1.390× | 1.382× | 1.108× | 0.969× | 1.012× | 1.355× |
| parity / Canterbury / 9 | 1.855 | 1.374× | 1.378× | 1.117× | 0.974× | 1.020× | 1.343× |
| parity / archive / original | 2.411 | 1.157× | 1.172× | 1.141× | 0.960× | 0.994× | 1.124× |
| held-out / PNG / original | 3.728 | 1.439× | 1.428× | 1.154× | 0.916× | 1.032× | 1.341× |
| held-out / Canterbury / 0 | 41.406 | 1.479× | 1.490× | 2.262× | 0.371× | 1.086× | 0.735× |
| held-out / Canterbury / 1 | 1.368 | 1.320× | 1.326× | 1.052× | 0.989× | 1.003× | 1.297× |
| held-out / Canterbury / 6 | 1.577 | 1.324× | 1.334× | 1.075× | 0.975× | 1.013× | 1.292× |
| held-out / Canterbury / 9 | 1.575 | 1.299× | 1.310× | 1.060× | 0.969× | 0.997× | 1.277× |
| held-out / archive / original | 3.009 | 1.155× | 1.167× | 1.135× | 0.950× | 0.991× | 1.108× |

[observed] Two parity sessions, one held-out, nine interleaved rounds: **5,607 samples**, 623 complete-output
prechecks, no byte mismatches; `uptime` before every batch, load **1.99–7.34**. Equal-file geometric means
of per-file median time ratios; median round max/min **1.059×**, worst **2.739×**; largest parity cell change
**3.42%**. These are shared-machine results. [bench/README.md](bench/README.md) and [receipts](bench/recorded/timing-summary.json).

[observed] **Profile:** all 58 inputs, Instruments/inline-DWARF PC attribution, 188,819 weighted samples.
PNG table/header **38.5–50.6%**, match copies **14.5–24.4%**; compressed Canterbury decode loop **50.3–62.4%**,
bit reader **8.7–11.7%**; stored Canterbury **50.1–52.3% Adler**, **47.1% copying**.
These are sampled source categories, not causal cycle partitions; all cells and commands are in [PROFILE.md](PROFILE.md).

[observed] **ISA:** actual pinned Lean decoder audits every word in 1,315 instruction sites; 66 fail decode.
Inflate: Q pairs, unscaled Q, D transfers, GP→2D DUP (21 sites); tables: UDIV X (2).
Adler: UDOT, vector ADD 4S, ADDV 4S, UQSHL 4S, Q pairs, MOVI 2D and UMULL (43).
ADDP/TBX/PMULL are absent from these functions. [Complete forms and words](bench/recorded/isa-forms.md).
[inferred] Raw substitutes look feasible; holding other work fixed, Adler has only **1.19–1.20×** slowdown
headroom. No model-restricted checksum/loop was timed; a passing tier-(ii) result is unsupported today.

[observed] **Prior art:** Coq, Lean (`lean-zip`), Verus (`verified-tiff`) decoders and QuickProof's edited-zlib
C verification already exist. Located Lean decode result is about **2.5× libdeflate**, TIFF is slower than libtiff,
and no qualifying libdeflate-class result was located. [PRIORART.md](PRIORART.md) links fetched primary pages/theorems.
[inferred] Do not claim “first verified DEFLATE”; the potential claim is strictness + word-level theorem + speed.

[inferred] **Bar proposed for registration, not accepted here:** name the above libdeflate commit/build/API;
candidate **≤1.10× time in each of all 12 split/family/level cells**, with no averaging away a failure.
Require both parity sessions individually, freeze the candidate, then held-out once; retain per-file results/load.
Tier (i) compares with libdeflate-raw; tier (ii) with libdeflate-zlib. Time all strict checks, scratch setup,
framing and checksum needed by that tier. Use the same buffers/caps and independently check refusals/bytes.
Every executed candidate instruction and necessary helper must decode under the pinned model, with no model
extension or unproved C checksum/copy escape. Stop if any cell fails or no real product adapter qualifies.
No proof funding until those conditions pass; source-window and 284+31 disagreements cannot be relabeled successes.

[inferred] **Three largest risks:** (1) one-shot buffers conflict with the product's row/memory policy;
(2) Adler's missing SIMD forms threaten the every-cell bar; (3) strict tree/window/length rules and overlap/bounds
need an independent spec and may add cost, especially in tiny table-bound PNGs. No proof-cost estimate is measured.

[observed] **Delivered/limits:** corpus regeneration matches all 58 hashes; 812 valid guard-page calls pass;
13 directed malformed/valid API witnesses recorded. Optional Laser decoder omitted to prioritize S0 evidence.
No gateway traffic, end-to-end PNG timing, streaming replacement, word prototype, proof or product change.
`npm run check` passed at the first checkpoint; final validation is recorded in `bench/recorded/check.txt`.

## Dated correction — 2026-11-10 UTC

[observed] The product pin above was an old branch, not current main. Main
`0b5ce1a6909ea7453915f05d98b82fdc9c982a65` has the Excord gateway;
[REPORT-GATEWAY.md](REPORT-GATEWAY.md) measures its persistent sync-flush
fflate path against streaming native arms. The PNG measurements above remain
historical evidence at their stated pin; the no-go recommendation does not
cover the newly surveyed checksum-free gateway boundary.
