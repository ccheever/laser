# Register refinement follow-up

The supported bank is x9, x12, x13, x14 and x15. Up to five distinct
function-scope u64 locals or scalar parameters can be pinned simultaneously.
Assignments and reads use the requested register. Registers are never allocated
by function name or workload. Duplicate register demands are rejected, even when
source lifetimes might be disjoint. Stores and read views now use x8 as their
third scratch register, leaving x12 free. Expression scratch remains x10/x11;
ABI inputs use x0–x7 and stack words. x8 is safe for these scalar-return functions.

The validator independently generates and assembles an all-stack baseline. It
recomputes the layout and cross-checks the complete pin_slots map against it;
missing, aliased and swapped entries fail. The emitted stack_slots map is
regenerated for the baseline, never accepted from the candidate as evidence.
Each selected slot has its own expected load/store and exact register MOV pair,
and its own nonzero read and write counts. Every baseline instruction is decoded
to exclude use of any selected register, so a future temporary collision fails
closed. Every other instruction must remain identical. Lengths, branch positions,
flags and failure paths retain the existing correspondence checks. No new
instruction encodings are admitted.

Limits remain: no calls in a pinned function, no buffer or nested-scope pins,
no callee-saved registers, SIMD, arbitrary encodings or automatic allocation.
A write-only pin is refused. Read/write counts describe emitted instructions,
not guaranteed runtime reachability. The proof remains relative to the baseline
compiler and existing decoder/assembler trust; it does not verify baseline
translation or prove a replacement algorithm. Stack frames are not compacted,
so this change makes no stack-memory reduction or performance claim.
README.md, public sources, examples and existing tests are unchanged.

Reproduce on the supplied Apple Silicon environment, from this directory:

```sh
TMPDIR="$PWD" python3 -B test.py
TMPDIR="$PWD" python3 -B second_test.py
```

The focused suite compiles and checks linked placed.src and swapped.src, compares
90 native cases with the evaluator and an independent recurrence (including
partial edits on early return), and rejects conflict.src. A separate full-bank
case exercises five live pins, a stack-passed scalar, read views, splits and
32-bit stores. Negative tests independently corrupt the second declared pin's
read and write in both placements, forge slot maps, introduce a scratch collision,
and demand unsupported registers, scopes, strategies, calls and vacant pins.
Corrupted objects are validated only, never executed. Tests use temporary
subdirectories and remove their compilation products automatically. Apple's
clang tools can leave an xcrun_db cache in TMPDIR; remove that cache afterward.
