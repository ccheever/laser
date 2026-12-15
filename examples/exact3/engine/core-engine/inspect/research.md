# Inspection port study

The first slice takes the unchanged Place and Display implementation directly
from development/mod.rs. Twenty cases exercise empty and non-ASCII names,
zero, both coordinates at u32::MAX and seeded inputs. A private test checks
that a refusal leaves the destination alone. The colon mutation failed.
The fixed 22-byte suffix lets K check capacity before publishing any byte.
The formatter uses base 007 text and radix unchanged. The initial result
does not exercise the containing engine.

The baseline workload will format those same places with a fresh result
per call. Measure alternating optimized batches in a single process, keep
raw elapsed nanoseconds and peak RSS. No speed threshold applies here.

## Canonical boundary

Synthetic readers expose the original canonical.rs to finite lengths, all
stamp combinations, native and portable configurations and IEEE payloads.
A session double records the exact option projection as its byte, and
contributes a nonzero work delta. This isolates framing from the session
algorithm. The outer K writer checks capacity before writing. It copies a
borrowed session image into the result, incurring an extra copy in the ABI.
The descriptor's u32 work count cannot represent the quadratic seed in
general. The ABI uses u64 throughout.
