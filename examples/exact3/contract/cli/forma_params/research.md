# Parameter indexing study

The first comparison uses each quoted identifier found in the six test
modules, the five whole-name examples in forma_uses, all ASCII neighbours
and a repeatable sequence including non-ASCII text and empty needles.
This measures lexical behavior only. The packed replay batches 100 calls
to avoid one generated function per observation. A UTF-8 continuation byte
cannot be the start of an empty match.

For the baseline, alternate seven timed runs of both optimized implementations
on the exact spelling pairs. Require identical boolean checksums each time.
Report elapsed nanoseconds and peak process RSS separately. These are local
measurements on a shared host including FFI for K. They cannot establish
production parity.
