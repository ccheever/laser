# Through the whole scanner and the caller’s sign test

[LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)
development trial. The frozen [Ibex comparison](README.md) uses an
Arm64 scanner written by O5 and a Rust continuation. It exposes a
useful distinction. Stopping at a high byte can be correct inside the
scanner and wrong for the JSON parser.

[observed] For the four bytes `41 e9 42 22`, the
scanner returns 1. The caller rereads `e9` and takes the high-byte
branch. The parser needs a length of 3 and a false ASCII flag.
The [previous proof](blocks.md) could say nothing about this short
input. On 4,096 plain bytes it covered the first 16. This proof follows
both inputs through return and the selected caller exit. The last step
from that exit to the parser answer remains conditional.

## Evidence by boundary

| Evidence | Scope |
| --- | --- |
| [Inputs](results/build.json) and [caller windows](results/routes.json) | Two frozen VM images, the same 117 scanner words at two addresses, two 13-word caller slices per image. |
| [RunWide.result](RunWide.lean) | In the model, the fetched scanner terminates and returns the first special or high byte index, or the input length. It preserves X18 through X30, SP and all of Q8 through Q15. |
| [Passage.connect](Passage.lean) | Starts four instructions before BL. Binds target and link, invokes the scanner, retains the returned state and ordered log, and reaches the full-span exit or executes the signed byte load, two moves and sign branch. |
| [Bridge.complete](Bridge.lean) | A mathematical consumer of the observed successor and retained index recovers [Prefix.scan](Prefix.lean) if the suffix operation returns the first JSON delimiter index on the remaining slice. |
| Native checks | The unchanged [VM results](results/answers.json) and [scanner cases](results/cases.json) exercise real code on finite inputs. |

[observed] The model assumes immutable normal little-endian memory,
legal unaligned loads and a representable one-past address. The base is
X27, the total is X21, and the cursor in X24 or X23 cannot exceed the
total. The memory view begins at base plus cursor and extends to the
end. The proof covers every length allowed by these bounds. The common
benchmark still uses fewer than 2³¹ bytes. The VM must supply valid
live storage and establish the entry facts.

[observed] On a short result the caller keeps the index in X8 or X9
while X0 is reused. The first site loads W9, the second W8. Each
`TBNZ` tests bit 31 of the sign-extended byte. The proof ends at the
chosen successor and projects the index and reads. It makes no demand
on unrelated scratch values there. The high-byte case assumes a
delimiter search on `xs.drop (i+1)`. The linked Rust code forming
that slice and searching it, the downstream parser operations and
reachability from VM entry remain unchecked. The loader, extraction,
ISA interpretation and correspondence to hardware are trusted.

## What transfers

[observed] [Sweep](Sweep.lean) takes a byte predicate, state invariant,
log projection, width and two continuations. A probe must account for
the full load on a hit. On a miss it passes a stronger lower bound
on the first hit. The next width can change. A last probe can rewind
only within its overlap allowance, with at least one new byte left.
The same [advance rule](Stages.lean) handles 16- and 64-byte steps.
The 8-byte and scalar cases still have separate control proofs.

[observed] Let `n` be the span length and `i` the result. The scanner
log records addresses and values, newest first. It is a contiguous
prefix, possibly followed in execution order by one final window
overlapping at most 15 bytes and extending through the end. Its length
is at least `min(n, i+1)` and at most both `n+15` and `i+64`.
[Passage](Passage.lean) retains that witness. The caller adds exactly
one read at the returned index when `i < n`. On 17 clean bytes
the scanner reads 32 bytes. On 80 bytes with a quote at offset 16
it reads 80 and the caller reads one more. These are logical input
bytes. The envelope permits several schedules. It says nothing about
cache transactions, speculation, cycles or repeated invocations.

[observed] [Reach](Reach.lean) extends the common [graph](Route.lean)
with individual operations. Grants take a width. A paired Q load
needs both halves. The model stays in one Q register bank and refuses
legacy D slots. [Locate](Locate.lean) proves the bit reversal and
leading-zero computation for any nonzero 64-bit mask. [Ordered](Ordered.lean)
uses that result after selecting the earliest of four blocks.
The proof requires no per-input unrolling. The interpreter budget
`100*(n+1)+8` is a sufficient bound, independent of hardware cost.

[observed] The initial proof required 34 local equations in
[Segments](Segments.lean), [Quad](Quad.lean) and [ShortCode](ShortCode.lean).
Lean reduces fetched words against those equations in both layouts.
The original client rule abstracted over an execution function
with three equations. This avoided expanding the entire concrete caller
in every proof, which had exceeded Lean’s memory limit. Saved locals can use
distinct registers in X19–X28 if the caller equations still hold.
Neither K nor O needed an optimizer change. This took 1,696 new Lean
lines before [executable checks](Exercise.lean), including instruction
semantics, schedule proofs and caller composition. A new schedule
still had substantial proof and instruction-index bookkeeping.
The [K writer trial](staged/README.md) replaced the fixed dispatch
with an observable return law. Replay now uses that law and the
[internal boundary rule](internal.md) after the caller comparison.

## Replay

Run in this directory with Python 3 and Lean 4.36.0.

```sh
python3 -B schedules.py
python3 -B schedules.py "$work"
```

[observed] The first command replays the fixture. The second uses the
[build directory](README.md#reproduce) on Darwin to check image hashes
and extract the body and caller words. Both use [routes.py](routes.py)
to check the versioned records against independently stored pins.
The proof inputs carry no assumed scanner answer or saved register set.
The script checks 33 axiom reports against `propext`, `Quot.sound` and
`Classical.choice`. The 66 generated `#guard` expressions are tests.
No changed executable is generated or run.

[observed] The tests include exact raw caller traces, all alignments
on selected multi-hit inputs, 4,096-byte walks, single-hit grids,
each missing half of a pair, top-of-address-space grants, stale flags,
bad destinations, links and widths. Immediate hits at lengths 2³¹,
2³², 2⁶³ and 2⁶⁴−4098 use a memory function. Widening either `FMOV`
or `CBNZ` alone in the 8-byte path leaves the other truncation in
place. Widening both makes padding in the register cause a false hit.
The signed-load destination control distinguishes refusal at WZR
from a completed execution taking the wrong branch at W11.

[observed] Starting just after BL with result 2³²+1 tests the
difference between an X index and its low W half. The tests check the
address, value, retained index and branch with a larger, equal or
smaller length. Changing either intervening move to clobber the index
or byte breaks the caller result. Testing bit 7 in place of bit 31
agrees on sign-extended bytes. It fails on an arbitrary scratch value
of 128. Changing this bit in the first site in both generated proof
inputs also failed the `finish` equation, independently of the pin.

[observed] To measure edit cost I generated the body and both clients
for one layout with [schedules.py](schedules.py), importing Bridge
with built dependencies. I changed the first load destination to W11
in the proof input and then restored it three times per layout.
Each bad edit failed the `after` equation. Each restore passed all
ten layout-specific axiom checks. These are fresh Lean processes with
two workers and the same recursion and heartbeat limits as replay.
They exclude extraction and executable tests.

| Layout | Reject edit, seconds | Restore, seconds |
| --- | --- | --- |
| A | 2.77, 2.67, 2.75 | 2.68, 2.77, 2.61 |
| B | 2.52, 2.47, 2.72 | 2.49, 2.54, 2.54 |

[observed] Peak resident bytes across these runs ranged from
511,492,096 to 518,963,200. Other replays were active. These
measurements characterize the development setup only.

[observed] Before the internal boundary change both commands passed
with fresh dependencies, running concurrently. Live extraction took 77.13 seconds with 540,360,704
peak resident bytes. Fixture replay took 76.81 seconds with 539,869,184.
Each checked 30 axiom reports and 62 guards. The earlier block and
caller checks passed with both kinds of input, including 67,584
mask comparisons against Arm64 and a scalar oracle in the live run.
The native regression replay reproduced 13 VMs on 13 inputs and
4,731,009 scanner cases per arm, including repeated inputs. The
native runs use the existing frozen comparison and a separate probe.
They do not exercise the full mathematical length domain.

## Independent review

[observed] [Astra](../../../llp/reviews/0049-sweeps259.astra.md)
and [Neon](../../../llp/reviews/0049-sweeps259.neon.md) identified
the lost load destination. Astra also showed how an empty log
could satisfy the old exported bounds on a leading quote. The
caller now retains the footprint, has a stronger lower bound and
executes the sign test. Neon questioned the comparison’s length cap.
We removed that cap from the theorem. The first attempt at offline
replay supplied the last three caller words as constants.
[Astra](../../../llp/reviews/0049-through259.astra.md) and
[Neon](../../../llp/reviews/0049-through259.neon.md) requested a
complete fixture. Version 2 pins all 13 words and successor addresses
per site. The caller load now checks its own grant. The final reviews
by [Astra](../../../llp/reviews/0049-caller259.astra.md) and
[Neon](../../../llp/reviews/0049-caller259.neon.md) found no blocker
within this scope. The additional controls above address their
index, equivalent-bit, clobber and wraparound suggestions.

## Performance and decision

[observed] No timed implementation changed. These earlier exploratory
[paired ratios](results/placement/ratios.csv) compare O5 including
its adapter with both Rust controls. Brackets give paired 95% bootstrap
intervals. No correction for multiple comparisons.

| Workload | Shipping A | Shipping B | Tuned A | Tuned B |
| --- | --- | --- | --- | --- |
| plain15 | .946 [.932, .957] | .944 [.933, .954] | 1.012 [1.003, 1.022] | .996 [.991, 1.006] |
| plain4096 | .950 [.931, .992] | .950 [.927, .982] | .999 [.972, 1.033] | .997 [.956, 1.046] |
| latin1 | 1.012 [.992, 1.032] | 1.004 [.983, 1.025] | 1.021 [1.006, 1.031] | 1.002 [.987, 1.018] |
| repeated | 1.032 [1.022, 1.062] | 1.013 [.993, 1.042] | .744 [.715, .774] | .778 [.771, .797] |

[observed] Across 84 [processes](results/placement/timings.csv) per
arm, median peak resident bytes were 8,912,896 for both O5 and tuned
Rust, 8,929,280 shipping, 8,962,048 matched and 9,003,008 K. On
plain4096 scalar K took 3.826 and 3.930 times shipping. K over matched
scalar Rust was .992 [.980, 1.015] and 1.007 [.984, 1.071].
These results leave parity open. Latin1 layout A shows a regression
against tuned Rust. Neither layout supports attributing O5’s
plain4096 result to a better compiler or claiming a K speedup.

[inferred] **Keep** the width-aware grant, ordered trace and checked
caller handoff. **Revise** how authors supply local equations. The
next transfer test should let an author choose a different block
schedule under frozen instruction semantics and supply only local
register, read and exit facts. Require evidence for the remaining
slice at the actual Rust call before extending the application claim.
**Withdraw** the address-only observation as sufficient evidence
of consumption. Keep it as a narrower regression check. Leave
production Rust in place.
