# libdeflate S0 profile and pinned-model inventory — Draft

[observed] This profiles the **same libdeflate 1.25 image as the accepted
timings**, commit `c8c56a20f8f621e6a966b716b31f1dedab6a41e3`, built unmodified
with Apple clang 21, `-O3 -g -mcpu=native -DNDEBUG`. The linked benchmark hash
is `19a11b84f486604ed95b691333bbdc54632083250bcd04353a11cc175f84f549`.
Commands: `python3 showcase/inflate/bench/profile.py`, then `profile_analyze.py`.
Raw captures/XML reside in `_src/a0/build/profiles/`; their hashes, every sampled
PC, inline symbol and category remain in [profiles.jsonl](bench/recorded/profiles.jsonl).

## Sampled attribution, all corpus cells

[observed] Instruments Time Profiler captured each of the **58** inputs for
three seconds at its default 1 ms frequency, in a separate six-second
`--profile ... 0 6` libdeflate-zlib loop. Captures began from **06:12:58 to
06:21:00 UTC**, after all timing sessions. They contain **188,819** sample
weights of 1 ms. `uptime` is recorded for every invocation; one-minute load
was **2.24–6.11**. There was one decoder process at a time, no fleet/remote job,
and no overlap with this lane's accepted benchmarks.

[observed] Percentages below are equal-file **arithmetic** means of each file's
sample shares, not throughput-weighted means, retired-cycle counters, or times
of separately callable phases. [profile-cells.jsonl](bench/recorded/profile-cells.jsonl)
retains exact fractions and counts. Other includes framing and harness overhead.

| [observed] Set / family / level | Table+header | Literal/length/distance decode | Match copy | Bit reader | Adler | Stored copy | Other |
|---|---:|---:|---:|---:|---:|---:|---:|
| parity / PNG / original | 38.5% | 20.0% | 24.4% | 4.0% | 12.8% | 0.0% | 0.3% |
| parity / Canterbury / 0 | 0.7% | 0.6% | 0.0% | 0.0% | 50.1% | 47.1% | 1.5% |
| parity / Canterbury / 1 | 29.3% | 50.4% | 9.1% | 8.7% | 2.4% | 0.0% | 0.1% |
| parity / Canterbury / 6 | 29.0% | 50.3% | 9.0% | 9.1% | 2.6% | 0.0% | 0.1% |
| parity / Canterbury / 9 | 28.4% | 50.5% | 9.0% | 9.0% | 2.9% | 0.0% | 0.1% |
| parity / archived gzip payload / original | 40.9% | 43.9% | 9.0% | 2.5% | 3.6% | 0.0% | 0.0% |
| held-out / PNG / original | 50.6% | 22.6% | 14.5% | 3.8% | 8.3% | 0.0% | 0.3% |
| held-out / Canterbury / 0 | 0.2% | 0.2% | 0.0% | 0.0% | 52.3% | 47.1% | 0.3% |
| held-out / Canterbury / 1 | 15.0% | 62.4% | 9.1% | 11.7% | 1.8% | 0.0% | 0.1% |
| held-out / Canterbury / 6 | 16.9% | 62.2% | 9.0% | 9.9% | 2.0% | 0.0% | 0.1% |
| held-out / Canterbury / 9 | 17.5% | 61.4% | 8.5% | 10.1% | 2.5% | 0.0% | 0.0% |
| held-out / archived gzip payload / original | 49.8% | 35.1% | 8.8% | 2.7% | 3.6% | 0.0% | 0.0% |

[observed] `profile.py:classify` uses `atos -i` inline frames, not merely the
outer function's call line. Header/tree setup is `decompress_template.h:<337`
except stored-block copying (251–288), plus `build_decode_table`. Match-copy
regions are 590–669 and 726–737. Explicit refill and bit-consumption source
lines form the bit-reader bucket; remaining decode-loop PCs include literal
stores, table lookup, length/distance extraction, checks and control. Out-of-line
libc copies are charged to their library callsite. Thus **table+header is broader
than table construction alone**; parsing a dynamic header is included.

[inferred] Optimized source-line attribution cannot uniquely separate fused
refill/lookup/copy scheduling, and sampling can skid to adjacent instructions.
These are one set of finite sampled profiles, with no confidence intervals or
second campaign. The bit-reader split is a reproducible source attribution,
not a causal “remove these instructions and save this much” measurement.
The compiler can move instructions between lines. The dominant patterns—table
cost on tiny PNGs and compressed telemetry, serial decode on text, Adler on
stored blocks—are more robust than each decimal place.

## Every instruction form in the selected hot functions

[observed] `python3 showcase/inflate/bench/isa.py` disassembles with
`xcrun llvm-objdump --macho --disassemble --mattr=+dotprod,+crypto`, checks that
every function address advances by four (no silently skipped `.long`), then
passes **every actual word** to the project's pinned
`Validator.Arm64.decode` in **Lean 4.34.1**. No validator file was changed or
built in place; temporary oleans and the audit program live under `_src/a0/`.
[isa-summary.json](bench/recorded/isa-summary.json) records the exact model-file
hashes and revision; [isa-words.jsonl](bench/recorded/isa-words.jsonl) lists each
address, word, complete operands and decoder verdict. The complete **93-form
supported inventory with per-function counts** is
[isa-forms.md](bench/recorded/isa-forms.md); the unsupported inventory follows.

| [observed] Function | Instruction sites | Supported model forms | Unsupported sites |
|---|---:|---:|---:|
| `libdeflate_deflate_decompress_ex` (default loop inlined) | 738 | 63 | 21 |
| `build_decode_table` | 354 | 60 | 2 |
| `libdeflate_adler32` (dot-product implementation inlined) | 153 | 30 | 43 |
| `libdeflate_zlib_decompress_ex` | 70 | 27 | 0 |
| Total | 1,315 | 93 distinct across functions | 66 |

| [observed] Unsupported form, exact operand/address class | Sites | Where / purpose |
|---|---:|---|
| `DUP Vd.2D, Xn` | 1 | Inflate repeat-pattern construction |
| `LDR Dd, [Xn, Xm]` | 1 | Inflate 64-bit match transfer through SIMD register |
| `STR Dd, [Xn], #8` | 1 | Corresponding match store |
| `LDUR Qd, [Xn, #signed_imm]` | 4 | Inflate generic-tail match loop (`decompress_template.h:736`) |
| `STUR Qd, [Xn, #signed_imm]` | 4 | Corresponding generic-tail match stores |
| `STP Qd, Qe, [Xn, #imm]` | 10 | Inflate table fill and repeated output |
| `UDIV Xd, Xn, Xm` | 2 | Decode-table construction |
| `MOVI Vd.2D, #0` | 12 | Adler accumulators (equivalent 16B zero idiom is available) |
| `LDP Qd, Qe, [Xn, #imm]` | 2 | Adler 64-byte input loop |
| `UDOT Vd.4S, Vn.16B, Vm.16B` | 8 | Adler unweighted and position-weighted byte sums |
| `ADD Vd.4S, Vn.4S, Vm.4S` | 14 | Adler accumulation |
| `UQSHL Vd.4S, Vn.4S, #6` | 1 | Adler block weighting |
| `ADDV Sd, Vn.4S` | 2 | Adler horizontal 32-bit sums; the model's byte ADDV is different |
| `UMULL Xd, Wn, Wm` | 4 | Adler reduction by constant 65521 |

[observed] The exact model supports the observed scalar add/sub/logic/bitfield,
variable shifts, branches/selects/compares, scalar W/X/B/H and single-Q memory,
GP pairs, multiply/MADD/MSUB and the limited byte-vector forms enumerated by
the linked inventory. “NEON supported” does not imply the missing lane sizes
or address modes are accepted. `ADDP`, `TBX`, `PMULL` (the JSON record's gaps)
do **not** appear in these four functions. Vector ADD **does** appear; UDOT,
32-bit reduction and weighting are additional gaps. Gzip's CRC code is not
inside this audit. External system `memcpy`/`memmove`/allocator instructions
are also outside the static inventory; a word prototype must supply/prove its
own needed copies instead of treating those calls as covered.

## Does the restricted gate look reachable?

[inferred] **Raw tier (i): plausible but unmeasured.** Its refill and Huffman
dependency chain use supported scalar forms. Q pairs can become two single-Q
accesses; unscaled Q accesses can use an adjusted base; D transfers/pattern
construction and widening multiply can be expressed with GP registers and
supported transfers. Table construction could avoid variable division. These
are proposed rewrites, not measured substitutions, and many tiny PNGs are
table-bound. The previous LZ4 success is relevant infrastructure, not evidence
that these rewrites stay within 10% on this format.

[inferred] **Strict zlib tier (ii): no-go recommendation under the unchanged
model and every-cell 1.10× requirement.** Its Adler dependency is material on
stored cells, and the actual fast checksum loop relies on several missing
arithmetic forms. Holding non-Adler work fixed, its 50.1–52.3% share gives a
checksum slowdown allowance of only `1 + 0.10/share`, about **1.19–1.20×**.
Dropping checksum verification would change tier (ii), and using a C checksum
outside the word theorem would weaken the intended headline. No restricted
checksum or complete word decoder was implemented/timed, so **failure of a
prototype has not been demonstrated**. This is an evidence-based funding
recommendation, not an impossibility result or permission to extend the model.
