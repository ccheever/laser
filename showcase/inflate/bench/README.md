# DEFLATE S0 benchmark — Draft

[observed] This is measurement/scoping for
[LLP 0010 §12](../../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#12-direction-panel--2026-11-09).
Orientation read root LLP 0000, the empty foundation and current overlays,
LLP 0002.003 §3.3/§3.6, the LZ4 record §§1–2, its REPORT/CONTRACT/PROTO, JSON's
CONTRACT, the rules/scope fence and `style`. Only implemented specifications bind;
this lane adds no language/compiler/proof/product changes or new process gate.
The current live boundary is [BOUNDARY.md](../BOUNDARY.md); the proposed claim
is [CONTRACT.md](../CONTRACT.md). The orchestrator owns later registration and
the product adapter decision.

## Inputs and split

[observed] [corpus.jsonl](corpus.jsonl) freezes **58** zlib streams, their exact
raw-DEFLATE payloads, and decoded-byte hashes. All bytes reside under
`~/projects/laser-lanes/_src/a0/corpus/`; no private product bytes or third-party
source/binary is committed. Raw and decoded paths in the manifest are relative
to `_src/a0/`. The manifest hash and freeze time precede every timing, including
the excluded pilots: [freeze.json](recorded/freeze.json).

| [observed] Family | Parity / held-out streams | Provenance and transformation |
|---|---:|---|
| PNG | 6 / 6 | Exact original IDAT concatenations from 12 tracked assets at exact2 `c789d844475fdefb1223ad495f445928167cf934`; preserve encoder bytes and record FLEVEL, never invent a level. |
| Canterbury | 24 / 20 | Eleven files, six / five source-disjoint, each compressed by Python/system zlib **1.2.12** at levels **0,1,6,9**, default strategy, 32 KiB window. |
| Archived gzip payload | 1 / 1 | Two tracked `game/bench/results` recordings at the same exact2 commit. Strip simple ten-byte gzip header and eight-byte trailer; preserve raw DEFLATE; add a zlib header and computed Adler. These are archive-shaped diagnostics, not a live gzip path. |

[observed] The Canterbury original URL returned HTTP 403. The fetched public
mirror is [c4milo/stdx's corpora release](https://github.com/c4milo/stdx/releases/download/corpora/cantrbry.tar.gz),
archive SHA-256 `f140e8a5b73d3f53198555a63bfb827889394a42f20825df33c810c3d5e3f8fb`.
The [corpus owner's inventory](https://corpus.canterbury.ac.nz/descriptions/)
lists the same eleven file names and sizes. Every source/member, compressed
stream and decoded result has a SHA-256 in the manifest. Different compression
levels of a file always stay on one side; no decoded hash is shared by the two
sets. The held-out **candidate** is still unmeasured: S0 only times incumbents.

## Arms and exactly what is timed

| Arm | Entry / included state work |
|---|---|
| [observed] `libdeflate-zlib` — denominator | Unmodified libdeflate **1.25**, commit **`c8c56a20f8f621e6a966b716b31f1dedab6a41e3`**, `libdeflate_zlib_decompress_ex`; reused decompressor, per-call Huffman table build, header/checksum and exact-consumed-count check. |
| [observed] `fdeflate-png` | Product's **fdeflate 0.3.7** decoder, one-shot `read`, `ignore_adler32`, full `is_done()` required. A fresh decoder/table allocation and drop are included on every call. This is a kernel arm, not complete PNG decoding. |
| [observed] `fdeflate-adler` | Same decoder and one-shot schedule, Adler verification enabled. |
| [observed] `zlib` | macOS system **zlib 1.2.12**, `inflateReset` + `inflate(Z_FINISH)` through a reused z_stream. Reset is timed; initial allocation is outside. Its API permits an unused suffix. |
| [observed] `libdeflate-raw` | Same library, `libdeflate_deflate_decompress_ex`, identical raw payload, no framing/checksum. This is tier (i), not another tier-(ii) winner. |
| [observed] `libdeflate-fresh` | Denominator plus per-call decompressor allocation/free, to expose initialization asymmetry on tiny images. |
| [observed] `fdeflate-row8k` | Same product decoder with 8 KiB input/output increments and the last 32 KiB history exposed. Fresh allocation/drop included; checksum ignored. Retains a contiguous caller buffer and does not copy/shift PNG row storage or run filters. A diagnostic for chunking, not an end-to-end product replay. |

[observed] fdeflate 0.3.7 `decompress.rs:992–1000` unconditionally updates Adler
on the final `read`, even in ignore-checksum mode. Consequently `fdeflate-png`
and `fdeflate-adler` have nearly the same one-shot cost. Chunking changes the
amount of output in that final call; the row8k diagnostic is materially different
on stored blocks. Do not describe the one-shot ignore flag as zero checksum work.

[observed] No Laser arm was implemented: it was optional, and a new bit/Huffman
decoder was displaced by the product-boundary, profiling and ISA measurements.
No new Arm64 words or decoder algorithm were written. Assembly here is a
disassembly of third-party machine code. No theorem is claimed.

[observed] Every timed invocation prechecks all seven complete outputs against
the frozen original bytes. Inputs, output buffers, initial zlib/libdeflate state,
I/O and expected-byte projection are outside timing. Fresh-state costs are
included only where named above. The non-fresh libdeflate object may cache fixed
tables across calls, as its public reusable API allows. Output capacity equals
the known decoded size; zero input padding/output slack is advertised.

[observed] Calibration doubles a batch to >=3 ms (or 2^20 calls). Nine rounds
shuffle all seven arms with a deterministic PRNG; each call's returned count
and output memory escape a compiler barrier, and every round compares the full
last output. The decoder calls are compiled in distinct units with no LTO.
`CLOCK_MONOTONIC` encloses the entire batch, including the result check. `uptime`
runs before **every** timed arm batch, outside its timer. All timings are
unofficial: the shared 36-core Apple M5 Ultra is not reserved or affinity-pinned.
Build jobs are limited to six; benchmarking uses one decoder process at a time.

[observed] Accepted sessions use one executable SHA-256,
`19a11b84f486604ed95b691333bbdc54632083250bcd04353a11cc175f84f549`:
two parity sessions and exactly one held-out session. The three environment
records retain UTC start/end, CPU/kernel, manifest and binary hash. Four early
parity pilots are excluded and preserved externally: first the row diagnostic
was added, then actual CMake flags revealed upstream **overrides Release to
`-O2`**. The final unmodified source uses RelWithDebInfo with verified
`-O3 -g -mcpu=native -DNDEBUG`. [pilot-history.json](recorded/pilot-history.json)
preserves the excluded-file hashes/reasons. No held-out timing preceded that fix.

## Summaries, correctness checks and profile

[observed] `analyze.py` takes each input/arm/session's nine-round median, divides
by that input's libdeflate-zlib median, then takes equal-file geometric means
per split/family/level. Parity's two sessions have equal weights. GB/s is decoded
bytes/ns with the same weights; **a cell's median-ns geomean is not total batch
latency**. Nothing averages over the 12 cells to pass the proposed bar.
[timing-cells.jsonl](recorded/timing-cells.jsonl),
[per-file values](recorded/timing-per-file.jsonl),
[the readable table](recorded/timing-table.md) and
[noise/load summary](recorded/timing-summary.json) retain all results.

[observed] `strictness.py` generates 13 API witnesses (including two valid
padding/empty cases). All seven arms are recorded; unexpected canary damage
fails the run. It is a directed inventory, not a strictness proof or exhaustive
malformed-input test. `guard.py` uses a separate executable and the same linked
libraries for **812** valid calls: all 58 streams × seven arms × two protected
edge placements. Source pages are read-only; destination suffix/prefix canaries
and inaccessible pages check zero-slack calls. No word/function theorem follows
from these smoke checks. The timed executable is unchanged by guard testing.

[observed] `profile.py` uses Instruments Time Profiler, three-second captures at
the default 1 ms sampling frequency, one process per frozen input. It exports
full backtraces and resolves **inline** DWARF with `atos`; unlike `sample`'s
collapsed output, the export retains every sampled PC. PC category definitions
are in the script. [PROFILE.md](../PROFILE.md) explains attribution limits;
raw `.trace`/XML stays under `_src/a0/build/profiles/`, with compact PC receipts
in git. Profiles happen after all accepted timings and never overlap our timing
jobs. The ISA audit invokes the actual pinned Lean `decode`, not a mnemonic list.

## Reproduce on Studio A

[observed] Run from the worktree root. All build/temporary products stay in the
external authorized directory. The direct rustc build reads the existing local
Cargo registry's fdeflate and simd-adler32 sources; its exact file hashes and
compiler versions are in [build.json](recorded/build.json). It does not build,
modify, fetch into, or copy a target directory from exact2.

```sh
mkdir -p ../_src/a0/downloads ../_src/a0/build ../_src/a0/canterbury
curl -fL https://codeload.github.com/ebiggers/libdeflate/tar.gz/c8c56a20f8f621e6a966b716b31f1dedab6a41e3 -o ../_src/a0/downloads/libdeflate-c8c56a20.tar.gz
tar -xzf ../_src/a0/downloads/libdeflate-c8c56a20.tar.gz -C ../_src/a0
curl -fL https://github.com/c4milo/stdx/releases/download/corpora/cantrbry.tar.gz -o ../_src/a0/downloads/cantrbry.tar.gz
tar -xzf ../_src/a0/downloads/cantrbry.tar.gz -C ../_src/a0/canterbury
python3 showcase/inflate/bench/corpus.py --replay
python3 showcase/inflate/bench/build.py
python3 showcase/inflate/bench/run.py parity replay-parity-1
python3 showcase/inflate/bench/run.py parity replay-parity-2
python3 showcase/inflate/bench/run.py heldout replay-heldout
python3 showcase/inflate/bench/strictness.py
python3 showcase/inflate/bench/guard.py
python3 showcase/inflate/bench/isa.py
```

[observed] `run.py` first verifies every manifest input/raw/output hash and
refuses to overwrite an existing session. `analyze.py` defaults to the delivered
`native-*` session names; change its explicit session list for a new campaign,
without mixing binaries. `profile.py` similarly refuses to overwrite a recording.
An external-directory backup is needed before rerunning a profile/build campaign
if its prior raw artifacts are to remain recoverable. No script installs
anything system-wide or adds an external crate to Laser's workspace.
