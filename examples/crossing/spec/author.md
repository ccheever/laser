# Author report

Implemented standalone `braid(data: edit64)` in `plain.src`, matching the requested C ABI. It checks the length before loading seeds, retains both seeds unchanged in memory, stops before writing a zero input word, and updates a then b with u64 wraparound using only scalar locals. Manual tracing of [3, 7, 1, 4, 0, 9] gives [3, 7, 9, 15, 0, 9] and return 0. Zero seeds and computed zero results are accepted.

Compilation commands used `python3 -B build.py NAME.src "$PWD/probe.o"`:

- `plain.src`: exit 0, `compiled braid; frames braid=144`
- `placed.src`: exit 1, `build: unsupported placement demand x12; only x9 is available`
- `swapped.src`: exit 1, `build: unsupported placement demand x12; only x9 is available`
- `conflict.src`: exit 1, `build: multiple live demands for x9`

All rejected source files are preserved. Each exports the same definition; swapped changes only the placement declarations relative to placed. The successful object was removed; rejected compilations produced no object. No native code was run. Behavioral correctness was assessed by source inspection and manual tracing, not execution.

As a new user, the basic mutable loop and early return are straightforward, and the placement diagnostics are concise. The documented `pin` demands persistent scalar residency through loop iterations; an instruction encoding or temporary-register preference would not satisfy this task. The public language only supports one pinned scalar in x9, so demanding simultaneous a-in-x9 and b-in-x12 residency, or exchanging those locations, is blocked. I found no documented way to express the required two-register refinement. This missing support prevents completion of the requested successful placed/swapped variants without language/compiler changes.
