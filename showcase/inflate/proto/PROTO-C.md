# Gateway C ceiling — Draft, 2026-11-10 UTC

[observed] Design in ten lines (`DESIGN.md`, `inflate_msg.c`):

1. One whole nonfinal sync-flush message, with exact input/output extents.
2. Explicit state: 32 KiB ring, advertised window, header-seen and poison flag.
3. Ring spans only for matches before current output; output-local fast path.
4. Scalar 64-bit reservoir, guarded overlapping eight-byte refill, exact byte tail.
5. Dynamic literal/distance roots 9/6; two-level packed 32-bit entries.
6. Immutable fixed roots 9/5 and precode root 7.
7. Strict canonical builds in 7,504 bytes; no table cache across calls.
8. Fast loop requires eight input bytes and 272 remaining output bytes.
9. Sequential 16/8-byte transfers, short-distance recurrence seed, exact fallback.
10. All checks, output copies and carried-history updates are inside timing.

[observed] Differential (`differential.py`, `history_matrix.py`, `guard.py`):
102/102 frozen messages, six connections: byte-exact output AND full logical
history against zlib-ng, system zlib and an independent bit grammar; 1,020 C replays.
26,907 additional generated/malformed/state/cap cases; 13,028 poison retries;
three admission probes; 5,602 guard-page calls; **zero unexpected disagreements**.
`DIFFERENTIAL.md` lists every observed stock acceptance difference, distinguishing
incomplete streaming prefixes from complete boundaries, and unused HDIST 31/32.

[observed] Timings: `python3 showcase/inflate/proto/bench.py analyze parity-1 parity-2`;
raw rounds/build hashes/uptime in `recorded/`. Decimal inflated MB/s; time ratios.
`clang -O3 -mcpu=native -g -fno-builtin -fno-lto -fno-stack-protector`;
no-vec adds `-fno-vectorize -fno-slp-vectorize`. Pinned zlib-ng 2.2.5, system 1.2.12.

| Session / cell | zlib-ng MB/s | system MB/s | C MB/s | C / ng | C / system | no-vec MB/s | no-vec / ng | no-vec / system |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| parity-1 / control | 194 | 156 | 226 | 0.856 | 0.688 | 228 | 0.851 | 0.684 |
| parity-1 / dispatch | 1355 | 1288 | 1237 | 1.095 | 1.041 | 1240 | 1.092 | 1.038 |
| parity-1 / ready-base | 2368 | 3199 | 2744 | 0.863 | 1.166 | 2697 | 0.878 | 1.186 |
| parity-1 / ready1m | 3099 | 4625 | 3236 | 0.958 | 1.429 | 3309 | 0.937 | 1.398 |
| parity-1 / ready3m | 3005 | 4492 | 3178 | 0.946 | 1.414 | 3178 | 0.945 | 1.413 |
| parity-1 / dictionary-test | 9743 | 7664 | 9736 | 1.001 | 0.787 | 9870 | 0.987 | 0.776 |
| parity-2 / control | 195 | 155 | 231 | 0.841 | 0.668 | 229 | 0.851 | 0.676 |
| parity-2 / dispatch | 1315 | 1280 | 1291 | 1.018 | 0.991 | 1291 | 1.018 | 0.991 |
| parity-2 / ready-base | 2373 | 3216 | 2740 | 0.866 | 1.174 | 2663 | 0.891 | 1.208 |
| parity-2 / ready1m | 3103 | 4626 | 3299 | 0.941 | 1.402 | 3325 | 0.933 | 1.391 |
| parity-2 / ready3m | 3037 | 4524 | 3195 | 0.951 | 1.416 | 3193 | 0.951 | 1.417 |
| parity-2 / dictionary-test | 9729 | 7685 | 9870 | 0.986 | 0.779 | 9893 | 0.983 | 0.777 |

[observed] Seven shuffled rounds/session, 2,856 samples, **737,800** timed message
calls checked byte-for-byte; per-message round medians summed within cells.
Uptime before every invocation: one-minute load **3.91–4.17**, shared M5 Ultra.
Unofficial kernel timings; allocation/reset/verification and FFI/JSON are excluded.
Only parity was timed; heldout remains reserved for a frozen word candidate.

[inferred] Profile phase shares below classify observed leaf samples by the first
PC in each macOS sample group, using `atos -i` inline frames (`profile_analyze.py`).
Three-second/1 ms captures of the normal optimized source, all parity cells;
driver state restoration is excluded. These are sampled estimates, not cycle
accounting; decode/control includes bit reading, Huffman lookups and strict checks.

| Cell | samples | tables | decode/control | match/stored copies | carried/exact matches | history update |
|---|---:|---:|---:|---:|---:|---:|
| control | 392 | 0.0% | 98.5% | 0.0% | 0.0% | 1.5% |
| dispatch | 1187 | 31.1% | 42.0% | 0.0% | 25.1% | 1.9% |
| ready-base | 2125 | 17.3% | 74.8% | 0.0% | 3.1% | 4.8% |
| ready1m | 2322 | 2.7% | 97.2% | 0.0% | 0.0% | 0.1% |
| ready3m | 2316 | 2.8% | 97.2% | 0.0% | 0.0% | 0.0% |
| dictionary-test | 2029 | 12.5% | 3.0% | 71.8% | 2.4% | 10.3% |

[observed] **C gate PASS:** all six parity cells <=1.10× zlib-ng in both sessions;
worst is dispatch **1.095×**. The no-vec build also passes all twelve cells,
worst **1.092×**. C remains **1.17–1.43× system zlib on READY**.
[inferred] Dispatch's table setup and carried/exact copies explain its narrow
margin; dictionary time is mainly match copies. Strict checks were retained.

[observed] ISA audit (`audit.py`): normal C 99 unsupported compiler-selected sites
/ 2,925 words; no-vec 13 / 2,150. `DESIGN.md` maps every hot operation to available
pinned forms and substitutions. Decoder object has **no external symbols**.
[inferred] This C result permits consideration of words; it is not a word-image
speed/model pass or a proof. No words were written and no heldout timings taken.

[inferred] Words must preserve refill credit, strict table validity, initialized
periodic copies, advertised-window/ring ordering, exact extents, poison and ABI.
Three largest risks: (1) dispatch headroom (only 0.5%) and missing-form
substitutions; (2) strict parser/overlap/refill proof complexity and malformed
cases beyond finite tests; (3) synthetic corpus, untimed heldout and host/phone/FFI
costs, plus faster system-zlib READY. A quiet-machine word gate remains necessary.

[observed] `npm run check` passes (`recorded/check.txt`); all changed paths stay
under proto/gateway-bench. The lane stops at the C handoff; no words or proof.
