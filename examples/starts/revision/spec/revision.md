# One research revision

Prediction (before edits): an independent source-order rule for logical primitives
will reject a systematic XOR-to-OR translator fault even when both compiler runs
produce identical bytes. Existing byte checking alone cannot establish this.
Mechanism: walk the parsed source independently, decode logical ARM64 instructions
from each actual function, and compare primitive order, operation and operand
registers. Check both assembled objects and linked images. Do not share the
emitter's operation table. This is a narrow source-meaning check, not full compiler
verification. Cost: linear AST/code scanning, no native instructions or solver.
Falsifier: an injected systematic bitwise substitution passes either CLI, or valid
public/example code fails. Fault injection stays in temporary copies; erroneous
images are never executed.

Also predict that editable runtime slices can safely be admitted with existing
bounds checks and pairwise disjointness guards immediately before calls. Keep
static refusal for identical borrows and provable constant interval overlaps;
uncertain conflicts return the caller's failure status before entering the callee.
Cost: pairwise pointer interval checks per call, with no allocation or copying.
Falsifier: overlapping slices enter the callee, adjacent/empty slices fail, or
existing behavior changes. Preserve public.src and bad.src without edits.

## Actual results and freeze

Both predictions survived the stated falsifiers. `python3 -B test.py` passed
1,093 public native cases, 255 stack replacement cases, eight static refusals,
existing linked-byte/destination/staleness mutations and the wrong-register
refinement mutation. `public.src` and `bad.src` were used without edits.
`python3 -B revision_test.py` passed native and evaluator checks for adjacent
runtime writable slices, overlap refusal before callee stores, empty slices,
bounds failure and preserved partial callee stores. Identical borrows and two
constant overlapping views are statically refused.

Four isolated temporary translator faults changed XOR to OR, AND to XOR, OR to
AND, and complement to negation. For each, the build CLI refused publication.
Bypassing only the rule in the fixture-construction process produced two exactly
identical erroneous object files. Those were linked, then independently decoded
and rejected; the linked checker CLI also rejected the faulty translator's own
rebuild. No erroneous object or executable was executed. Temporary directories
clean up every object, executable, assembly and mutation copy.

One local public run: build 0.1044 s, linked check 0.1064 s, object 7,248 bytes,
checked text 6,508 bytes, executable 34,216 bytes. Historical RESULTS.md reports
7,008 object bytes and 6,268 text bytes: the extra 240 text bytes are call guards.
These are single observations, not a speedup or stable overhead estimate. The
semantic rule scans source/code linearly and adds no native storage/instructions.
The conservative guard currently checks even structurally disjoint pairs and host
arguments: at most quadratic in the number of buffer arguments, with six scratch
registers, two end-address additions, and conditional branches per editable pair.
No extra frame slots, allocation, copies, caches or persistent artifacts are used.

Limits: this is an ordered logical-primitive check, not symbolic execution or a
proof of expression values. Wrong operand preparation, stores, loop/control flow,
arithmetic, comparison lowering, parsing, or swapping equal logical operations
can still pass. Normalized eager boolean operands are not proved boolean. The
register decoder and source walker are new trusted components; source parsing,
Mach-O mapping, assembler/linker and the existing evidence assumptions remain.
Pointer interval guards rely on the existing host promises of live valid storage
and counts (including nonwrapping address ranges). The interpreter recognizes
aliasing through shared View.data identity, not arbitrary host allocation aliases.
Static interval reasoning is deliberately limited to simple literal view bounds;
more complex definite conflicts may therefore be handled by the runtime guard.
No claim of universal arithmetic translation correctness or native performance
parity is made. RESULTS.md remains the historical baseline.

Public use: existing build.py and check.py CLIs are unchanged; rebuild/relink after
this revision because the compiler identity now includes meaning.py. Run
`python3 -B test.py` and `python3 -B revision_test.py`. Writable `view` endpoints
may be runtime values. Passing overlapping edits returns the caller's `fails`
status before the callee, while earlier edits survive; identical/provably constant
overlapping borrows are rejected statically. Empty views are disjoint, though a
callee that indexes an empty view still returns its own bounds-failure value.
Frozen after this single revision; no hidden material was sought or inspected.
