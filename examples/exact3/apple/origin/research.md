# Apple origin port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Protocol

Primary section workload is a valid boot clock reading. Measure 21 paired
batches of 500,000 identical offsets and fractional elapsed readings after
warmup. Alternate order, include a second Rust run as noise control and
require every result bit to agree before timing. Use median paired percent
change and the sixth and sixteenth order statistics as a distribution-free
interval for the median. A crossing or loss keeps shipping Rust, as does
any unresolved end-to-end cost. Report the boundary and static memory
separately. This is a baseline, with no adoption decision authorized.

## Boot

[observed] In the first [baseline](first-boot.json) K was 44.89% slower
[29.71,44.99] including the generated ABI. Both return a word, pass
two doubles and allocate nothing on valid inputs. The unmodified private
Rust function in the optimized harness has a string error branch that this
workload never takes. The K caller still needs to render that string.
The adapter risk is larger than the work saved by spelling a range test.
Reuse os_clock from engine/origin-state, keep explicit bit conversion
and defer any ABI proposal. The exact negative-zero answer and 37
failures after changing addition to subtraction are useful checks.

## Wall clock

[observed] 28 default Rust tests passed in a scratch overlay with K
boot, bracket and wall arithmetic. The bracket needs 32 bytes of mutable
state plus a host loan of eight dates instead of Rust's one best date.
The portable loop receives one completion per sample and requests retry
only for a wide span before the eighth attempt. The host retains localtime_r,
launch scope, secure source and SDK handles. Negative clock steps require
the max-with-zero behavior even when a sample is NaN. This section adds
calls on the measured boot path. The integrated comparison below includes this path.

## Product and collection

[observed] The same clock disagreement can arise at selection or after
the product binds its archive. The scratch adapter follows ao_collection
until it receives an explicit refusal or handoff. The projected case reads
before calling the registry. Engine origin supplies the bit projection,
Apple session the link checks and file-host the partition hash. A single
K state is a u32 stage. At this boundary Rust still holds the plan,
registry, closures, link function pointers and the actual store handle.
The scanner packs borrowing views into three temporary vectors, an
allocation regression relative to Rust's direct scan. Recording a stage
is cheap, but each transition crosses the ABI. The timer comparison below includes this launch path.

## Attempt and directory

[observed] The K poll has a four-byte frame. C-string publication uses
two passes and an exact-length host loan, with a private invalid UTF-8
status and no short writes. Waiting cancellation, sticky refusal and live
session transfer returned their signal context once in the host probe.
The real directory tests exercise admission with an empty store, committed
data, a rejection and an unwind. Directory itself is a stateless carrier.
Rust still owns the native store, pointer boxes, CString storage and Drop.
The transfer frame duplicates a Rust discriminant, a four-byte logical
overhead before padding. A single dispatch now crosses the ABI.

## Presentation

[observed] Queue storage now survives across calls in a generated owner.
One row carries four u64 words and six u32 words plus payload bytes.
Two arenas let allocation fail before publication. The short-loan test
preserves the front item. The native driver transfers 1,000 rows, checks
isolation of a second owner and tests destruction and reuse. The portable
helper also runs with a one-byte row budget. A late refusal saves the
first error and does not cancel the tail. The Rust adapter continues
to allocate transient Vec and String carriers on both sides of the
queue, copy event bytes and render diagnostics. That is extra traffic.
The native owner and the portable helper use the same push/pop bodies.
No timing comparison establishes a queue win.

## Integrated timing rule

Measure the unmodified timer arming and haptic wake case, including the
process, contract compilation, real directory, callbacks and cleanup.
Use nine paired batches after a warmup with alternating first runner
and a separate original control. Report the median, second and eighth
ordered paired changes and process peak RSS. Both test crates use
rustc -O with the same unoptimized Cargo dependency artifacts. The
result is an integration baseline only. Those dependencies, debug test
fixtures and host load preclude a shipping performance claim.

## Provider boundaries

[observed] The driver joins complete declarations from byte-checked
[providers](vendor) in a fixed order. It normalizes indentation in the
joined stream. The standalone build reads no Exact3 Rust source. Snapshot
006 supplies fields, number and text. Engine API supplies scroll records,
verdict tags and location formatting over the location parser. Apple
session supplies link actions, scanning and diagnostics. Origin supplies
clock bits, origin-state validates the boot range and file-host supplies
the hash segments. The origin-start archive uses store API and engine
API and runs through its own unchanged Rust carrier. The generated code
and the carrier receive no port credit.

The local stand-ins are ao_scheme for Apple session's application scheme
test, ao_native for the scene table's dense event tags 0 through 39 and
ao_dialog for the two forwarded dialog actions. Replace these projections
when those providers expose matching entry points. ao_path handles
from_utf8_lossy using base_scalar. ao_message counts and replaces embedded
NULs and adds the C terminator. ao_remaining narrows duration nanoseconds
with wrapping arithmetic. AoQueue uses two arenas in place of VecDeque.
ao_bracket retains the best span and elapsed reading. For libc the only
operation is a Unix localtime_r call. K gates the time_t conversion on
this 64-bit host and computes minutes. SystemTime and the null result
are still handled in the shim. No transcendentals occur in this slice.

[observed] The typed plan decoder, projected selection, registry pointers,
writer and service callbacks, live Collecting engine, collection door,
shown revisions, image records and real native store are still Rust.
Neither plan/collection nor engine/origin supplies a drop-in K owner of
these live objects. Calling those methods to get a decision and forwarding
it through K would add no coverage. In particular the directory vectors
compare operation selection only. Host assertions check admission,
epochs and cleanup. No independent portable store claim follows.

## Checks and misses

[observed] [Evidence](evidence.json) records 169 Rust answers and 17
additional private and boundary tests. All 186 passed optimized native,
ASan and UBSan with checks, Pilot and Node Wasm. The persistent owner
runs natively. Lean approved 456 sites in the joined library with 280
residual, 10 with 20 residual in the owner build and 202 with 83 residual
in the origin-start provider. These are separate builds with overlapping
definitions. Residual checks remain enabled.

One million deterministic native cases compared scheme handling, C text,
lossy paths, UTF-8 error positions and image source bounds. Of these,
472,406 locations were rewritten and 520,270 perturbed inputs were invalid
UTF-8. The generated stream is additional native evidence. It is not a
million three-arm tests. All 41 named faults produced failures. A separate
[kmutate sweep](mutation-sweep.tsv) refused 338 sampled changes in ten
files. It sampled up to 40 per file. It is not an exhaustive search.
Signed zero in both a span and a leeway, disabled registry settings and
the remaining count after a partial drain initially escaped. Tests now
cover them. Five path changes originally timed out. Capping scalar steps
at the byte count and covering truncated suffixes made all 40 path
mutants fail directly.

The [case trace](oracle/cases.tsv) lists 126 original runs on both stock
and mixed builds across five selections, including the measured startup
fixture and the Apple native-images flags. Every original unit test thread
completed a K call. The original symbol doctest passed five times and the
default adapter doctest once. Seven additional adapter probes reproduced
126 of the 169 observations directly. The other 43 use private product
helpers removed by the adapter and go through portable replay. A separate
native-images probe checked all valid native tags and the first invalid
one, malformed input, missing pointers and invalid and valid image
sources. Bypassing the boot binding failed the original range test.
No test launched UIKit. No reverse Cargo dependency exists at this pin.
This mixed execution cannot certify rung 3.

## Friction and design

[observed] A function-valued clock parameter fails with LSR0005 and a
direct call to an undeclared host operation with LSR0102. Numeric request
frames work for synchronous decisions. They leave thread-safe release,
context retention, typed pointer offsets and the launch scope with the
host. An attempt to retain only one dependency per Cargo name lost a
serde artifact and gave E0460. Carrying every artifact directory, the
local startup archive and Cargo's activated features fixed the build.
Appending native probes before rewriting the implementation matched two
scroll calls. The harness appends them after the rewrite and compares the
four test files and embedded directory tests against the originals.

### Draft sub-RFC for a borrowed callback

[inferred] A scoped callable suitable for a synchronous sample could
take and return ABI scalars, admit no escape to a record or owner and
reject use after the loan. Require the callback to return normally,
account for effects at the call and reject reentry with a live exclusive
loan. Compare against explicit requests for eight samples and test
escape and reentry before considering this. It would not solve the
longer lived wake or the cross-thread release. No compiler change here.
No design review was run under the lane's reviewer restriction. The
Astra 6.3, Fable and Neon seats remain open.

## Results and decision

[observed] The final [boot samples](bench.json) took median 481,042 ns
for Rust and 697,917 ns through K per 500,000 calls. Paired overhead
was 44.93% [39.87%, 46.96%]. The Rust control was 0.03%. Static archive
size grew from 960 bytes for the first slice to 42,040 for the joined
library, excluding the separate owner and startup provider. The valid
scalar path has no heap allocation by inspection.

[observed] The [timer samples](integrated.json) gave a paired change of
+9.63% [−8.87%, +32.47%]. The Rust control changed by −0.49%
[−12.38%, +52.67%]. Median peak RSS was 47,972,352 bytes for stock,
48,332,800 for mixed and 47,972,352 for the control. The 360,448-byte
difference covers the process. It does not isolate the queue. These
samples include process launch and scheduling, and do not resolve parity.

[inferred] Keep shipping Rust. The scalar path regressed and an optimized
shipping application comparison is still missing. In a separate integrated
profile, first measure batching clock requests and removing the temporary
name vectors and payload copies. Compare allocation counts and repeat the
same paired cases with equivalent optimized dependencies and the shipping
archive before any adoption decision.
