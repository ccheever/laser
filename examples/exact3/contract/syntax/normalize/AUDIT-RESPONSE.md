# Response to the independent normalization audit

The review confirmed the three owned Rust files at rung 3. It found
two missing diagnostic cases and one way to bypass the adapter test.
The production K gave the same answers as Rust for the added cases.
The changes below strengthen the checks and remove a capacity panic
in the test adapter.

## F1. Detect Rust answers through the adapter

The stock comparison and the early-return control alone accepted M9.
The new [adapter check](oracle/adapter/control.py) links a second K
archive that changes only the message for an unknown app root. The
public [probe](oracle/adapter/probe.rs) requests the same missing root
from both libraries and must see each library's own message.

The check installs two temporary counterexamples in the scratch crate.
One keeps the original Rust body and the NORM_SKIP return, as in M9.
The other calls K on a clone and returns the Rust result. Both must
compile, run and fail with `K answer not observed`. The unmodified K
library must also match every recorded tree, pass the syntax and
dependent suites and reject the NORM_SKIP control. Evidence checks
the distinct run logs before recording these results.

## F2. Use the section span when the attribute line is zero

[Case 4,125](oracle/extra.rs) gives a non-virtualized list a
`reach-margin` attribute at (0, 13, 15, 17) and a grid at (0, 4, 5, 6).
The reference returns `lower-grid-reachend` at the grid site. M3 fails
there. The reverse case has line 1 and column 0. Additional cases
cover both zero, both nonzero, `reachend` and invalid `columns`.
Changing the column-count diagnostic to use the column instead of
the line first fails at 4,127.

## F3. Keep the last empty section's location

Case 4,137 supplies two nonempty `@empty` sections at lines 0 and 20
without a loop. The reference reports `syntax-list-empty-no-loop`
at (20, 4, 5, 6). M10 fails there. The cases also reverse the sites,
use two nonzero lines and toggle virtualization.

The [boundary checks](oracle/boundaries.py) record the first differing
case for each change. The [generator](oracle/generated.rs) now varies
lines independently of columns and creates repeated empty sections.
With seed 1153499118, separate scratch runs against M3 and M10 produced
`generated mismatch` at zero-based indices 63 and 42 respectively.

## Capacity

The [adapter](oracle/adapter/call.rs) now caps each loan independently.
A scratch estimate larger than u32::MAX can still fit after capping.
The adapter returns `syntax-normalization-capacity` if the source cannot
be represented, if reserving a backing loan fails or if growth cannot
satisfy K. It leaves the original File intact on this path. This limit
is an adapter restriction beyond the Rust language rules.

The [driver](oracle/driver.rs) tests arithmetic on both sides of the
former cutoff, offset and count overflow, the final growth step and an
actual two-word refusal followed by success with a fresh loan. These
are scaled storage tests and arithmetic checks. The run did not
allocate a multi-gigabyte document.
