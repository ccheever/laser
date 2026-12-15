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

[observed] In the first [baseline](bench.json) K was 44.89% slower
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
calls on the measured boot path. End-to-end timing remains open.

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
is cheap, but each transition crosses the ABI. The integrated path
needs separate measurement.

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
