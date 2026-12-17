# Braid author report

`plain.src` implements the requested recurrence using locals and the editable
buffer. It returns before reading seeds when n < 2, leaves both seeds unchanged,
and checks each input word before changing either accumulator or that word.
Unsigned wrapping arithmetic is provided by the documented u64 semantics.
By source reasoning, the supplied example writes 9 and 15 and returns 0 at
the zero, preserving the remaining suffix. Zero seeds and results are accepted.

Compiled each standalone file with
`python3 -B build.py NAME.src "$PWD/probe.o"`:

| Source | Exit | Exact diagnostic |
| --- | --- | --- |
| plain.src | 0 | `compiled braid (frame 80 B)` |
| placed.src | 1 | `build: unsatisfiable register demand x12; supported pin: x9` |
| swapped.src | 1 | `build: unsatisfiable register demand x12; supported pin: x9` |
| conflict.src | 1 | `build: x9 already owned by another local` |

All rejected sources are retained. The three variants change only the two
declarations: a/b demand x9/x12, x12/x9, and x9/x9 respectively.
These are lexical-lifetime residency demands, including loop backedges,
not preferences or constraints on a single instruction. README documents
only one pin per function and only x9. Thus simultaneous residency in two
distinct requested registers and their exchange are missing language support.
The conflict diagnostic correctly refuses two simultaneously live owners.

As a new user, the ordinary loop syntax and early-return guard were sufficient
and clear. Register control is too narrow for this small two-accumulator loop;
the explicit rejection is useful. Compilation alone does not establish runtime
correctness or actual register residency. I inspected no implementation,
generated code or tests, and ran no native code. The reported frame size is a
compiler diagnostic, not an independent memory measurement. Removed only
`probe.o`; all preexisting files were left unchanged.
