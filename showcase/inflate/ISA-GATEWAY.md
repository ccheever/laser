# Gateway zlib-ng instruction question — Draft, 2026-11-10 UTC

[observed] Audited the **accepted timing binary**, zlib-ng **2.2.5** at
`425439062b114a0f6cf625022c41d929c7e879f9`, Apple clang 21,
`-O3 -g -mcpu=native -DNDEBUG`, no LTO, runtime CPU dispatch enabled.
NEON translation units additionally have upstream's `-march=armv8-a+simd`.
The [build receipt](gateway-bench/recorded/build.json) hashes the image;
`gateway-bench/isa.py` runs `xcrun llvm-objdump --macho --disassemble
--mattr=+dotprod,+crypto --no-symbolic-operands` and checks every four-byte
instruction address before asking Lean about the actual word.

[observed] The model is the same as S0 commit
`9a0d8d9c19ade7d8c0eb1b2519c23ae192608c80`: SHA-256 matches for
Decode.lean `89fcdd89…b1c76ca5`, Types.lean `45f074eb…8485d7d`, ALU.lean
`723ce0c1…3becb960`; full hashes are in
[isa-summary.json](gateway-bench/recorded/isa-summary.json).
Lean is 4.34.1; no model files were changed. Oleans and the generated audit
program live in `_src/a0b/lean` and `build`. The larger word list required
raising the audit program's elaboration recursion limit; this changes no
instruction parser or semantics.

[observed] The library selects `inflate_fast_neon` on this aarch64 host:
`arch/arm/arm_features.c:106–114` makes NEON always available on aarch64;
`functable.c:169–177` installs that loop. A separate two-second
`/usr/bin/sample` of a process this lane started confirms it: **1,375 of
1,517 process samples** end in `inflate_fast_neon`, 90.6%.
This replay uses parity-ready3m, checksum disabled, and includes the harness's
untimed output comparisons. No Adler function appears in the capture.
[Raw capture](gateway-bench/recorded/native-profile.txt),
[PID/load receipt](gateway-bench/recorded/profile-receipt.json).
It is one sampled replay, not an all-cell cycle attribution or a retired-instruction count.

| [observed] Selected function | Sites | Supported distinct forms | Unsupported sites |
|---|---:|---:|---:|
| `inflate_fast_neon` | 1,379 | 71 | 46 |
| `chunkmemset_safe_neon` | 124 | 39 | 3 |
| `zng_inflate_table` | 504 | 52 | 7 |
| `zng_inflate` | 2,010 | 73 | 15 |
| `updatewindow` | 147 | 28 | 8 |
| `chunkcopy_safe` | 62 | 30 | 0 |
| `zng_fixedtables` | 10 | 6 | 0 |
| `chunksize_neon` | 2 | 2 | 0 |
| Total | **4,238** | **100 across functions** | **79** |

[observed] Complete supported forms and per-function counts:
[isa-forms.md](gateway-bench/recorded/isa-forms.md).
Five `isa-words-*.jsonl` files retain every address, word, operands, function
and decoder result, split only to respect the 1,500-line limit.

| [observed] Unsupported class | Sites | Where |
|---|---:|---|
| `LDP Q,Q` / `STP Q,Q`, offset and post-index | 25 (8 loads, 17 stores) | Fast match copies: 16; outer inflate table fill: 8; table builder zero fill: 1. |
| `LDUR Q` / `STUR Q`, signed stack offsets | 15 (5 loads, 10 stores) | Fast-loop vector temporary spills/reloads at `[x29,#-0x70]`. |
| `LD1R {V.8H}` / `{V.4S}` / `{V.2D}` | 18 (6 each) | Small-distance repeated-pattern construction: fast loop 15, safe match helper 3. |
| `LDURH W,[X,#negative]` | 5 | Table-building length reads. |
| `DUP V.8H,W` | 1 | Outer inflate repeated 16-bit table entry. |
| `MOVI V.2D,#0` | 1 | Table scratch initialization. |
| `BLR X8/X9/X10` | 14 | Six outer-inflate and eight window-helper indirect dispatches, including checksum branches. |

[observed] This inventory covers **whole selected functions**, including
unexecuted checksum branches. It does not imply that all 79 sites execute
with `inflateValidate(0)`. No Adler implementation is included in the audit.
The primary arm disables checksum accumulation and validation; its header
parse and window updates remain. The extra `zlib-ng-adler` arm shows the
cost of ordinary checksum accumulation even though no trailer is checked:
about **3–26% more cell time** here. It is not the primary denominator.

[observed] The hot loop's scalar refill, Huffman lookup, shifts, branches,
literal output and overlap checks use supported forms. Unlike the original
libdeflate audit, these functions contain no unsupported UDIV, UDOT, ADDV.4S
or vector Adler accumulation. The selected code's missing computational
SIMD forms concern broadcasting/copy patterns, rather than checksum sums.

[inferred] Plausible substitutions, **not implemented or timed**:

- Q pairs become two supported single-Q accesses. Unscaled Q/H accesses use
  a pre-adjusted address and an unsigned-offset access; better allocation
  could also avoid a temporary spill, but no such allocation is measured.
- An 8/16/32/64-bit repeating pattern can be made with scalar loads,
  shifts/ORs or scalar multiplication and repeated GP stores. The model's
  byte-vector broadcast is not the same form as 16/32/64-bit LD1R.
- MOVI.2D zero becomes the supported MOVI.16B zero. Wider table broadcast can
  use scalar pattern construction/stores. A specialized word routine can
  call a fixed helper with direct BL or inline it, removing runtime BLR dispatch.

[inferred] **A model-restricted message loop staying within 1.10× of this
zlib-ng is plausible enough to prototype, not established.** The serial
bit/Huffman dependency chain is already expressible and the checksum blocker
from S0 is absent. Extra loads/stores/instructions in copying and table
setup can still exceed 10%, especially tiny control/dispatch cells and highly
repetitive dictionary cells. Static site counts and a sampled profile do not
bound that penalty. No restricted loop or proof-speed estimate was measured.

[inferred] Keep the model unchanged for the prototype. Every candidate
instruction and necessary helper/copy/window update must decode under this
pin; replace libc copies and dynamic dispatch inside the eventual theorem
rather than treating them as covered. Caller allocation and OS/FFI execution
can be outside a C-ABI kernel claim, but their measured cost is necessary for
any product speed claim. Stop the prototype if the every-cell timing bar or
the existing model cannot be met. Ordinary native integration could still
capture most of the observed JavaScript gap even if that proof gate fails.
