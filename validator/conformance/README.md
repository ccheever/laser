# Arm64 hardware conformance

[observed] This harness compares one hardware instruction with
`Validator.Arm64.step`. Its decoder, semantics, harness, checker and resulting
record are evidence in the trusted base of
[LLP 0002.003 §3.1](../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base).
Passing a finite sample does not prove the ISA definition correct.

## Reproduce

[observed] Requirements: macOS arm64, Apple's clang and command-line tools,
pthread/libc, and the pinned Lean 4.34.1 toolchain through Lake. There are no
third-party dependencies. Paths resolve relative to the script, so the caller's
working directory does not matter.

~~~sh
/path/to/sc-isa/validator/conformance/run.sh \
  --seed 20261024 --cases-per-form 64 --output /tmp/arm64-conformance
~~~

[observed] The runner builds with `clang -O2 -Wall -Wextra -Werror`, exports
the decoder inventory to `forms.tsv`, executes the hardware harness, and runs
`lake exe conformance results.jsonl`. It prints every form's cases, passes,
failures, and the overall totals. It returns nonzero for a harness error,
invalid record, comparison failure, or form with zero cases. A hardware crash
still triggers comparison of the partial file, exposing missing coverage.

[observed] The output directory retains `results.jsonl`, `forms.tsv`,
`summary.txt`, `diffs.txt`, `harness.log`, `machine.txt`, `sources.sha256`,
`build.log`, and the executable. Machine identity includes `uname -a`,
`sysctl machdep.cpu.brand_string` (including any query error), compiler and Lean
versions, seed/count and UTC start/end times. SHA-256 entries pin the model,
checker, harness source and binary, templates and raw results.
The default output directory is `validator/.lake/conformance/`; choose a fresh
`--output` for each record because an existing destination is overwritten.

[observed] To check an existing record or test the checker:

~~~sh
cd /path/to/sc-isa/validator
lake exe conformance /tmp/arm64-conformance/results.jsonl
python3 conformance/test.py /tmp/arm64-conformance/results.jsonl
~~~

## What runs

[observed] `Decode.lean` owns the public decoder's form inventory. Every
accepted word passes through an inventory entry. Widths, operations, memory
sizes, addressing modes, scalar/vector literals and lane widths have separate
names: currently 192 forms. Conditions, register numbers, immediate fields,
shift types/amounts, extensions, bitmask fields and lane indices vary inside
those forms. `conformance --templates` exports each name, sampler family,
fixed mask, fixed bits and variable bit ranges. The C harness reads this data
rather than maintaining its own list of instruction forms. Unknown sampler
families are rejected before execution; the checker independently requires
every inventory entry to have a nonzero case count.

[inferred] This inventory replaces the old decoder dispatch to make missing
form coverage observable by construction. The private family parsers and
instruction meanings remain the phase-1 definitions. A million-word comparison
with the phase-1 decoder supplements its original assembler fixtures.

[observed] SplitMix64 drives both encoding and state generation. Free encoding
bits are sampled first, followed by family validity and safety constraints.
The state generator mixes full-width random values with zero, all ones,
single-bit values and integer boundaries. Logical immediate masks, signed
displacements, lanes, shifts and conditions vary. Memory displacements span the
safe range available in a 2,048-byte scratch window, with random base offsets.
Register-offset tests include negative offsets and randomized ignored high
bits for W extensions. Scalar source aliases and vector register aliases are
permitted wherever safe.

[observed] The generated thunk maps 64 KiB with `MAP_JIT`, disables JIT write
protection while writing, enables it again, then calls
`sys_icache_invalidate`. Entry saves the host's X19–X30 and Q8–Q15, including
the caller's frame/link registers. All modeled V0–V31, NZCV, and writable X
registers load from the state block before the tested word. Capture stores all
31 X registers, all 32 V registers, SP and NZCV before restoring the host ABI.

[observed] X18 is the untouched platform register: entry records its actual
value. X28 holds the capture-context pointer and is likewise recorded.
Instruction destinations exclude X18/X28; neither register is randomized.
X29 and X30 are fully loaded and observed, including BL's link write and RET
through a randomized target register. SP starts at an aligned scratch address.
Instructions may change SP; capture uses X28 exclusively until the original
host SP is restored. SP-based writeback cases keep SP aligned. W writes,
ZR operands/destinations and safe SP operands participate in the sample.

[observed] Branch targets occupy distinct forward/backward landing slots,
separate from the fall-through stub and the entry/capture code. Each landing
first saves X0, then uses ADR to record its own address without changing flags
or other observed registers. Thus the reported next PC comes from the path
that hardware executed. B/BL, conditional/compare/test branches, BR and RET
use these stubs. The C harness does not evaluate branch conditions to predict
a PC.

[observed] ADR/ADRP use the actual instruction address. LDR literals read
random bytes in a separate code slot. The record includes that slot's address
and its 16 bytes in addition to the instruction and scratch window.
The Lean checker reconstructs those three finite memory regions and fills all
other addresses with zero. This additional literal window is necessary to
replay the real PC-relative load.

## Record and checker

[observed] Each JSON line contains `source`, `seed`, `case` (index within a
form), `form`, `word`, `code_address`, `scratch_base`, `literal_base`,
`literal_memory`, `pre`, `pre_memory`, `post`, `post_memory`, and `path`.
States use the phase-1 JSON format: X0–X30 and V0–V31 arrays, SP, PC and NZCV,
all fixed-width hexadecimal strings, plus an empty `mem` array. Memory
windows are address-order hex byte strings; V values concatenate high and
low 64-bit halves. `post.pc` is the observed landing address.

[observed] The checker validates decoding/form labels, state sizes, memory
window lengths, PC agreement and non-overlap. It executes exactly one `step`
and compares every X/V register, SP, all four flags, next PC and every scratch
byte. It counts all failed cases, prints up to three failed cases per form
with up to twelve differences each, and continues after invalid lines.
No form may disappear from the final report.

[observed] `--seed` reproduces words and random contents for a fixed inventory
and case count. Absolute addresses vary with mapping placement/ASLR; the file
records them so replay uses the same addresses. A development test compared
384 generated cases across two processes after normalizing address relocation.

[observed] If execution is unavailable, the following exercises the complete
JSON/checker path without claiming hardware evidence:

~~~sh
# After building and exporting forms.tsv:
./harness --templates forms.tsv --seed 1 --cases-per-form 1 \
  --generate-only > generated.jsonl
lake exe conformance --make-replay generated.jsonl > replay.jsonl
lake exe conformance --allow-replay replay.jsonl
~~~

[observed] Replay records are labeled `model-replay`. Normal checking rejects
all non-hardware records. Explicit replay mode labels the report as synthetic.
`test.py` checks successful full coverage; corruption of X/V/SP/PC, each NZCV
flag and memory; all-failure counting; missing forms; malformed records;
empty input; and explicit replay acceptance versus normal-mode rejection.

## Coverage limits and development evidence

[observed] The sample excludes faults/exceptions, invalid/reserved encodings,
instruction/data permission failures, alignment faults, system registers
other than NZCV, FP arithmetic/status, concurrency/weak memory, and any
instruction the public decoder rejects. Ordinary unaligned data accesses are
sampled; SP alignment is constrained. The harness reserves X18/X28, constrains
addresses and branch targets, and avoids the decoder's constrained-
unpredictable writeback overlaps. It does not enumerate every accepted word,
register alias, branch outcome, condition or immediate value.

[confirmed] ccheever's 2026-10-24 task brief identifies the development host as
Studio B, an M5 Ultra, and assigns the recorded conformance run on another
machine to the orchestrator.

[observed] Development `uname -a` identified
`macstudio-charlie-apt101-b`, Darwin 27.0.0, ARM64_T6050. The CPU-brand query
returned `sysctl: sysctl fmt -1 1024 1: Operation not permitted`.
MAP_JIT execution succeeded. Apple clang 21.0.0 and Lean 4.34.1 built and ran
the tools. Seed 1 at 16 cases/form passed 3,072/3,072 cases; seed 20261024 at
64 cases/form passed 12,288/12,288 cases. Both covered 192/192 forms.
No Lean instruction-semantics bug was found, so there are no failing model
cases or semantic fixes to list.

[observed] The phase-1 regression suite passed 851 positive and 58 negative
decode cases, 425 execution cases, and 16,448 bitmask cases. Regenerated
assembler fixtures matched (851 supported, 49 unsupported assembled words).
The inventory audit compared 1,000,000 deterministic words against phase-1
commit f04bc352ceb02c1153aad61f8af9be526b3d7e1f, of which the old decoder
accepted 197,099; zero old/new differences occurred.
These are finite development checks, not a claim of exhaustive equivalence.

[observed] UTC milestones from command output:

| Milestone | UTC, 2026-10-24 |
|---|---|
| Start | 18:09:15 |
| Harness executes words | 18:15:51 |
| Lean checker built | 18:17:27 |
| First full run | 18:17:39 |
| All forms covered | 18:17:39 |
| All pass (first run) | 18:17:39 |
| Expanded 64-case run all pass | 18:22:29 |
| Final portable runner all pass | 18:28:36 |

[observed] [development-summary.txt](development-summary.txt) preserves the final
per-form counts and raw-file digest; its complete raw artifacts remain under
`validator/.lake/conformance/final-development/`. Every final form has multiple
distinct sampled words, and all seven conditional branch forms took both paths.

[inferred] The orchestrator should preserve the complete output directory
from its separate recorded run. The development results do not substitute
for that machine's conformance record.
