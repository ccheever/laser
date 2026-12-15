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
