# Arm64 showcase semantics

[observed] This is the phase-1 trusted ISA definition for
[LLP 0002.003 §3.1](../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base).
It is an executable model, not a proved implementation of the Arm ARM.
The [hardware harness](../../conformance/README.md) supplies development
evidence; these phase-1 tests alone do not supply a hardware record.

[observed] [`Types.lean`](Types.lean) defines `State` with X0–X30, SP, PC,
NZCV, V0–V31, and `Validator.Mem`. Register indices are five-bit vectors;
the integer register file has exactly 31 entries. Reads of register 31 select
SP or zero according to the instruction field; W writes zero-extend into X.
[`Decode.lean`](Decode.lean) implements `decode : BitVec 32 → Option Instr`
with an explicit form inventory that also generates the hardware templates.
The inventory dispatches to ordered, mask-based family decoders. Its helper tables and structured
constructors permit additions without changing existing instruction meanings.

[observed] [`ALU.lean`](ALU.lean), [`Memory.lean`](Memory.lean),
[`Neon.lean`](Neon.lean), and [`Exec.lean`](Exec.lean) implement the requested
integer, branch, scalar/Q memory, and byte/halfword NEON subset. ALU data
uses bit-vector arithmetic, including carry/overflow and DecodeBitMasks;
natural numbers describe encoded fields, widths, lane indices and shifts.
`exec` is total, `step` fetches four little-endian bytes from memory at PC,
and `run n` executes exactly n instructions, returning `none` if any fetch
is undecodable. There is no special halt instruction or return sentinel.

[inferred] The entry contract must justify every memory access. The model
assumes total, normal, little-endian byte-addressed memory and permits
unaligned loads, stores, instruction fetches, and SP values. Addresses wrap
modulo 2^64. It omits exceptions, access permissions, page translation, device
memory, weak-memory/concurrent behavior, alignment faults, system registers,
other endianness, and all unlisted instructions. It models floating-register
bit transfers only, with no floating-point arithmetic or status registers.

[inferred] The Lower images' hardware trusted base includes **unaligned
Normal-memory data accesses do not fault at EL0 (macOS, Linux)**. In particular,
16-byte loads at `src+p+1` have no alignment premise in this total-memory model.
[observed] The [conformance record](../../conformance/RECORD.md#per-form-results-and-coverage)
includes `ldr.q.literal`, `ldr.q.register`, `ldr.q.unsigned`, and `ld1.base`
(256/256 passes each), with unaligned ordinary data and literal cases described
in the [placement notes](../../conformance/README.md#placement-capture-and-memory)
and [ranges](../../conformance/README.md#ranges-and-mandatory-classes).
That record supplies finite macOS evidence; Linux remains a deployment
assumption. Misaligned SP used as a base is excluded and faults in the recorded
probe; neither Lower image uses SP as a base (`../Lower/MachineFacts.lean`,
`../Lower/Variant/StepMachine.lean`).

[observed] [`Decode.lean`](Decode.lean) rejects reserved fields and
constrained-unpredictable scalar/pair writeback overlaps and duplicate pair
load destinations. Unsupported neighboring instructions also return `none`.
Only the requested unscaled LDURB, LDUR W/X and STUR W/X forms are admitted;
LDURH, STURB and unscaled Q forms are outside this subset. LD1 single-register
16B base/immediate-post and ST1 base normalize to Q memory constructors;
FMOV and UMOV normalize to bit-transfer constructors. ST1 post-index,
register-post LD1, and multi-register structures are excluded. Register-offset
loads/stores accept UXTW, UXTX/LSL, SXTW and SXTX (options 010/011/110/111);
the additive SXTX wrapper preserves all previously successful parses. Hand-built
`Instr` values are not checked for encoding validity; instruction-stream
claims must go through `decode`.

[observed] [`Json.lean`](Json.lean) supplies `State.toJson`/`State.fromJson`:
`x` and `v` are ordered arrays of fixed-width `0x` hex strings; `sp`, `pc`,
and `nzcv` are hex strings. `mem` is an array of `{addr, byte}` objects.
Serialization requires an explicit finite address list; parsing fills other
bytes with zero and applies duplicate entries in order, last entry winning.
Use `Lean.Json.compress`/`Lean.Json.parse` for JSON lines.

[observed] Run from `validator/`:

```sh
python3 Validator/Arm64/fixtures.py --check
lake build
lake exe arm64-tests
```

[observed] [`fixtures.py`](fixtures.py) assembles 887 supported and 48
unsupported cases with `clang -c -target arm64-apple-macos`, reads encoded
words with `otool -t`, and rejects unresolved relocations. Expected `Instr`
terms are specified independently of the decoder in the generator.
[`Tests.lean`](Tests.lean) also checks pairwise form-mask disjointness, nine raw reserved/overlap words,
425 hand-calculated execution cases and 16,448 independently constructed
bitmask cases. [`ProofTests.lean`](ProofTests.lean) checks four symbolic
`simp`/`bv_decide` examples, a kernel-evaluated decode, and `#eval` execution.
The project uses only the pinned Lean 4.34.1 distribution, including its
bundled Std tactics; no Lake dependencies or reference-model imports are added.
