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
workload never takes. The current adapter requests that string from ao_diagnostic.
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
K now reads the seven live flags into the shared AppleRegistry type.
A single edit updates the four writable switches and requests callback
installation. K folds plan loans into two bits, then decides whether to
request account classification. Resuming uses the reply without rescanning.
The adapter previously packed three vectors. It now uses a 256-byte
array of node kinds, a single u32 end and direct loans of validated plan
names. This removes three growing buffers and the u32 limit on their
aggregate length. It adds a call per name and one per 256 nodes. The
timer comparison below includes this launch path.

## Attempt and directory

[observed] The K poll has a four-byte frame. C-string publication uses
two passes per UTF-8 window and an exact-length host loan, with a private invalid UTF-8
status and no short writes. Waiting cancellation, sticky refusal and live
session transfer returned their signal context once in the host probe.
The real directory tests exercise admission with an empty store, committed
data, a rejection and an unwind. Directory itself is a stateless carrier.
Rust still owns the native store, pointer boxes, CString storage and Drop.
The transfer frame duplicates a Rust discriminant, a four-byte logical
overhead before padding. A single dispatch now crosses the ABI.

## Presentation

[observed] Queue storage now survives across calls in a generated owner.
The same owner holds eight bytes of clock calibration. One row carries four u64 words and six u32 words plus payload bytes.
Two arenas let allocation fail before publication. The short-loan test
preserves the front item. The native driver transfers 1,000 rows, checks
isolation of a second owner and tests destruction and reuse. The portable
helper also runs with a one-byte row budget. A late refusal saves the
first error and does not cancel the tail. The Rust adapter continues
to allocate transient Vec and String carriers on both sides of the
queue and copy event bytes. K now renders every verdict and the Debug
form of a location refusal. The escape lookup comes from store/collection-api
and the generated driver compares each scalar with Rust in two positions.
Clock and first-error saves are offsets into a third K arena. This avoids
a copy on each save. Publication still allocates a Rust buffer and copies
the bytes. Test-only observations add a copy after each checkpoint.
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
007 supplies fields, number and text. Engine API supplies scroll records,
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
with wrapping arithmetic. AoQueue uses two arenas for the FIFO and one for errors.
ao_bracket retains the best span and elapsed reading. For libc the only
operation is a Unix localtime_r call. K gates the time_t conversion on
this 64-bit host and computes minutes. The shim lends SystemTime and reports a null result to ao_time. No transcendentals occur in this slice.

[observed] The typed plan decoder, projected selection, registry pointers,
writer and service callbacks, live Collecting engine, collection door,
shown revisions, image records and real native store are still Rust.
Neither plan/collection nor engine/origin supplies a drop-in K owner of
these live objects. Calling those methods to get a decision and forwarding
it through K would add no coverage. In particular the directory vectors
compare operation selection and completion tags. Host assertions check admission,
epochs and cleanup. No independent portable store claim follows.

## Checks and misses

[observed] The update 7 [run](evidence.json) used K 3214567e and rustc
1.100.1 with Exact3 fa6a2bcc. The joined source audit found no duplicate
declarations or Slice[i64]. One dynamic eq_at in the test suite
checks an escaped refusal against a fixed expected buffer. The largest sum of
fixed numeric locals in a function was 4,224 bytes in the suite and
1,920 in the library. This is a source count, not measured stack use.
The f32 conversions in the provider use typed inputs. The audit found
no affected f32 literal arithmetic. The pinned compiler resolved calls.
Clean builds without a Rust tree succeeded for all three K archives.

The portable suite combines 219 observations from Rust and 35 private
boundary tests. All 254 passed on optimized native, ASan/UBSan, Pilot
and Node Wasm. Lean approved 570 sites with 311 residual for the main
library, 20 with 24 residual for the owner and 211 with 86 residual for
the provider. These builds overlap. Residual checks stay enabled. A NaN
midpoint exercises class comparison. Finite clock values and signed zero
use exact bits. An invalid launch is a refusal, including the public text.

One million generated inputs per entry checked scheme selection and
location output, both partition halves, C message encoding, lossy paths,
UTF-8 positions and image source bounds. The image entry uses a u64
arena length and a single source loan. Synthetic lengths exercise both
sides of 2^32. The generated inputs use real buffers of ordinary size. They included 472,406 rewritten
locations and 520,270 invalid strings. Each invalid string also checked
the diagnostic bytes. The test uses the original session and file-host
dependencies and standard Rust text conversions. These are native tests.
The scope excludes the external collection plan decoder.

The new generator checked 6,840 float triples, including the Cartesian
product of both zeros, infinities, NaN, both signs of the smallest
subnormal, range boundaries and other values. It adds seeded arbitrary
bit patterns. It uses the original bracket_wall and boot_clock functions,
the engine scroll provider and the Rust arithmetic of the other entries.
The escaped refusal comparison covered 1,112,064 scalars. All four registry
updates matched FixedRegistry on each of 128 input masks.

The 59 named changes yielded 157 test failures. The
[kmutate sweep](mutation-sweep.tsv) refused 431 of 432 sampled changes
across 11 files. The one [equivalent change](mutation-survivors.tsv)
requests signed rendering of a shifted nonnegative quantity. The
[pin ledger](mutation-pins.json) preserves 272 samples from seven
unchanged inputs on 9d7587d8. The owner, queue, diagnostics and registry
account for 160 fresh samples on 3214567e. Two initially surviving
changes now fail on a clock refusal before the first saved arrival and
on the disabled preferences installer.
Sampling at most 40 changes per file leaves other faults possible.
Early misses included signed zero, disabled registry actions, short
diagnostic loans and queue counts. Bounding the lossy path walk by
input bytes eliminated five mutation timeouts. All 40 path changes
failed directly after the correction.

The [trace](oracle/cases.tsv) records 126 original unit runs on each side
across five feature selections. Every original test thread completed a K
call. Five stock doctests and one adapter doctest passed. Thirteen extra
adapter probes matched all 219 observations. An additional native-images
probe checked valid and invalid event tags and image source loans.
The adapter must observe the attempt methods during the probes and a
specified set of operations during the original tests. A skipped boot
failed the unmodified launch-range test. Early success with a default
value failed separately at 50 generated local entries and 12 owner
methods. Those controls check boundary sensitivity and add no Rust
vectors. No UIKit application ran. The reverse dependency search listed
only exact-apple-origin. No file qualifies for rung 3.

## Independent audit follow-up

[observed] The audit found no mismatch in the original K and found a
checked-arithmetic change that survived replay. Eight Rust durations now
straddle the 2^64 ns boundary. With both operators made checked, five
replays trapped. The unmodified public budget stays at two seconds.
The gate independently faults multiplication and addition. See the
[audit response](AUDIT-RESPONSE.md) for the control design and cold run.

[observed] The installed adapter now receives a changed answer from
one successful K binding per child. Twenty-one changes altered an
observation and 42 were rejected by the consumer. The checks cover every
binding observed in the five original selections and the probes. The
separate dialog fixture covers the two forwarded and three ignored
actions. Each witness proves sensitivity at one use site. It cannot
exclude an independent calculation elsewhere in the same entry.

[observed] The selected, flat and projected products now share the K
mask for typed reader and writer binding. K assembles the native event,
clock, verdict, dialog and image diagnostics. K now formats the provider
values and holds all pending error bytes. Rust still owns the published
loan.
The thread probe stays an unmodified Rust instrumentation fixture.

## Friction and design

[observed] The earlier compiler refused a function-valued clock
parameter. Private named operations now work, but cannot capture or
retain a host sampler. A stored callable still fails at its field
declaration. A direct undeclared host call failed with LSR0102. Numeric request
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

### Draft sub-RFC for foreign layout and return lifetimes

[inferred] A generated host type could carry a compiler-checked leading
field with verified layout, plus typed operations for installing selected
callbacks. Test offset, alignment and exclusive access against the actual
registry before permitting external casts. For pointer results distinguish
a one-time revision transfer from a borrowed error slice invalidated by
the next read or destruction. Require rejection of stale access, repeated
transfer and mismatched release. Benchmark these against the current host
boxes. A numeric index alone cannot meet either external address contract.
The minimal syntax failures are under [repro](repro).

## Results and decision

[observed] On update 7 the [boot samples](bench.json) took a median
481,000 ns for Rust and 697,708 ns through K per 500,000 calls.
Paired overhead was 44.88% [44.25%, 45.58%]. The Rust control was
+0.04% [+0.01%, +1.22%]. The main archive occupied 79,728 bytes,
the owner 7,584 and the startup provider 20,672. Neither valid scalar
path allocates on the heap by inspection.

[observed] The [timer samples](integrated.json) gave a paired change
of +40.69% [−1.73%, +46.56%]. The Rust control changed by +22.15%
[−19.40%, +53.23%]. Median peak RSS was 47,988,736 bytes for stock,
48,103,424 for mixed and 48,005,120 for the control. The 114,688-byte
difference covers the whole process. The runner shared the machine
with other builds, including the integration checks. The mixed test
build also exposes a private error copy to the fixture. The earlier
audit follow-up measured +47.01% boot overhead and a +3.80% timer
median. The wide control interval prevents attributing the timer
difference to the new implementation.

[inferred] Keep shipping Rust. The scalar path regressed and an optimized
shipping application comparison is still missing. In a separate integrated
profile, first measure batching clock requests and removing the temporary
name vectors and payload copies. Compare allocation counts and repeat the
same paired cases with equivalent optimized dependencies and the shipping
archive before any adoption decision.
