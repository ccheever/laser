# Which bank did the caller acquire?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts) and the [choice of a host](../choice.md).
This is an integration experiment on Darwin Arm64. Rust remains in production.

[observed] P's December 20 reader can reject a bad address while
accepting a wrong bank that happens to be in bounds. See the coordinating
LLP 0057.000, “What connects a lease to its bytes?” (working Git blob
`8b99ee1c`) and P's LLP 0062, “Which generation did the reader acquire?”
(`ab448f3d`). The [previous K integration](../handoff/README.md)
began with the host's choice of a region. Here the question is whether
two linked procedures can recover the actual bank from the occupied
rows of P's reader table after another publication.

## What the author controls

[observed] The [portable K function](locate.lsrk) returns zero on a
missing or foreign name and the first matching row plus one otherwise.
The author chose a [16-instruction loop](locate.lsrm) and reused
[the 13-instruction reader](../retained/indexed.lsrm). The scan uses
`x0` for a base, `w1` for its count, `x2` for the store incarnation,
`x3` for the presented owner, `x4` for the full acquisition number
and `x5` for a private reply. It advances `w8`, compares `x9`, and
uses unsigned back edges. Both procedures return zero status even
when they write a refusal value.

[observed] This exposed a **frozen compiler failure**. The previous
K tool built the portable scan with 2/2 Lean checks approved. Its
machine inspector refused `Slice[u64]`. Splitting each ID across two
32-bit elements would have changed P's representation. The
[inspector](../../../../../crates/laser-pilot/src/region/entry/inspect/flow.rs)
now tracks width and mutability separately. It admits 8- and 16-byte
transfers from immutable 64-bit views. A pair of 4-byte reads still
fails. The report sums both lanes of a pair. Transfer width alone allows
an unaligned or straddling address. Each exact offset and bound remains
a separate obligation. Portable quotation, ordinary build selection
and the proof policy are unchanged.

[observed] The [regressions](tests.rs) exercise counts with unspecified
upper bits, slot 7 and overflow, mixed views, placements, scalar,
paired and SIMD loads, publication, and invalid stores. A review also
exposed flag-setting arithmetic on a view. We reject it for every
view width. Explicit low alignment tests may steer a branch. Their flags
cannot supply ordinary data to a select or conditional compare, including
after a join. An independent comparison replaces those flags. This
policy permits control dependencies. It makes no general claim about
which inputs can influence outputs.

## What the proof covers

[observed] [The driver](replay.py) extracts both word lists from the
same executable used for the tests. It cross-checks the K link query
against the symbol table, section, addresses, alignment, offsets and
raw words. Lean reduces the independent Arm64 decoder on those words.
It checks 15 named results using at most propositional extensionality,
classical choice and the quotient rule. Three additional checks change
only the proof inputs. A different base register on either load and an
inverted loop condition each fail at the corresponding decode.

| Layer | What changes | What the customer gets |
| --- | --- | --- |
| [First match](FindRow.lean) | Predicate and table length | Earliest matching position or exclusion of every candidate |
| [K scan](RowStep.lean) | A loop with an arbitrary 32-bit input count, unspecified upper half and full-width names | O2's induction rule checks progress, all exits, register state, memory reads and one exact reply store |
| [Caller](BankCall.lean) | An arbitrary later history and private memory changes between calls | P's acquisition still names the original bank until released. The two linked procedures deliver its one-based number. A released name returns zero from the scan. |

[observed] `Table` relates occupied ID and pin cells to P's abstract
lease map in both directions. `uniquePin` rules out conflicting
pins for one live name. It permits identical duplicate rows. The
store must maintain uniqueness so release cannot leave another live
copy. `prepare` constructs arguments from the actual reply in memory
and the ID at that row. `Frame` allows writes to private scratch and
other cells while preserving executable bytes, permissions and both
tables. `refuseOverlap` excludes a reply covering the final byte of any
ID or pin. `Separate` requires disjointness over every byte. `acquiredPin`
combines P's retained bytes theorem with the linked register and
memory results. Two banks holding the same bytes are distinguishable.

[observed] **The proof stops at the pin.** There are two instruction
paths separated by a host obligation. No theorem follows the compiled
C instructions between calls. `ValidName` compares two registers. The host still supplies the correct
incarnation, initialized arrays, current representation, lock, live
allocations, argument construction, ABI, loaded image and scratch
separation. `Protected` covers only the ID and pin tables. It does
not cover lengths, the payload, customer memory or live caller state.
The proof of first match uses a handwritten mathematical
specification. K's portable safety checks do not establish a refinement
from its source to that specification. The checker does not derive the
table invariant from P's generated writer. The C length and payload
calls pass the same ID twice. They rely on the established lock and row
for authorization. Their arguments, address calculation and publication
to the customer are covered by tests.

## Executable comparison

[observed] [The host](host.c) builds against P's actual store. It
publishes a Rust result page, obtains two leases, publishes a new
seven-byte value, releases one lease and reuses its row. It tests a
refusal with both banks pinned and rereads every old word after
closing the store. The four-byte aligned path calls K while holding
the same lock through the caller's final write. It checks the
length before evaluating the offset. Other sizes and unaligned
requests use P's original copy. Every refusal leaves the customer's
guard bytes intact. Every variant is checked against an independent
expected result and the original P copy. The test compares logical
store state including slab slack before and after each variant.

| Rust Ibex3 pages | Functions | Bytes | Requests | Aligned path | Refused | Wrong answers seen by oracle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| mini-react-runtime | 66 | 243,712 | 61,918 | 61,588 | 660 | 66 |
| sloppy-react-dashboard | 47 | 200,512 | 50,833 | 50,598 | 470 | 47 |

[observed] Each request runs P's copy and the hybrid with three
lookup choices, machine K, portable K and a [matched Rust scan](matched.rs).
These are 112,751 requests, including 565 fallback requests.
The 111,056 old payload words dominate this mix. The host deliberately substitutes bank one **after** the proved
pin. All 113 substitutions pass the remaining checks, return success
and produce incorrect bytes. Only the independent comparison detects
that error. An equal payload would hide it. The test separately compares bank identity with
equal contents, checks the last representable acquisition, stale
copies, high-half differences and equal numeric IDs in two live
stores. These controls are outside the table. The dataset comparison uses two readers
and two banks under a serial schedule. The corpus is archived
liveness output. This run does not execute the compiler's liveness
solver or measure an application's speed.

[observed] A sparse seven-reader, three-bank test compares the
actual pins across all scanners with identical payloads. A dummy
procedure returning success without writing fails the direct scan
oracle. A separate run includes P's pinned `threads.c` with the copy
entry redirected to the hybrid. Each split half also checks the
whole word against the original copy. The test pauses a borrowed
reader across two replacements and close. Success, refusal and
deferred cancellation drained with the scoped handler. The unscoped
worker required release after joining. This exercises specific
schedules. It gives no general concurrency proof.

## Decisions and replay

[inferred] **Keep** the general inspection extension and the reusable
first-match and frame obligations. **Revise** the interface between
the source checker and the machine proof. Let the customer request
“the bank for this live name, without changing these cells” and
let two implementations meet it, including a fused lookup with no
intermediate ABI. **Withdraw** any inference that an in-range
bank, equality of returned bytes or an unchanged source proof
suffices to authorize the read. A hand-written proof of this size
for each small procedure would be too costly.

[observed] On the first full replay of the final harness P checked 13 definitions and
70 source goals, with 64 trivial, two shared and four found by search.
The 16 and 13 linked words were at `0x100004100` and `0x100004140`.
The executable SHA-256 was
`ca6d72865ebd05eeef39350f1faf3b124597643c28d7b8427e8da578e7e68507`.
The private rebuild and test took 52.88 seconds including P's
bootstrap. Darwin `time -l` reported 547,078,144 bytes maximum
resident size. Rebuilding the 20 independent Arm64 modules took
16.385 seconds and the base O2 modules 4.767 seconds. Reader and
acquisition proofs took 5.254 seconds with those dependencies built.
A later LLP 0062 update (`418be0fa`) changed two P inputs.
We repeated the clean replay with the new [pins](pinned.py).
The earlier `bootstrap.py` and `carried.rs` were respectively
`ca1b0a458b9e328161e54c577e89a29040b34fad` and
`619146a16dbcfd9ee8fe348658c74891de511d52`. Both builds
produced the same image, proof decisions, 15 audited results,
three negative decodes and native counts. The repeat took 67.29
seconds with 547,078,144 bytes maximum resident size. This pair
cannot isolate the effect of the update on build cost. The store state copies are test
instrumentation. Time and peak bytes for the application, production
Rust parity and the benefit of a fused implementation remain open.

[observed] The independent inspector reviews from [Astra](../../../../../llp/reviews/0049-double278.astra.md)
and [Neon](../../../../../llp/reviews/0049-double278.neon.md)
led to the address comparison fix and wider transfer tests. Their
[second](../../../../../llp/reviews/0049-double278b.astra.md)
[round](../../../../../llp/reviews/0049-double278b.neon.md) exposed
the alignment flag issue. The [third](../../../../../llp/reviews/0049-double278c.astra.md)
[round](../../../../../llp/reviews/0049-double278c.neon.md)
prompted the join test, all four root kinds and separate rules
for quotation and publication.

[observed] [Astra](../../../../../llp/reviews/0049-banks278.astra.md)
and [Neon](../../../../../llp/reviews/0049-banks278.neon.md) challenged
the initial equality of all memory across a real host call, the Rust
empty-slice case and the lack of a call witness. We introduced the
frame, constructed the arguments, skipped the Rust slice construction
when empty and compared the entire store. The [follow-up](../../../../../llp/reviews/0049-banks278b.astra.md)
[reviews](../../../../../llp/reviews/0049-banks278b.neon.md)
led to the sparse table, overlap control, threaded replay, separate
reply sentinels, missing-store test and final cold rerun. The two
scratch locations can coincide if the first value is consumed in time.
We leave the concrete host, full lifecycle and performance open.

[observed] Follow the [fixture instructions](../cells/README.md#reproduce)
through creation of the Rust bundle. Use the K compiler built from this
revision, its Lean checker, Lean 4.36.0, Rust 1.99.1, Apple Clang,
`nm` and `otool`. Use the P, O2 and independent Arm64 repositories
as local inputs. [Pinned inputs](pinned.py) require the published
December 20 P staging blobs in the local object store. A fresh Git
clone may lack them. Only committed objects and those specific blobs
are copied into the temporary build. Nothing is installed in a sibling.
Run here with `LASER_LEAN_CHECK` set to the checker executable.

```sh
/usr/bin/time -l python3 -Bu replay.py "$LASER" "$P" "$work/bundle" "$O2" "$MODEL"
```
