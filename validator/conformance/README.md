# Arm64 hardware conformance

[observed] [harness.c](harness.c) executes one instruction and
[Conformance.lean](../Validator/Arm64/Conformance.lean) compares it with
`Validator.Arm64.step`: every X0–X30, V0–V31 (128 bits), SP, PC, NZCV and
scratch byte. This is finite evidence for the trusted ISA model in
[LLP 0002.003 §3.1](../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
not a proof that its instruction meanings match hardware.

## Reproduce

[observed] Requirements are macOS arm64, Apple clang/command-line tools,
pthread/libc and Lean 4.34.1 via Lake; no third-party dependencies.

~~~sh
validator/conformance/run.sh --seed 0x8b31c724e509ad6f \
  --cases-per-form 256 --output /tmp/arm64-conformance
cd validator
lake exe arm64-tests
python3 Validator/Arm64/fixtures.py --check
python3 conformance/test.py /tmp/arm64-conformance/results.jsonl
~~~

[observed] [run.sh](run.sh) builds with `clang -O2 -Wall -Wextra -Werror`,
exports checker-owned templates, probes SP alignment in child processes,
executes hardware, then checks every record. It returns nonzero for execution
errors, invalid records, state differences, missing forms or incomplete field
coverage. It checks a partial file after a hardware crash too. The output keeps
`results.jsonl`, `forms.tsv`, `summary.txt` (per-form results and coverage),
`diffs.txt`, `harness.log`, `sp-probes.txt`, `machine.txt`, `sources.sha256`,
`build.log` and the executable. Hashes include the model, checker, coverage
specifications, harness source/binary, templates and raw results. An existing
output directory is overwritten; use a fresh destination to preserve evidence.

## Placement, capture and memory

[observed] The harness maps a sparse 288 MiB `MAP_JIT` region. Each instruction
gets an independently sampled 4-byte-aligned offset within its central 32 MiB,
with 8 KiB edge guards and the entry/capture pages excluded. Entry is at
144 MiB; capture is 4 KiB later. Only populated spans are written and their
instruction cache is invalidated, after JIT write protection is restored.
Thus ADR/ADRP observe real PCs with varying low 12 bits and 4 KiB page positions
within Apple's larger pages. SplitMix64 is seeded explicitly; absolute
addresses still vary under ASLR and are preserved in each record.

[observed] Landing stubs save X0, capture their own address using ADR, and jump
to capture through X0. This indirect jump reaches capture even at B/BL's
extreme displacements. No C call or flag-writing operation intervenes between
state loading, the tested word and capture. Reported branch outcomes and PC
come from the actual landing, independently of the model's condition logic.

[observed] Entry saves host X19–X30 and Q8–Q15. The capture register rotates
among X19–X29, excluding every encoded operand-sized field, and is recorded
in `capture_register`. Its actual pointer is recorded in `pre.x`; it is never
used by the tested instruction. X28 is fully available as a destination,
source, address base or index. All other modeled writable registers are
loaded, captured and compared before restoring the host ABI.

[inferred] X18 writes and assignments of address/index values to X18 remain
excluded. Apple reserves X18; saving/restoring it around a word would not
establish safety if an asynchronous platform use intervened. The harness does
not claim that safety. Read-only X18 operands use its actual recorded value.
BR/RET additionally exclude Rn=31: XZR would target address zero, where no safe
landing is available. These exclusions reduce their safe encoding domain to
30 words; coverage requires all 30.

[observed] The scratch window is 2,048 bytes. A uniformly sampled effective
address lies inside it, and the base compensates for the encoded offset.
Unsigned imm12 therefore spans 0..4095 independently of access size. Bases
can lie below scratch, and writeback can finish outside scratch; neither is
subsequently dereferenced by capture. Register indexes mix full 64-bit values,
32-bit unsigned/signed extrema and random values; W extensions also receive
random ignored high bits. Index 31 is XZR, and Rm=Rn cases solve
`base + extend(base) * scale = access` modulo 2^64 rather than suppressing
aliases. Safe load/store operand aliases remain allowed; the decoder's
constrained-unpredictable pair and writeback overlaps remain excluded.

[observed] Studio B's `--probe-sp` results are SIGBUS (signal 10) when an
initially misaligned SP is used as a load base, and successful execution for
both pre-index and post-index loads producing SP+1. SP starts aligned whenever
used as a base; writeback offsets are unrestricted by final alignment.
Capture uses the chosen X register until host SP is restored, so its next use
of SP as a base is aligned. Ordinary data accesses can be unaligned too.

## Ranges and mandatory classes

[observed] The 192 forms are owned by
[Decode.lean](../Validator/Arm64/Decode.lean). Operations, widths, memory sizes
and addressing modes have separate form names. The table gives encoding
domains sampled by [harness.c](harness.c); minima and maxima are mandatory,
not merely probabilistic. The complete per-form declarations are exported in
`forms.tsv` from
[ConformanceCoverage.lean](../Validator/Arm64/ConformanceCoverage.lean).

| Forms / family | Sampled displacement or immediate domain |
|---|---|
| B, BL | −134,217,728..+134,217,724 bytes, multiples of 4 |
| B.cond, CBZ/CBNZ W/X | −1,048,576..+1,048,572 bytes, multiples of 4 |
| TBZ, TBNZ | −32,768..+32,764 bytes, multiples of 4; bit number 0..63 |
| LDR X/Q literal | −1,048,576..+1,048,572 bytes, multiples of 4, including addresses not aligned to 8/16 bytes |
| ADR | −1,048,576..+1,048,575 bytes |
| ADRP | −1,048,576..+1,048,575 pages of 4 KiB, added to PC with low 12 bits cleared |
| Unsigned B/H/W/X/Q memory | imm12 0..4095; byte maxima 4095/8190/16380/32760/65520 |
| Pre/post/unscaled memory | imm9 −256..+255 bytes |
| Pair W/X, all modes | imm7 −64..+63, scaled by 4/8 bytes |
| Register-offset B/H/W/X/Q | UXTW, UXTX/LSL, SXTW, SXTX; shift 0 or log2(size); full-width/negative indexes, compensated base |
| LD1/ST1 | Fixed base offset 0; LD1 post increment 16 |
| ADD/SUB immediate | imm12 0..4095; optional shift 12 |
| ADD/SUB shifted / logical shifted | Shifts 0..31 (W), 0..63 (X); all accepted shift types |
| ADD/SUB extended | All 8 extension options; amounts 0..4 |
| Logical immediate | Every valid element-size class can be sampled; N, immr and imms boundary classes, excluding reserved/all-ones masks |
| MOVN/MOVZ/MOVK | imm16 0..65535; halfword 0..1 (W), 0..3 (X) |
| SBFM/UBFM | immr/imms 0..31 (W), 0..63 (X) |
| CCMP/CCMN | Immediate 0..31 or register; NZCV and condition 0..15 |
| CSEL/CSINC/CSINV/CSNEG | Condition 0..15 |
| MOVI.16B | Byte 0..255; MOVI.D.zero fixed zero |
| USHR.16B/.8H, SHL.16B/.8H, SHRN | Encoded low shift bits cover 0..7/15, producing all accepted semantic amounts |
| INS, DUP.lane, UMOV, EXT | Full accepted lane/immediate ranges (B/EXT 0..15, S 0..3, D 0..1) |
| Other register ALU / vector forms | All encoded register positions; no immediate field |

[observed] Branch and literal displacements −36..+36 bytes are excluded to
keep their destination data/stubs disjoint from the instruction and its
32-byte fall-through capture stub. The required middle displacement is +44;
both architectural endpoints remain covered. LDR literal encodes multiples
of 4, so other byte offsets are not encodable. BR/RET targets sample the mapped
region, excluding entry/capture and the fall-through stub.

[observed] Each field requires its declared minimum, middle and maximum
classes (signed fields use negative minimum, zero, positive maximum; branch
middle uses the safe +44). Registers require 0, 15, 28 and 31 wherever safe;
BR/RET use 30 instead of 31. Register-offset forms additionally require all
four option values, XZR index, base/index alias, large positive index and large negative
index (magnitude above 65,535). Conditional branch forms require both observed paths. SP writeback
forms with variable offsets require an SP result that is not 16-aligned.
Every form requires at least three PC page offsets and all four 4 KiB page
positions modulo 16 KiB, plus distinct words numbering at least one quarter
of its cases, capped by its available encoding domain (32 for MOVI.D.zero,
30 for BR/RET). `summary.txt` prints every required field class and its
presence, distinct counts, placement and applicable alias/outcome coverage.

## Memory frame and record validation

[observed] Records contain the instruction address/word, scratch base and
complete pre/post scratch snapshots, literal address and 16 literal bytes,
full pre/post states, source/seed/case/form and observed path. The checker
validates decoding, labels, lengths, alignment and disjointness. It reconstructs
instruction, literal and scratch memory, with unspecified bytes initially
zero. It executes exactly one `step` and compares all observed state. It
reports all failed cases, up to three detailed failures per form, and all
coverage gaps; no form disappears from the report.

[observed] The memory-frame check is stronger than scanning 64 KiB margins:
`Conformance.frame_checked` in [Exec.lean](../Validator/Arm64/Exec.lean) proves
that a checked model step leaves **every address outside scratch unchanged**,
including both margins, the entire code mapping and literal memory. Its
executable condition checks every byte of the store footprint against scratch;
the theorem connects that condition to the actual executable semantics, not
a duplicate interpreter. A stray store added to the model outside the declared
footprint invalidates the kernel proof. No instruction semantics changed for
this proof. Its axiom audit lists only `propext`, `Classical.choice`,
`Quot.sound`; there is no sorry, added axiom or native proof shortcut.

[observed] Replay tooling remains explicit: `--make-replay FILE` creates
`model-replay` observations; `--allow-replay FILE` permits their comparisons.
Normal mode rejects every non-hardware source. Both modes still enforce
coverage, so one record per form is insufficient. `test.py` checks full
coverage, individual state corruption, malformed input, empty/missing forms,
replay labeling, missing immediate extrema, single-outcome branches, duplicate
words, and model stores into code or beyond both 64 KiB margins.

## Review-fix evidence and limits

[confirmed] ccheever, 2026-10-24, assigned all lanes to Studio B. [inferred] The
orchestrating agent's brief told this lane to leave [RECORD.md](RECORD.md) for the orchestrator's
Studio A re-recording.

[observed] Studio B (`machine.txt`: Darwin 27, ARM64_T6050) executed seed
`0x8b31c724e509ad6f`, 256 cases/form. Per-form results and the final raw digest
are preserved in [development-summary.txt](development-summary.txt); full
artifacts are in `validator/.lake/conformance/review-fix-round1-final/`.
The final run passed 49,152/49,152 cases and all 192 field-coverage checks
at 19:23:03 UTC. The initial expanded run compared 49,152/49,152 states successfully but the
checker rejected its impossible 32-word BR/RET quota; the safe quota was
corrected to 30. This was a coverage-accounting defect, not a model mismatch.

[observed] The model defect fixed in this round is decoder rejection of
`0xf862f820`, `LDR X0,[X1,X2,SXTX #3]`: the previous decoder returns `none`.
The additive SXTX parser wrapper accepts option 111 and preserves every
previously successful result, with a kernel-checked preservation lemma.
Assembler fixtures add 36 SXTX load/store cases and remove that word from
rejections. The regression suite has 887 positive / 57 negative decoder
cases, 425 execution cases, 16,448 bitmask cases and the form-disjointness
assertion. No hardware/model execution mismatch was found in the expanded run.

[observed] Excluded evidence remains faults/exceptions, invalid/reserved
encodings, code/data permission failures, misaligned initial SP base,
X18 writes, BR/RET XZR, constrained-unpredictable overlaps, FP status/arithmetic,
other system registers and concurrency/weak memory. The harness does not
exhaust every accepted word or every combination of fields. Finite random
sampling plus required classes is not exhaustive instruction conformance.

[observed] UTC milestones from this lane's `date -u` and run output, 2026-10-24:

| Milestone | UTC |
|---|---|
| Start | 19:02:07 |
| 1 — random PC placement, hardware audit | 19:14:16 |
| 2 — full displacement endpoints / low bits, hardware audit | 19:14:16 |
| 3 — full imm12 / compensated indexes, hardware audit | 19:14:16 |
| 4 — XZR / base-index aliases, hardware audit | 19:14:16 |
| 5 — capture rotation / documented X18 exclusion | 19:14:16 |
| 6 — misaligned SP writeback / alignment probes | 19:14:16 |
| 7 — universal frame proof / axiom audit | 19:14:36 |
| 8 — field enforcement / first complete coverage pass | 19:19:12 |
| 9 — additive SXTX / fixtures / regression pass | 19:11:05 |
| 10 — form-disjointness regression pass | 19:11:05 |
| Final full run passes (large positive/negative classes separated) | 19:23:03 |
| End (final repository checks passed) | 19:24:52 |
