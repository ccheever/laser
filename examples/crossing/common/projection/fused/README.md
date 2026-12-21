# Can the reader deliver a word from the acquired generation?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#register-returns).
[Direction](../choice.md#what-changes-when-k-owns-the-call-through-the-last-store) · [Earlier reader](../banks/README.md) · [Replay](trial.py)

[observed] **Yes, if the locked store represents the right grant.**
The [earlier experiment](../banks/README.md) proved what a scan returned.
A host could then pick another valid bank, read it successfully and
deliver the wrong bytes. This experiment carries the result through the
linked read, the caller’s store and the return. A change to the writer’s
table still defeats a reader that trusts that table.

## One request

[observed] A customer of P’s retained store holds an owner incarnation
and an acquisition number. It asks for word `j` of that generation. It
can still use the lease after a new publication and close. It cannot
use it after release. Success must put bytes `4*j` through `4*j+3` into
the caller’s output in order. Failure must leave memory alone. The
position is a word number. Lengths in the table are byte counts.

[observed] The fixture takes P’s lock and calls a [handwritten Arm64
bridge](bridge.s). It passes the store pointer, both halves of the name,
the position and a private destination. A [K machine procedure](read_word.lsrm)
scans for the first matching identifier, checks the pin and the byte
length, widens the index multiplication, checks the resulting slab
address and reads one word. It returns either a zero-extended u32 or
2³² in x0. This keeps the all-ones word available. The bridge tests bit
32. Only the success path writes four bytes. The caller saves its link
in x16. An intervening linker stub could change that register. Checking
the actual branch destination is essential.

[observed] This is a **development run**. K at `061ad260a` could express
the [reference](read_word.lsrk) but its machine inspector ran out of
public argument slots and lacked widening multiply-add. At `728e31906`
the author chooses thirteen input registers and one overlapping scalar
return. The command reports a private inspection, no verified runtime
binding and no permission to select the code. The trial links these
words explicitly. K approves four of seven portable check sites in Lean
and keeps three checks. None of those seven sites implies equivalence
to the machine procedure.

## What the machine proof says

[observed] [The driver](trial.py) uses the published P checker and store
from the [pinned replay](../banks/pinned.py), O2 `843bf3dd8` and the
independent Arm64 model used in the [installed trial](../installed/README.md).
It reads both symbols and all 25 plus 34 words from the final Mach-O
text section. It compares the K words with the inspection report and
checks the direct branch. Lean decodes the linked instructions again.
There is no success rule based on a symbol name or file digest alone.

| Evidence | Exact scope |
| --- | --- |
| [Continuation](../banks/RowStep.lean) and [cursor](Cursor.lean) | One first-match induction handles the older reply store and this continuation. Only the cursor, temporary and flags can change before completing the scan. |
| [Word read](AccessWord.lean) | Under the view permissions, all iterations terminate, a zero pin fails, the position fits both length and stride and the 64-bit index equals the unbounded calculation. A successful read returns the selected word. |
| [Caller](CallSite.lean) | The field loads, owner and lease arguments, width conversions, saved link, direct branch to the actual reader and exact continuation PC agree. |
| [Delivery](Delivery.lean) | The return discriminant, output bytes, stable code, unchanged exterior memory, stack pointer, return address and preserved general registers survive the call. |
| [Ownership](Owner.lean) | `Locked` starts from fields in entry memory. Its projection supplies the private register views and representation. `acquiredCopy` combines the machine path with P’s acquisition theorem through arbitrary modeled later events, including release. Only success requires output write permission. |
| [Concrete calls](Witness.lean) | A complete little-endian memory image contains both linked procedures. With high position bits set and an odd destination, word 1 delivers `0x08070605`. A foreign name returns failure with an unmapped destination. Neither example assumes the conclusions or uses an execution oracle. |

[observed] The path starts **inside** the critical section at the
bridge. It ends at the caller’s return PC. It assumes serialized
execution, valid entry registers, accessible header and views,
ordinary flat memory, correctly loaded code, word-aligned capacity
and stride, a distinct private destination, and an accurate
representation of the store. The proof covers the model’s instruction
semantics and modeled permissions. It does not prove a trace of every
read address as a separate observation. The writer must supply the
relation between each occupied row and its grant, cover every live
grant and keep the lengths and published bytes accurate. A malicious
or mistaken substitution of equal bytes would pass a byte oracle.

[observed] The C lock, C-to-bridge calling convention, creator,
publication, allocation, destruction, system scheduling and actual
CPU are outside that theorem. The fixture checks offsets, sizes and
the two-word lease layout at C compile time. It checks the byte offset
and width before routing a request and excludes malformed capacities
from the private call. The bridge alone is not a public ABI with
dynamic validation. Different widths, partial words and other lengths
use P or stay outside this experiment. No sibling worktree, code
submission or production selection changed.

## Native comparison

[observed] Both linked layouts used the same 113 Ibex3 function results
from the [pinned Rust bundle](../cells/README.md#reproduce). P checked
13 definitions and 70 source goals. Of these 64 were trivial, two were
shared and four were found by search. These are source obligations.
The independent machine and ownership proofs were written by hand.

| Input | Functions | Payload bytes | All requests | Aligned four-byte reads | All refusals |
| --- | ---: | ---: | ---: | ---: | ---: |
| mini-react-runtime | 66 | 243,712 | 61,918 | 61,588 | 660 |
| sloppy-react-dashboard | 47 | 200,512 | 50,833 | 50,598 | 470 |

[observed] On all **112,186 eligible requests per layout**, the fused
call, portable K and the [matched Rust reader](matched.rs) agreed
with P and the fixture expectation. The [harness](compare.h) checks
the destination and guard bytes, store metadata, both tables, lengths
and the complete slab around the comparisons. The other 565 requests
did not exercise this K procedure. Rust runs an independent calculation
over the same data and performs a raw copy of four initialized bytes
after checking the extent. The portable K comparison copies the
zero-initialized byte allocation into typed words. The comparison
includes neither a port of the production Rust caller nor a controlled
timing of these implementations.

[observed] We also exercised different incarnations with identical
contents, last-id exhaustion, zero readers, sparse rows, stale names,
duplicate identifiers, partial lengths, the last legal word and the
first illegal one, an index of 2³², null output, a non-word stride and
the pinned threaded cases. Bare cancellation still needs a release
after joining. A separate build with address and undefined-behavior
instrumentation on the C harness passed. These instruments do not
cover the handwritten instructions or all library code.

[observed] Two deliberate faults in the fixture each produced 113
wrong successful reads. In the previous design we substituted bank
one **after** the scan. In this design we changed the fresh lease’s
pin from two to one **before** calling the fused implementation, under
the lock, and restored it before leaving. P’s actual writer did not
produce this fault. This distinguishes an error that the new call
removes from a premise that still needs a proof. `rejectWrongPin` and
`rejectAlias` show that the premises exclude such states. They are
logical exclusions, not runtime checks.

## Linked evidence and cost

[observed] On the clean replay the bridge stayed at `0x100004f40`.
Adding 64 bytes before the same K procedure changed the linked call
displacement from 44 to 108. Both proofs read it from the actual
endpoints. No proof source changed. This checks two concrete layouts.
It establishes neither arbitrary relocation nor a loader theorem.

| K reader PC | Executable SHA-256 | Check through final store |
| --- | --- | ---: |
| `0x100004fb0` | `4d47ac6a5cb8e44c31080233e012347df706054d50f4a01ab19385b6a07d882d` | 11.566 s |
| `0x100004ff0` | `5e57a835391285b90e4bf81e7559a325de10b57b3cf03a854998d8201649dd74` | 12.494 s |

[observed] The [audit](audit.txt) includes 14 named results per
layout. The driver also rechecks 15 earlier claims. Each of the 15
new changed words and three earlier controls failed at the expected
decode site. The changes exist only as data supplied to Lean.
These rejections show sensitivity to instruction identity. A move
that preserves the low half could leave the answer unchanged.
One replay, including a fresh P bootstrap, took 149.75 seconds and
Darwin `time -l` reported 566,034,432 bytes maximum resident size.
The Arm64 modules took 20.072 seconds, O2 dependencies 6.167,
the earlier reader proofs 5.886 and the new refusal controls 58.488.
These are development costs under shared load. No production runtime,
speed gain, memory parity or independent authoring result follows.

[observed] Both code reviewers received each version independently.
[First](../../../../../llp/reviews/0049-fused279.astra.md)
[reviews](../../../../../llp/reviews/0049-fused279.neon.md)
led to the stress cases and a narrower Rust copy. The
[second](../../../../../llp/reviews/0049-fused279b.astra.md)
[round](../../../../../llp/reviews/0049-fused279b.neon.md)
led to a raw entry invariant and the corrupted pin control.
[Third](../../../../../llp/reviews/0049-fused279c.astra.md)
[round](../../../../../llp/reviews/0049-fused279c.neon.md)
prompted the displaced target and output-free refusal.
[Final](../../../../../llp/reviews/0049-fused279d.astra.md)
[reviews](../../../../../llp/reviews/0049-fused279d.neon.md)
correctly identified that their packet lacked the last two-layout
audit. The results above were obtained afterward. The witness only
reaches the return PC, which need not itself be executable. The
incarnation must be fresh even after destruction. Two stores with
the same incarnation and first acquisition number cannot distinguish
each other’s handle. The private bridge requires the stated preconditions
even if a direct caller omits the fixture’s checks.

## Decision and reproduction

[inferred] **Keep** private register control, the reusable scan
continuation and the conditional machine theorem. **Revise** the
authoring approach. The six new Lean files total 1,074 lines including
comments and witnesses. Separate the caller’s observation from a
machine contract and automate checking of argument moves, field
projections and return effects. **Withdraw** any claim that local
source checks, a correct read or testing equal bytes establishes
ownership of the generation. Keep Rust in production.

[observed] Follow the [earlier replay prerequisites](../banks/README.md#decisions-and-replay).
Use Darwin Arm64, the compiler at or after `728e31906` with its Lean
checker, P’s published local blobs, O2, the independent Arm64 model
and both Rust captures. The scripts build in a private temporary
directory and leave the sibling checkouts unchanged. Run here with
`LASER_LEAN_CHECK` pointing at the checker.

```sh
/usr/bin/time -l python3 -Bu trial.py "$LASER" "$P" "$work/bundle" "$O2" "$MODEL"
```
