# One research revision — prediction before implementation

Prediction: an independent, ordered inventory of source bitwise operations versus
AArch64 logical instructions in each linked function will reject a systematic
XOR-to-OR translator fault even when the checker's fresh rebuild is identical.
The rule will apply to arbitrary function names, operands and source shapes.

Mechanism: walk the parsed source independently of emission, then decode logical
instruction fields directly from linked words, covering scalar AND/OR/XOR/NOT
and the explicit four-word SIMD OR operation. Keep the existing byte identity
and call relocation checks. This is a deliberately small semantic obligation,
not whole-program equivalence. No faulty executable will be run.

Cost prediction: linear source/instruction scanning, no generated instructions,
no new dependencies; rebuilding/assembling should remain the dominant cost.
Falsifier: a temporary compiler with XOR systematically translated as OR passes
both byte identity and the new linked check, or valid existing programs fail.

Loan prediction: expression-text equality is not proof that two views overlap:
mutable start/count variables can change between view creation. Remove that
restriction, retain identical-capability and definite constant-overlap rejection,
and dynamically check uncertain ranges before calls. Exercise changing runtime
sizes, nested views, overlap and empty ranges.

## Actual results and freeze

One revision completed and frozen. `python3 -B test.py` passed, including the
new `revision_test.py` suite. The existing suite covered 1,500 randomized
carry/unfold/compose cases, 2,500 solve cases, reuse, flags, SIMD, ownership,
invalid source, stale source, changed instructions and changed call destinations.
Neither public.src nor bad.src was edited. Both remain in the tests.

The independent check matched 20 public bitwise sites, four reuse sites and
three control sites (including the SIMD pair). A generic four-function regression
module matched four more sites. Its temporary compiler copies systematically
changed XOR to OR, AND to XOR, OR to AND, and NOT to negation. Each temporary
compiler built and linked the faulty module. Its own checker rebuilt with the
same fault, passed all existing byte/call comparisons, then rejected the semantic
inventory mismatch. None of these erroneous images was executed. Thus the
predicted falsifier did not occur.

For runtime loan tests, two separately created views used exactly the same
start/count expressions with a changed mutable start. Direct and nested views
passed for sizes zero through eight when disjoint; overlapping nonempty ranges
returned UINT64_MAX without entering the editing callee. Out-of-bounds sizes
also failed without edits. Definite constant overlap and passing one capability
twice still fail statically. The old expression-text restriction was removed;
the runtime guard already existed and required no additional generated code.

Observed cost on the final local run: compile three existing modules 112.4 ms;
check three modules including rebuilds 119.7 ms; combined object size 10,112 B.
The isolated independent parse/walk/decode averaged 0.308 ms over 100 scans of
the four-function regression module (1,036 instruction bytes). These are local
single-run observations, not statistically controlled performance comparisons.
The new obligation adds no runtime instructions, runtime memory or object bytes.
It uses transient Python lists linear in source sites and instruction count.
Public carry's incidental paired timing was 7.710–7.838 ms versus the C reference
0.519–1.141 ms; this revision makes no speed or Rust-parity claim.

## Remaining assumptions and limits

This proves only an ordered bitwise-operation inventory per source function.
It catches a uniform wrong bitwise opcode, missing/extra decoded sites, unsupported
logical register forms, and reordered different bitwise operations. It does not
establish dataflow: wrong input values, swapped sites with the same operator,
wrong constants, wrong memory accesses, wrong branches, relocated operations,
or compensating changes preserving the inventory can pass. It does not validate
addition, subtraction, multiplication, shifts, comparisons, flags, call ABI or
bounds/loan guard semantics independently. It is not an instruction whitelist or
a general proof: unrecognized nonlogical encodings remain covered only by rebuild
identity. An equivalent implementation using other instructions may be refused.

The lexer/parser, source traversal, decoder, Mach-O reader, Python, assembler and
host remain trusted in their respective roles. Sharing the parser means an
incorrect parse can affect both checks. Rebuilding still checks all other bytes
and call destinations, but systematic mistakes outside this limited independent
obligation can remain invisible. The source is snapshotted once so both checks
consume the same text. The host still promises storage validity and disjointness
between independent editable formal roots. Runtime loan checks rely on those
promises and the existing nonwrapping bounded-view address model.

## Public use

Compiler and checker commands are unchanged:

```
python3 -B build.py public.src /private/tmp/program.o
clang -O2 examples/driver.c /private/tmp/program.o -o /private/tmp/program
python3 -B check.py public.src /private/tmp/program
python3 -B test.py
```

Only execute the unmodified image after checking it. Successful checker output
now distinguishes rebuild identity from the independent bitwise-site count.
Separately created runtime-sized views may be lent together even when their
slice expressions have identical text. Actual uncertain overlap returns
UINT64_MAX before the callee runs; definite overlap remains a compilation error.
Earlier caller edits retain the existing failure semantics. Run
`python3 -B revision_test.py` for just the added regressions. All build/test
intermediates live in temporary directories and are removed automatically.
