# Paired experiment

Read paired.md, README.md, second.md, revision.md and local example .src files only; no implementation or tests read. Stayed in this directory; no agents, git, network or native execution.

- `pairs.src`: first attempt compiled successfully with a@x21, b@x22 and a real nested `xor_step` call. The wrapper compares the full u64 cut against the u32 length before slicing (no truncation). The two-edit helper reads old words, stops before writes on zero right, updates wrapping accumulators, and writes only matched pairs. No buffer copies or scratch buffers.
- `exchange.src`: only the two pins exchanged; compiled successfully.
- `overlap.src`: same algorithm, with left endpoint extended by one exactly when 0 < cut < n. Compiled, using a guard rather than static rejection. Object disassembly sets x8=-1, then branches at 0x3c to the return at 0x64 for interior cuts, before the helper BL at 0x58 and any buffer stores. Boundary cuts keep empty/nonoverlapping views; cut > n still returns 2 unchanged.

Used `python3 -B build.py NAME.src "$PWD/probe.o"` for each variant. Inspected objects with `otool -tvV` and `otool -rv`. Both ordinary variants have BL relocations to pair_edit at 0x28 and xor_step at 0x7c. pairs initializes x21=3/x22=7, recovers a into x21 after BL, adds into x22, and stores x22 left/x21 right. exchange reverses these registers. The helper saves/restores both pins; observed frames are wrapper 16 + helper 80 bytes, XOR helper frameless (96 simultaneous bytes, excluding host). No per-iteration accumulator spill/reload observed. Nested placement succeeded, so no refused.src or fallback was needed.

Source-derived expectations, not executed: cut=2 on [5,2,7,4,9] returns 1 with [20,28,6,4,9]; on [5,2,7,0,9] returns 0 with [20,2,6,0,9]. Empty/endpoint splits return 1 unchanged; oversized cuts return 2 unchanged.

Limits: compilation and object inspection only, no linked checker or behavioral validation, timing or speed claim. Placement is at documented materialization points, not continuous reservation. Host storage validity remains a promise. probe.o removed.
