# One research revision: prediction before implementation

Prediction: a small independent AArch64 rule can reject consistent bitwise
mistranslation even when a fresh compilation reproduces the erroneous bytes.
Each source bitwise expression will call a reserved, source-position operation
capsule. The checker will independently enumerate source operators, decode each
capsule's operation on ABI input/output registers and RET, and bind linked call
destinations through the existing byte/relocation check. No workload names or
known workload bytes enter the rule. Scalar and two-lane vector operations are
covered, including explicit eor and complement.

Cost prediction: two instructions per distinct source bitwise expression, plus
real call/register-save overhead in callers; potentially substantial loop
slowdown. This deliberately trades optimization for a small checkable boundary.
The source parser, operation enumeration, compiler's choice of operands and
control flow remain trusted; this is a narrow semantic check, not a proof.
Falsifier: an injected & to ^ lowering change in a temporary compiler copy is
accepted by check.py after compiling and linking with that same faulty compiler.
Faulty images will never be executed.

Also replace refusal of uncertain same-root call loans with checked interval
disjointness using captured root-relative element offsets and lengths. Keep
static rejection for definite nonempty overlap; empty loans are disjoint.
Test nested/runtime views, overlap failures before callee edits, and existing
public behavior. All outputs and mutation experiments stay in temporary dirs.

## Actual result and freeze

Implemented the capsule rule in meaning.py (32 lines), independently of the
compiler's operator-to-instruction table. It enumerates AST source spans and
accepts only an ABI-register scalar or two-lane vector logical operation followed
by RET. Helpers use reserved names derived from complete source spans, including
end positions so nested expressions sharing a start do not collide. The existing
checker also compares all helper/caller bytes and verifies relocated calls.
This is a reusable instruction grammar, with no entry-name or workload rule.

`python3 -B test.py` passed: the existing 3,000 carry/scalar/unfold/compose and
2,500 solve trials, all existing negative/linked mutations, and the new revision
suite. Runtime nested subviews were tested over every valid nonempty interval
pair in an eight-word root, checking complete buffers and rejection before
callee writes. Additional cases check empty, invalid and overlapping runtime
read/edit loans. Scalar and vector nested bitwise expressions passed 1,000
pseudorandom cases. Definite read/edit and edit/edit overlaps still fail at
compile time; bad.src still fails. public.src and bad.src were used unchanged.

Five temporary-copy translator injections changed AND to XOR, OR to AND, XOR to
OR, complement to self-XOR, and explicit eor to OR. Each faulty translator made
two byte-identical objects and linked successfully. Each linked image failed
the independent source-operation check. As a control, disabling only that new
check in the temporary checker accepted each image through the existing fresh
byte comparison and destination checks. None of the faulty images was executed.
All temporary compilation/linking/mutation output was automatically removed.

Final measured public build: 0.0897 s, object 4,936 bytes. Linked checking:
0.0988 s, 2,820 text bytes (four public functions plus 36 capsules), 41 checked
call destinations. The combined native executable was 53,880 bytes. Each capsule
is eight text bytes; caller transitions add more. Final seven carry samples at
256 words: SIMD 227.47–231.35 ns/call; scalar 384.60–390.23 ns/call. Historical
samples were roughly 60–69 and 100–102 ns respectively; different runs and no
controlled frequency make these indicative, but the regression is large. No
parity or performance improvement is claimed. Runtime interval guards add at
most two endpoint comparisons and empty checks per uncertain conflicting pair;
they allocate no storage. New compiler/runtime peak memory was not measured.
Calls may add fixed stack frames/spills; the old instruction listings and stack
sizes in RESULTS.md are historical. Pin retains its documented assignment-boundary
meaning; no renewed continuous-residency proof is claimed.

Limitations: this checks the logical operation inside the designated capsule,
not whole-expression equivalence. It can miss wrong operands, a wrong source
site being called, unused/bypassed correct capsules, scalar/vector type or ABI
confusion, incorrect control flow, loads/stores, arithmetic outside these logical
operators, bounds/loan lowering mistakes, and malicious or coordinated changes
to the checker. The decoder accepts either scalar or vector form; it does not
independently infer source types. Python AST parsing, the source-span association,
compiler placement of calls, remaining Clang lowering, Mach-O interpretation,
host promises and loading remain trusted. Byte identity alone still supplies
no proof for those properties. Post-check changes and check/run races remain
outside scope. This removes one specific translation assumption, not all of them.

Public use: CLI commands are unchanged. Run `python3 -B test.py`; then build,
link unstripped retaining all functions, and run check.py before execution as
in README.md. Bitwise expressions now incur capsule calls. Distinct same-root
runtime views may be lent together: overlap causes UINT64_MAX before the call,
retaining prior edits. Definitely overlapping constant intervals and identical
unknown-sized view arguments remain compile errors. Distinct parameter roots
still depend on the caller's disjointness contract. All original files remain;
no caches, binaries or generated artifacts are in this directory. Every source
file remains below 1,500 lines. Frozen after this single revision.
