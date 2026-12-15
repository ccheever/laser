# Apple tool port study

## First slice

The two Format 7 event predicates need only the discriminant column of
a validated Plan. The Rust example links the untouched tool and includes
its private gesture module by path. It compiles both sources from
pan_tests.rs, checks the captured input projection through the public
library, walks EventKind::ALL and varies handler order and length with
a fixed seed. The 219 cases matched on all three arms. Changing Pan
to Select failed both original fixtures. Lean approved two sites. These
checks say nothing about the second pan test's style refusal or the
simulator tests.

## Baseline rule

Measure the pure predicate over all 92 EventKind values in declaration
order, repeated in memory. Compare an optimized Rust body and the
generated optimized K ABI in one process on this machine. Record paired
samples in alternating order, median elapsed time, quartiles of paired
change and a second Rust call as noise control. Check the same accepted
count for every arm. Record heap calls and requested bytes during the
loop. Exclude compilation and fixture construction. This measures a
call boundary on a shared machine and cannot establish shipping parity.

On the first slice the 21 post-warmup pairs in [pairs.csv](oracle/pairs.csv)
gave medians of 1,322,750 ns for Rust and 1,469,542 ns for K per 920,000
calls. The median paired cost increased by 11.03% (middle half +10.32%
to +12.73%). The repeated Rust control changed by −0.10% at the median.
Both loops recorded zero calls and bytes in the Rust allocator. The
predicate uses scalar temporaries only. Host counters cannot see C heap
calls. The K path includes status checks and FFI. The Rust example uses
opt-level 3 on the comparison crate, including the body by path. Other
dependencies use the development profile. This is a microbenchmark.

## Controls and gestures

The second slice moves the entire header, editor choice, conditional
select delivery, date helpers and policy pan into K literals and writers.
These are source fragments. Rendering one neither runs UIKit nor decides
which controls an application needs. Those decisions belong to other
groups. The append window belongs to the caller. K computes the complete
end offset using i64 before writing. A negative return gives the required
end with the whole window unchanged. Empty output at zero returns zero.
A successful retry publishes the exact end, preserving the prefix and
the unused suffix. The four pieces are bounded internal literals.
The imported cursor uses a two-word local array. The emitters use no
heap, file, process or clock. A Rust String remains the caller's storage
in the integration harness.

The native and Wasm graphs import AtEmission from the single types file.
The cursor and fields are unchanged from base snapshot 005. The direct
K caller reads the vendored plan's typed handler rows, both lent and
materialized. Its five original files are unchanged. The row reader and
types are private, so this consumer joins those files in scratch, then
imports the public gesture predicate. The three controls fragments form
one public ABI module. No local replacement for another crate is needed.
The updated compiler accepted a record parameter in a separate module
and the multi-file Wasm build. The first cross-module plan build failed
the caller's no_alloc certificate. Declaring the same requirement on
the scalar predicate let both certificates check.
