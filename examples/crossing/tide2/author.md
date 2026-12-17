# Author report

`plain.src` implements `braid(edit64)` with the requested pointer/count ABI.
It returns before loading seeds when n < 2, keeps both seeds untouched,
checks each subsequent word for zero before updating either accumulator,
and stores only the updated b. Arithmetic wraps as documented. Only scalar
locals are used. A source walkthrough gives [3, 7, 9, 15, 0, 9], returning 0
for the task example; zero seeds and zero computed results are accepted.

Compilation of plain.src succeeded (exit 0):

```
Tide II: 1 functions, 412 text bytes, max frame 208, schedule left
```

The standalone placement attempts retain exactly the same algorithm:

- placed.src: a in x9, b in x12.
- swapped.src: a in x12, b in x9; only the placement lines differ from placed.src.
- conflict.src: both a and b in x9.

All three were rejected (exit 1), each with the same diagnostic:

```
Tide II error: braid: only one pin to x9 is supported
```

Each command and diagnostic is preserved in its corresponding .diag.txt file.
Each invalid compilation started with probe.o absent. The successful plain
object was removed; no native code was run. Runtime behavior and generated
instructions were not inspected or tested.

As a language user, the scalar algorithm is straightforward to express.
The documented pin is a demand for carried residency through the loop,
allowing scratch moves during operations; it is not an allocation preference.
Instruction-specific encoded forms do not establish loop residency. The
language documents only one x9 pin per function and refuses other demanded
registers, so simultaneous x9/x12 residency and the requested register exchange
cannot be expressed with the documented controls. The duplicate-x9 request
is rejected as expected. The shared diagnostic could better distinguish an
unsupported register from competing residency demands. No compiler or host
changes were attempted; all rejected sources are retained.
