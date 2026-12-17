# One research revision — prediction before implementation

Prediction: a source-driven list of scalar bitwise obligations, checked by a
separate AArch64 logical-instruction decoder and one-bit truth tables, will
reject a consistently wrong AND/OR/XOR/NOT translation even when linked bytes
match a fresh rebuild. This is a local operation check, not a whole-program
proof. It must work for arbitrary function names, operands and nesting, including
explicit encoded operations and both schedules.

Mechanism: observe source expressions at translation boundaries to locate their
final primitive instruction; independently decode the actual linked word and
compare all four one-bit input combinations with the requested source truth
table. Register/shift/width checks constrain the accepted instruction form.
Keep existing linked byte and destination checking. Layout and operand transport
remain trusted. Falsifier: compile and link a temporary compiler copy whose XOR
consistently becomes OR; fresh byte matching must succeed, but the semantic
obligation must reject it before any execution. Also test other scalar logical
substitutions and ordinary programs.

For lending, replace rejection of unresolved same-root intervals with the
existing callee entry byte-range guard. Still reject definite nonempty overlap
statically, prove obvious disjoint intervals, and guard all remaining cases before
callee edits. Evaluate and snapshot each argument before later argument calls
can change scalar state. Falsifier: runtime-disjoint nonadjacent views fail, or
runtime-overlapping views edit memory. Test empty and out-of-bounds views too.

Expected cost: linear source traversal and one constant-time truth-table check
per scalar bitwise operation; no native cost for semantic checking. Unknown
loan relations use guards already emitted at callee entry, with argument-bound
checks retained. Measure check latency and code size; keep artifacts in temporary
directories. No public.src or bad.src edits, no additional revision afterward.

## Actual results and freeze

Implemented `meaning.py` (50 lines): source-expression observations locate scalar
logical primitives; an independent bitfield decoder checks actual linked words
using truth tables. It imports no backend opcode table. Encoded scalar logical
requests also retain their original declared operation. `check.py` keeps its CLI,
byte comparison, call-destination checks and fail-closed container checks, and
reports the number of local meaning checks. Obligations are consumed in address
order, so checking costs O(source + linked bytes + logical operations), with
O(logical operations) additional checker storage. No native code is added.

A temporary compiler copy was changed separately to translate AND as OR, OR as
XOR, XOR as OR, and NOT without inversion. For each mutation and each schedule,
all linked function bytes were independently confirmed equal to a fresh rebuild.
The new checker then refused the image with a bitwise-meaning diagnostic. None
of these eight erroneous images was executed. The decoder also passed a matrix
covering all scalar logical opcode/inversion combinations against all four source
operations. No names, workload bytes or exact workload sources determine the rule.

Runtime-sized arbitrary same-root views now use the callee's already-existing
entry alias checks. Constant nonempty overlap and duplicate whole-buffer edit
loans remain compile errors. Unknown overlaps return UINT64_MAX before the callee
body; no new guard code was necessary. Tests passed 8,100 edit/edit and read/edit
cases across both schedules, covering empty, disjoint, adjacent, contained and
partially overlapping views. Invalid view bounds and static overlap refusal also
passed. Earlier argument-expression effects remain visible if a later view or
the callee guard fails, as before.

Final `python3 -B test.py`: ALL TESTS PASSED, including all existing native,
randomized, large-graph, SIMD, ownership, negative-source, stale-source,
linked-instruction and call-target tests, plus the revision tests. Public text
sizes remain 7,108 / 7,628 bytes (left/right), objects 7,440 / 7,960 bytes, max
local frame 528 bytes. Final public compile medians were 30.647 / 32.079 ms.
Combined public/example in-process checks took 4.412 / 3.733 ms in the final
run; these single observations establish no speedup. The 100/1,000-function
checks took 3.644 / 32.188 ms. No RSS claim; obligations add Python storage
proportional to scalar logical expressions. Maximum source-file length is 398
lines. All artifacts were temporary; public.src and bad.src were not edited.

Limits: this removes trust in scalar logical opcode selection at located source
operations, not trust in the whole translator. Parser and expression dispatch,
location attribution, operand evaluation and transport, registers, memory,
control flow, bounds/alias guard generation, nonlogical arithmetic, SIMD, calls
and ABI remain trusted. Wrong operands under the correct opcode, omitted or
misattributed operations, and wrong surrounding code can pass. The decoder and
source truth tables themselves are unproved. This is neither exhaustive behavior
nor a safety, termination or whole-program correctness certificate. The guard
assumes the host's valid live storage promises and ordinary nonwrapping ranges.

Public use: existing build/check commands are unchanged. Run `python3 -B test.py`
for everything or `python3 -B revision_test.py` for this revision. Pass arbitrary
runtime start/count expressions in views; check UINT64_MAX when bounds or runtime
loan overlap can fail. Read/read overlap remains legal. README.md documents the
changed acceptance and the narrower semantic claim. One revision is now frozen.
