# Frozen pick experiment

## Shared base and complementary Gray-code offsets

[Inferred from trial.lsrm and pick.lsrk] Let `p = value & 1`,
`q = (value >> 1) & 1` and `g = p XOR q`. The register shift and two
XORs run before masking. Their low bits give `q` in w4, `g` in w5
and `g XOR 1` in w6 after the ANDs. Writes to w5 and w6 clear the
high halves. A single ADR supplies `E = address(even)`. Two ADDs
construct `E + 8*g` in x7 and `E + 8*(g XOR 1)` in x3. CSEL chooses
x7 when q is zero and x3 otherwise, giving `E + 8*p`. The two-word
even block places odd exactly eight bytes later. Each block supplies
its own constant to the common store through x1. Status is zero.
There are no stack accesses.

The only change in wrong.lsrm is EQ to NE at CSEL. The computed
address becomes `E + 8*(p XOR 1)`. The following table is derived
by hand. High bits cannot affect the three masked bits.

| value mod 4 | q | g | chosen register in trial | trial result | wrong result |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | 0 | x7 | 0 | 1 |
| 1 | 0 | 1 | x7 | 1 | 0 |
| 2 | 1 | 1 | x3 | 0 | 1 |
| 3 | 1 | 0 | x3 | 1 | 0 |

## Attempts in order

[Observed in frozen entry queries] I used the supplied examples and
the two query modes below. Each candidate occupied trial.lsrm during
inspection, including the control before I moved it to wrong.lsrm.

1. Tried blending two label addresses as `E XOR ((E XOR O) AND -p)`.
   `sub x2, xzr, x2` gave unsupported word `0xcb0203e2`. Using a
   register initialized to zero passed that point. The XOR of the
   two addresses gave `expected data in x3`.
2. Tried the midpoint `E+4` with CSNEG selecting +4 for odd and -4
   for even. ADD reported `unresolved dispatch index`.
3. Tried `O + (clz32(value << 31) >> 2)` with even after odd.
   Immediate LSL gave unsupported word `0x53010002`. Register shifts
   reached ADD, which reported `unresolved dispatch index`.
4. Tried `O - 248 + 8*clz32(p)` with the same block order. The count
   is 31 or 32. ADD again reported `unresolved dispatch index`.
5. The direct control `E + 8*p` passed inspection in 11 words.
6. Reusing one masked register twice as `E + 4*p + 4*p` gave
   `dispatch reaches words [6, 7, 8], differs from declared targets`.
   [Inferred] Word 7 requires two different values of the same bit.
   The generated proof input's sums function combines step ranges
   independently. This explains why the intermediate target appears.
7. The shared-base design above passed in 19 words. Both alternatives
   can independently reach both targets. Reversing the choice passed
   the same inspection.

## Evidence and limits

```sh
PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin:$PATH ./laser query entry pick.lsrk trial.lsrm --json
PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin:$PATH ./laser query entry pick.lsrk trial.lsrm --proof-input
```

[Observed] Both JSON reports give word 12 edges [13, 15]. Both
proof inputs describe jump12 with ADR 7, ADD 8 or 9 from masks 5
or 6, and opposite arms of choice 11. Only word 11 differs
(2592276707 in the trial, 2592280803 in the control).

| File | dispatch_conditional_blake3 |
| --- | --- |
| trial.lsrm | `2f6d8bdd8da4a2836c058899615e98030b46d6ba8de378be3aa3350343819dda` |
| wrong.lsrm | `80386b5804f12ac0a6b3e7876a53b7559928a2109740b2395fbe1198a6d8ead5` |

[Observed] Both report proved, selectable and runtime_binding_verified
as false. Access bounds, termination and equivalence remain pending.
The queries trust llvm-mc, register flow, input ranges and label layout.
I inspected the emitted proof input only. I did not independently replay
it, run the candidate, benchmark it or change the compiler.

[Inferred] Keep this pair as an authoring example for distinguishing
destination coverage from result equivalence. The shared ADR feeds two
separately computed addresses and CSEL consumes both. The extra eight
words over the direct control and the layout dependency make this a poor
optimization candidate. A diagnostic naming the unresolved index's
producer would have made attempts 2 through 4 easier to interpret.
