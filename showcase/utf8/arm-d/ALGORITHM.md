# Arm d: exact functional algorithm

[inferred] This is the specification of the prototype in `validate.s`, for
the next lane's functional model and word proof. It is not a correctness
theorem. The entry contract is [CONTRACT.md](../CONTRACT.md), and the intended
proof boundary is [LLP 0002.003 §3.1](../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base).

[observed] The algorithm is a port of the vendored simdutf 9.3.2 Arm64
`utf8_lookup4_algorithm.h`, embedded in
[`simdutf.cpp`](../vendor/simdutf/simdutf.cpp): `check_special_cases` at
line 19838, `check_multibyte_lengths` at 19928, `is_incomplete` at 19944,
`utf8_checker` at 20011, and `generic_validate_utf8` at 20163. The Arm64
`must_be_2_3_continuation` is at 15694. These locations refer to this pinned
vendor file, not other architectures' copies in that file.

## Values and tables

[observed] A vector is sixteen unsigned bytes in increasing address order:
lane 0 is the least significant byte of the corresponding 128-bit value.
All bitwise operations below are per byte; comparisons produce 255 or 0.
The following decimal arrays are the literal pool's exact contents:

```text
H1 = [2,2,2,2,2,2,2,2,128,128,128,128,33,1,21,73]
L1 = [231,163,131,131,139,203,203,203,203,203,203,203,203,219,203,203]
H2 = [1,1,1,1,1,1,1,1,230,174,186,186,1,1,1,1]
MAX = [255,255,255,255,255,255,255,255,255,255,255,255,255,239,223,191]
NIBBLE = replicate(16, 15)
E0 = replicate(16, 224)
F0 = replicate(16, 240)
HIGH_BIT = replicate(16, 128)
INDEX0 = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]
INDEX1 = [16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31]
INDEX2 = [32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47]
INDEX3 = [48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63]
```

[observed] H1, L1 and H2 are simdutf's three lookup tables. Their error
bits are 1 = too short, 2 = too long, 4 = overlong three-byte sequence,
8 = above Unicode maximum, 16 = surrogate, 32 = overlong two-byte sequence,
64 = overlong four-byte sequence / too-large lead followed by 0x80..0x8f,
and 128 = two consecutive continuation bytes. Source: `check_special_cases`.
Bit 128 is canceled by the expected third/fourth-continuation calculation
below; the other bits describe errors directly.

## The sixteen-byte operation

[observed] `check(I, P)` takes a current vector I and the immediately
preceding vector P in the logical stream being checked. For lane `j`:

```text
prev1[j] = if j < 1 then P[15+j] else I[j-1]
prev2[j] = if j < 2 then P[14+j] else I[j-2]
prev3[j] = if j < 3 then P[13+j] else I[j-3]

special[j] = H1[prev1[j] >> 4]
           & L1[prev1[j] & 15]
           & H2[I[j] >> 4]
third[j] = if prev2[j] >= 224 then 255 else 0
fourth[j] = if prev3[j] >= 240 then 255 else 0
expected[j] = (third[j] XOR fourth[j]) & 128
error[j] = special[j] XOR expected[j]
ERR[j] = ERR[j] OR error[j]
```

[observed] EXT offsets 15, 14 and 13 construct those previous-byte vectors.
Every lookup index is 0..15. The comparisons are CMHS against E0 and F0;
they are unsigned. The operation changes ERR only as an abstract state
operation; its physical temporaries are v4–v7 and v27. I and P are preserved.

## Entry and full blocks

[observed] Entry is x0 = src, x1 = n. Let `Q = n / 64`, `R = n % 64`,
`end = src + 64*Q`, and `p = src`. The words calculate the rounded length
with an AND mask, compute end in x3, and retain R in x1. This requires the
usual readable-buffer premise that the source range does not wrap addresses.
Initialize all lanes of PREV, ERR, and INC to zero. In particular the first
three logical predecessor bytes are zero; no negative-offset source read occurs.

[observed] While `p < end`, load the four vectors at `p + 0,16,32,48`, named
I0..I3. Let `U = I0 OR I1 OR I2 OR I3` and `a = max(U[0..15])`.
UMAXV writes that unsigned maximum into the low byte and zeroes the rest of
its vector destination; the scalar transfer reads the low 32 bits.

- If bit 7 of a is zero, all 64 bytes are ASCII. Set `ERR = ERR OR INC`.
  Leave PREV and INC unchanged, exactly as simdutf does on its ASCII path.
- Otherwise run `check(I0, PREV)`, `check(I1, I0)`, `check(I2, I1)`,
  `check(I3, I2)`, in that order. Then set `INC[j] = 255` if
  `I3[j] > MAX[j]`, else 0; set `PREV = I3`.

[observed] In both branches, advance p by 64. No error reduction or early
return occurs inside this loop. INC represents a potentially unfinished
sequence in the most recent non-ASCII block. PREV can remain stale across
ASCII blocks; it is not necessarily the last sixteen physical source bytes.
Any pending incompleteness is accumulated into ERR on the ASCII branch.

## Masked tail and return

[observed] At loop exit p = src + 64*Q and x1 = R, with `0 <= R < 64`.
Always load the four vectors at `p + 0,16,32,48`, including when R = 0.
Before any lookup or UTF-8 comparison, replace lane j in vector Ik with:

```text
Ik[j] = if 16*k + j < R then loaded_Ik[j] else 0
```

[observed] DUP broadcasts R, CMHI against INDEX0..INDEX3 creates the four
masks, and AND applies them. Consequently arbitrary padding never enters
the lookup, ASCII test, predecessor state, or error result. Source loads
end at `p+64 <= src+n+64`; no load starts before src. Literal and instruction
fetches additionally read the immutable image itself.

[observed] Run the same four `check` operations as a non-ASCII full block,
using the saved PREV for I0. There is no ASCII branch for the tail. Compute
`INC[j] = (I3[j] > MAX[j] ? 255 : 0)` and OR it into ERR. Finally return
`max(ERR[0..15]) == 0`, as a zero-extended w0 boolean. There is one RET,
no early return, and no store, stack access, call, or allocation. Empty
input follows this same path and returns true.

## Differences from simdutf for the proof lane

[observed] The three tables, previous-byte shifts, special-case expression,
XOR continuation expression, non-ASCII carry and INC comparison are unchanged.
The Arm64 vendor implementation already uses CMHI for `is_incomplete`;
UQSUB is not needed. The source compiler expresses `>=224` as `>223` and
`>=240` as `>239` in its output; these words use CMHS with 224 and 240.

[observed] The reader and tail differ. Simdutf leaves a final block of
1..64 bytes (or zero for empty input), copies it to stack storage, and pads
with ASCII spaces. These words consume every complete 64-byte block in
the loop and mask a final 0..63-byte block to ASCII zero. For a length
divisible by 64 they therefore check one extra synthetic zero block. Also,
simdutf may skip the tail through its ASCII branch; these words always run
the four lookup operations on it. Both zero and space have ASCII lookup
behavior. [inferred] The correctness connection must account for this
reader transformation and ASCII-tail expansion; it must not assume equality
of internal final PREV/INC states with simdutf. The needed result is equality
of the returned boolean for the logical input, independent of padding.

[observed] The mechanical choices of loop bound, physical register assignment,
literal loads, and reduction-result transfer do not change the byte algorithm.
The function itself honors Apple Arm64's preserved registers, so no ABI stub
is required. Register and fragment coverage are recorded in `NOTES.md`.
