# Arm d prototype notes — Studio B, 2026-10-24

[inferred] This lane implements the orchestrator's brief, not a new human
ratification. The task authorizes this assembly, the harness arm, and these
notes. The governing context is [LLP 0002.003 §3.1](../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.4](../../../llp/0002.003-validated-native-backend.rfc.md#34-producers),
[§3.5](../../../llp/0002.003-validated-native-backend.rfc.md#35-where-the-speed-comes-from-and-the-bars),
and [§11.2](../../../llp/0002.003-validated-native-backend.rfc.md#112-registered-bars).
Foundation is empty. No LLP or ISA-model file is changed.

## Result

[observed] `validate.s` implements the lookup algorithm in `ALGORITHM.md`.
The selected A10 words passed every existing differential case. All required
tuning axes were measured. The first A10 screening geomeans are below 1.00
on all three sets, which triggered the requested tuning stop. Longer repeat
runs below put some point estimates slightly above 1.00. Every repeat meets
the registered 1.10 bar locally; this is parity evidence, not a robust claim
of a speed win. Studio A's official run and the correctness theorem remain
outstanding.

## Measurement method and attempts

[observed] Source of measurements: `../bench/raw/tuning/A*/run.jsonl` and
`final/run-*.jsonl`, written by the existing `bench/run.mjs`. All artifacts
and input data are under ignored `raw/`; no generated bulk data is tracked.
The machine reported Apple M5 Ultra, 36 logical CPUs, Darwin 27.0.0,
`macstudio-charlie-apt101-b`. Timing is unofficial and other lanes share it.
The initial A0 timing overlapped its differential; tuning began only after
that differential passed. Final repeat 1 briefly overlapped `npm run check`;
repeats 2 and 3 did not overlap this lane's other verification work.

[observed] Each screen uses all 47 parity inputs, 3 rotated rounds, 15 batch
samples per invocation, warmup 10. Each final repeat uses 7 rotated rounds
and 31 samples, warmup 10. Each cell below is the geometric mean of the
per-file ratios of median times (d / b); brackets show min/max of the
per-round geometric means. Those two aggregation orders can give a point
estimate outside the round range. Groups are 9 lipsum, 36 Wikipedia, and
2 exact2 inputs. Correctness-only inputs do not contribute. The runner
prechecks both arms on all selected inputs and records load before each
invocation. There were zero benchmark failures in every run.

| Attempt | Change | lipsum | Wikipedia | exact2 |
|---|---|---:|---:|---:|
| A0 | Straight port: ASCII64, four unrolled checks, one ERR, eager INC, masked64 tail | 0.9972 [0.9966, 1.0007] | 1.0022 [0.9985, 1.0061] | 1.0753 [1.0675, 1.0771] |
| A1 | A0 with ASCII128 and eight unrolled checks (64-byte remainder loop) | 0.9557 [0.9427, 0.9559] | 1.2094 [1.2086, 1.2147] | 1.0421 [1.0280, 1.0457] |
| A2 | A1 with UMAXV/UMOV/GP OR after every full block; ERR still retained | 0.9677 [0.9668, 0.9706] | 1.2268 [1.2262, 1.2335] | 1.0510 [1.0364, 1.0569] |
| A3 | A1 with a counted/reloaded 16-byte body instead of four/eight unrolled checks | 0.9561 [0.9430, 0.9637] | 1.2731 [1.2709, 1.2760] | 1.0601 [1.0519, 1.0601] |
| A4 | A1 with INC computed only on ASCII path; omit redundant tail INC | 0.9498 [0.9478, 0.9500] | 1.1994 [1.1995, 1.2004] | 1.0564 [1.0513, 1.0573] |
| A5 | A4 with full 16-byte tail chunks and one masked <16-byte final chunk | 0.9395 [0.9396, 0.9491] | 1.1998 [1.1984, 1.1997] | 1.0562 [1.0539, 1.0622] |
| A6 | A0 with end pointer, deferred INC, and no tail INC | 0.9870 [0.9840, 0.9896] | 1.0003 [0.9989, 1.0012] | 1.0626 [1.0546, 1.0716] |
| A7 | A0 with end pointer (eager INC retained) | 0.9989 [0.9939, 1.0022] | 1.0048 [1.0011, 1.0073] | 1.0690 [1.0623, 1.0856] |
| A8 | A7 with LDP Q pairs replacing source LDR Q pairs, including tail | 0.9955 [0.9897, 0.9991] | 1.0224 [1.0205, 1.0229] | 1.0682 [1.0494, 1.0726] |
| A9 | A7 with FMOV W,S instead of UMOV W,V.B[0] after reductions | 0.9955 [0.9953, 0.9991] | 1.0047 [1.0039, 1.0051] | 1.0676 [1.0646, 1.0717] |
| A10 | A9 with duplicated latch: ASCII path advances/branches directly; **selected** | 0.9951 [0.9898, 0.9956] | 0.9924 [0.9848, 0.9923] | 0.9913 [0.9920, 0.9984] |

[inferred] The 128-byte decision loses on mixed ASCII/Unicode because it
checks eight vectors when either half has non-ASCII. Per-block reductions,
counted chunk loops, paired loads, and the scalar transfer substitution did
not improve all sets. A10 removes the taken forward jump over the Unicode
body on every ASCII iteration; both branches have a copy of the latch.
The large exact2 gain appears only in that layout change. These are
interpretations of the measurements, not hardware-counter diagnoses.

## Final repeats

[observed] The same A10 image is used in all three independent runner
invocations. Brackets again show each invocation's seven-round range.

| Repeat | UTC start–end | lipsum | Wikipedia | exact2 |
|---|---|---:|---:|---:|
| 1 | 2026-10-24T22:37:40.923Z–2026-10-24T22:37:48.786Z | 0.9951 [0.9895, 0.9951] | 0.9935 [0.9898, 0.9947] | 0.9950 [0.9832, 1.0228] |
| 2 | 2026-10-24T22:37:48.860Z–2026-10-24T22:37:56.662Z | 1.0002 [0.9942, 1.0007] | 0.9895 [0.9818, 0.9920] | 1.0019 [0.9653, 1.0099] |
| 3 | 2026-10-24T22:37:56.744Z–2026-10-24T22:38:04.527Z | 0.9987 [0.9850, 1.0029] | 0.9919 [0.9893, 0.9930] | 1.0047 [0.9788, 1.0104] |

[observed] Across-repeat point-estimate ranges: lipsum 0.9951–1.0002; wikipedia_mars 0.9895–0.9935; generated 0.9950–1.0047. Median point estimates: 0.9987, 0.9919, 1.0019.

[observed] One-minute load across final timed invocations: 2.83–2.95. Final geomean throughput ranges (GB/s): lipsum 19.01–20.31, wikipedia_mars 25.89–27.47, generated 109.46–115.34. These are Studio B values, not replacements for the Studio A 20.3/27.3/117 GB/s record.

## Instruction and fragment boundary

[observed] **The final function requires zero new instruction forms beyond
`validator/Validator/Arm64/Types.lean`.** Its actual code words were evaluated
through the existing Lean decoder: all 196 decode; none describe a store
or a call; the only register-directed control transfer is RET X30. The forms
used are Q literal/unsigned loads, MOVI byte zero, DUP byte from W,
AND/ORR/EOR vectors, EXT, USHR byte #4, TBL with one table, CMHI/CMHS bytes,
UMAXV bytes, FMOV W,S, scalar logical-immediate AND, ADD, CMP, conditional
branches, TBNZ, B, CSET (CSINC alias), and RET.

[observed] A8 tested the sole extra form considered: **LDP Qt1,Qt2,[Xn,#imm]**
without writeback, signed scaled immediate. Its exact encoding is
`0xad400000 | ((imm/16 & 0x7f) << 15) | (Qt2 << 10) | (Xn << 5) | Qt1`.
The actual tested words are `0xad400400` (LDP Q0,Q1,[X0]) and `0xad410c02`
(LDP Q2,Q3,[X0,#32]), in the loop and tail. It was intended to reduce source
load instruction count. No LDP Q is retained.

[observed] Measured cost of avoiding this form (A7 / A8 − 1): lipsum +0.34%, wikipedia_mars -1.72%, generated +0.08%. The extra form did not establish an overall speed benefit. Separate LDR Q is retained. UQSUB, multi-register LD1, UMAXP/ADDP and vector-immediate comparisons are unnecessary and were not introduced. The vendor Arm64 `gt_bits` already uses a byte comparison.

[observed] Existing `Fragment.lean` lacks vector XOR and UMAXV; FMOV W,S
is not a fragment instruction either. A lowering can pair UMAXV with the
existing byte UMOV semantic result, because reduction zeroes all higher
bits, then choose FMOV in the words. Explicit byte XOR and unsigned-max
reduction semantics are still needed in the fragment. Logical AND with the
64-bit rounded-length immediate also exceeds its current 12-bit `Arg.imm`;
it can be expressed with shifts/subtraction, or supported as an encodable
logical immediate. The machine model already covers all these words.
The 24 vector locals can map to v0–v7/v16–v31; virtual local indices need
not equal physical indices.

[observed] Control is an entry test plus a **guarded bottom-tested while
with duplicated latch**: both arms of the ASCII if/else advance p, compare
with end, and branch back. This is expressible as structured while/ite;
there are no cross-iteration or computed jumps. The current fragment's
stated header-tested while lowering does not emit this layout verbatim.
It needs a proved lowering rule for the guarded bottom test / duplicated
latch, or an explicit do-while constructor. This lane changes neither.

[observed] There are no stores or stack accesses. Clobbers are x0–x3,
NZCV, v0–v7, and v16–v31. x18, x19–x30, SP and v8–v15 are preserved.
x0 is the boolean return (w0 zero-extends it). No Apple ABI adapter is needed.
The image's constants are PC-relative literal data; no relocation or external
call is present. Input loads are within `[src,src+n+64)`; image instruction
and literal fetches also read the image. See `ALGORITHM.md` for the masked
padding and stale-PREV rules.

## Verification commands and outcomes

[observed] Commands were run from the worktree root unless marked otherwise.
Shell read/inspection and data-copy commands are omitted here; these are the
commands that verify or measure the artifact:

```sh
node showcase/utf8/bench/inputs.mjs
LASER_BIN=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/utf8/harness/Cargo.toml --release
showcase/utf8/harness/target/release/arm-d --check showcase/utf8/bench/raw/generated/valid-boundaries.bin
showcase/utf8/harness/target/release/arm-d --check showcase/utf8/bench/raw/generated/invalid-truncated-4-three-length-64.bin
showcase/utf8/harness/target/release/differential --inputs showcase/utf8/bench/raw/generated/inputs.txt
```

[observed] Input generation passes the pinned tarball SHA-256 check and
produces 240 correctness / 47 parity inputs. Builds passed. The two smoke
checks report valid and invalid respectively. For **each of A0–A10, and
again for final checked-in source**, differential reports 8,622,356 cases,
155,202,408 calls across six arms and three padding patterns, **zero
disagreements and zero input errors**. It covers 8,221,101 offset cases,
130,880 boundary cases, 250,000 random cases, 20,000 mutated dataset windows,
135 full-file mutations, and 240 inputs. Final elapsed time: 26.671 s.
The variant builds set `UTF8_PROTO_ASM` to the respective absolute
`bench/raw/tuning/A*/validate.s` path; the final build unsets that variable.

```sh
node showcase/utf8/bench/run.mjs --arm b-simdutf=showcase/utf8/bench/raw/tuning/arm-b --arm d-proto=showcase/utf8/bench/raw/tuning/A0/arm-d --rounds 3 --iters 15 --out showcase/utf8/bench/raw/tuning/A0/run.jsonl
```

[observed] Same command for A1–A10 with their paths: **282 timed
measurements and 94 prechecks per screen, zero failures**. Each variant's
source and binary are archived in its ignored directory. Final repeats use
`d-proto=showcase/utf8/harness/target/release/arm-d`, `--rounds 7 --iters 31`,
and fresh `final/run-1.jsonl` through `final/run-3.jsonl` output paths:
**658 measurements and 94 prechecks per repeat, zero failures**. Raw runner
records have file-level medians and complete round/load information.

```sh
node showcase/utf8/bench/run.mjs --input showcase/utf8/bench/raw/generated/valid-boundaries.bin --rounds 1 --iters 1 --out showcase/utf8/bench/raw/tuning/default-arms-smoke.jsonl
```

[observed] Default-arm integration smoke: all six arms selected, **6 prechecks
and 6 measurements, zero failures**. This tiny correctness input contributes
to none of the parity numbers above.

```sh
clang -c showcase/utf8/arm-d/validate.s -o showcase/utf8/bench/raw/tuning/final.o
clang -O2 showcase/utf8/bench/raw/tuning/guard.c showcase/utf8/bench/raw/tuning/final.o -o showcase/utf8/bench/raw/tuning/guard
showcase/utf8/bench/raw/tuning/guard
python3 showcase/utf8/bench/raw/tuning/audit.py
```

[observed] Assembly/link passed. Guard test: **65,409 successful calls**, all
lengths 0..32704, all-ASCII / final truncated lead, 0xff padding, read-only
input memory, and `src+n+64` exactly at a PROT_NONE page. This catches stores
and accesses past the readable padding in those executions. The image audit
uses `otool -t` and `otool -r` and separately assembles A10: **196 code words,
244 image words (784 + 192 bytes), no relocations, exact equality to A10**.
`objdump -d` was also run on the simdutf and prototype binaries to examine
loop layout and reduction transfers; it is inspection, not proof.

```sh
# From validator/:
lake build Validator.Arm64.Decode
lake build Validator.Arm64.Exec
lake env lean ../showcase/utf8/bench/raw/tuning/DecodeFinal.lean
# From worktree root:
LASER_BIN=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/utf8/harness/Cargo.toml --release
cargo fmt --manifest-path showcase/utf8/harness/Cargo.toml -- --check
git diff --check
npm run check
```

[observed] Lean module builds pass (11 and 20 jobs). Executable decoder
audit prints `(196, true, true, true)` and `[]`: all decoded, read-only,
direct control except RET, and no undecodable word. Harness test: **1/1
passed**, no failed bin/doc tests. Formatting initially identified two
formatting differences; `cargo fmt` fixed them and the check now passes.
Whitespace check passes. Repository gate passes: **22/22 caps tests**, issue
format valid, **127 LLPs / 623 refs / 0 errors / 0 unchecked**. It sees only
tracked files, so it does not yet include this lane's new files; the
orchestrator must add them and rerun. This lane did not run git add or commit.
An inline Python check also resolved every relative Markdown file link in
both new documents successfully.

## Decisions and outstanding work

[inferred] Choices not dictated by the brief: retain the exact three-table
lookup algorithm; preserve simdutf's stale PREV across ASCII; mask a complete
64-byte tail to zero rather than copying spaces to stack; consume every full
64-byte block, including an exact final block; eagerly carry INC; retain four
unrolled checks and 64-byte ASCII decisions; use one vector error accumulator
with one final reduction; use an end pointer and duplicated latch; use FMOV
for reduction results; reject LDP Q; honor Apple ABI inside the function;
expose an opt-out `proto` Cargo feature/default arm and the temporary-source
environment override; retain nominal n as bytes_consumed for the boolean arm;
use 3×15 screening and 3 independent 7×31 final runs; stop on A10's screening
result and report final noise honestly. No new external dependency, tracker,
skill or blocking gate was added.

[inferred] Outstanding: the parallel lane's lookup correctness theorem;
the reader/tail equivalence stated in `ALGORITHM.md`; fragment support and
lowering composition for XOR/reduction/bottom-test layout; the end-to-end
word theorem and its termination, ABI and read-footprint facts; quiet official
Studio A measurements; a robust speed-win claim (the repeated ratios straddle
1.00 on two sets). The executable model audit is finite evidence only.

## Wall-clock milestones (UTC)

[observed] Start/first checks/final milestones were read with `date -u`;
runner starts/ends are its UTC timestamps. Attempt start/end stamps use
`date -u` around build + differential + screen; they include all three steps.

| Milestone | UTC |
|---|---|
| Start | 2026-10-24T22:24:13Z |
| First assembled words (build completed) | 2026-10-24T22:25:46Z |
| First correct words (valid + invalid smoke) | 2026-10-24T22:26:03Z |
| First complete differential passed | 2026-10-24T22:26:29Z |
| A0 | 2026-10-24T22:26:04.138Z – 2026-10-24T22:26:06.409Z |
| A1 | 2026-10-24T22:27:49Z – 2026-10-24T22:28:20Z |
| A2 | 2026-10-24T22:28:20Z – 2026-10-24T22:28:51Z |
| A3 | 2026-10-24T22:28:51Z – 2026-10-24T22:29:22Z |
| A4 | 2026-10-24T22:29:22Z – 2026-10-24T22:29:53Z |
| A5 | 2026-10-24T22:29:53Z – 2026-10-24T22:30:23Z |
| A6 | 2026-10-24T22:30:43Z – 2026-10-24T22:31:15Z |
| A7 | 2026-10-24T22:31:15Z – 2026-10-24T22:31:46Z |
| A8 | 2026-10-24T22:32:03Z – 2026-10-24T22:32:35Z |
| A9 | 2026-10-24T22:33:11Z – 2026-10-24T22:33:43Z |
| A10 | 2026-10-24T22:35:17Z – 2026-10-24T22:35:49Z |
| Final native guard and build passed | 2026-10-24T22:36:40Z |
| Final differential passed | 2026-10-24T22:37:33Z |
| Final repeat 1 | 2026-10-24T22:37:40.923Z – 2026-10-24T22:37:48.786Z |
| Final repeat 2 | 2026-10-24T22:37:48.860Z – 2026-10-24T22:37:56.662Z |
| Final repeat 3 | 2026-10-24T22:37:56.744Z – 2026-10-24T22:38:04.527Z |

[observed] Frozen image SHA-256 (`__text`, code + pool): `2887d9b8f7b6d6d7c16882478fc486847fda202e7d81d58f36c2c3da76827301`. Final assembly source SHA-256: `9e45863d59b9b59839a3e3562618259779e042f0093d461e8dfc1147c6c11742`. The A10 screen source differs only by final comments and assembles to identical bytes.

[observed] End / final gate passed (`date -u`): **2026-10-24T22:41:43Z**.
