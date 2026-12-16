# History port study

[observed] The between-turn reader can share SesBetween and SesResult
from the defining module on both targets. The enum's Rust payloads
remain with the resident. The adapter projects a one-entry loan.
A resize may carry an arrival without being an edit. A presentation
reset never contributes an op to checkpoint hashing.

## Workload chosen before measurement

Use one million Between::call presence queries over four prebuilt rows,
three positive and one negative. Alternate optimized Rust and optimized
K with generated Rust bindings, discard the first pair, retain nine.
Compare checksums before reporting elapsed nanoseconds, array footprints
and process high-water RSS. No allocation during the inner query.
This excludes converting the Rust enum, constructing payloads and
digesting the returned op. These numbers cannot establish replacement
parity. Rerun with `./check.sh bench`.

[observed] The first nine measured pairs in bench.json had median
763375 ns in Rust and 988375 ns through K. Both medians for peak
RSS were 2097152 bytes. The four Rust enum rows occupied 1056 bytes
plus backing storage and the four K descriptors 128 bytes excluding
the loan. The K interface costs a call per row and the measurement
does not price projecting or keeping the operations alive.

## Engine, scene and record boundary

The layout reader imports base_validate from snapshot 007. Scene owns
window coordinates, coverage and text baselines. K promotes each f32
before addition. A failed read keeps the prior scratch prefix private.
The delivery reader imports model_delivered unchanged from model.
Its refusal filter excludes AppRefused even though record treats it
as a refused commit. The borrowed engine and capability stay in Rust.

For subject parsing K imports base_integer and base_find. Reader cursors
use u32 and tickets use u64, including zero and both width maxima.
An empty between-turn loan has an explicit count because a row slice
does not support take. A reset can preserve a checkpoint while advancing
the resident cursor. The oracle distinguishes the earliest matching
writer position from the position a later lookup sees.
