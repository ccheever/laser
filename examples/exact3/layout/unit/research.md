# Layout unit study

The first slice matched 5,000 additions with seed 593 and passed one
three-arm K test. Apple ar rejected rcsD. The harness compiles generated
C with Clang and links its object directly. The workspace-level offline
Cargo build could not resolve unrelated ibex3 d0d501f0. The harness
extracts the relevant locked packages into a scratch workspace.

The geometry slice extends examples/unit with constructors, representation,
table text and both conversion policies. The signed remainder comparison
implements the four libm rules within the observable range. Beyond it,
clamping settles the answer. K accepted only fieldless sum variants.
A tagged value with canonical constructors handles Available. The native
oracle matched 50,000 seeded scalar inputs, 120 boundary cases and every
conversion row. Lean approved 63 of 64 sites. Table writes retain a check.

K now allocates native sizes and freeze marks in local arenas. It constructs
each row from five disjoint column views and releases unpublished storage on
return. This avoids host row packing. Arena lengths and writes leave runtime
checks. All 15 groups passed on native and Wasm, including 1,025 equal
shrinks. The native comparison adds 8,003 inputs for both policies on both
APIs. The output slice starts dirty with canaries. A short input refuses
without publication and then succeeds on retry.

Freestanding Clang rejected LaserArena. The Wasm build substitutes checked
K stack arrays for the three allocation sites. LLVM requested __multi3 at
link time. wasm_runtime.lsrk provides multiplication by shift and add.
oracle/wasm_abi.c adapts only the compiler return convention. The source
and test sizes on Wasm stay within 4,096 rows. This is a portability limit.

The floating defect fixture keeps the inferred local, square root and
wide intermediate for the diagonal in K. The actual audit still requires
the original Rust source and its typed dump as input.

## Measurement rule

Use one native flex workload, 20,000 cumulative-floor resolutions of a
32-item line with mixed grow, shrink and maximum constraints. Inputs are
prepared before the timer in the layout each implementation accepts.
Allocate a fresh result each time, compare every size and diagnostic,
and include cleanup. Alternate process order across five pairs. Print
elapsed nanoseconds, checksum and peak process RSS in bytes. Compare
medians descriptively. This is a baseline only. It omits integration
packing and does not establish replacement parity.

## Revised proof order

On receipt of the lane revision, the arithmetic translation and the audit
readers already existed. The recording proxy now links the unchanged Rust
library and compiles the original arithmetic tests against a logging facade.
Only identical pure input and answer tuples coalesce. No rows within a
distribution are reordered or dropped. Rust generated all conversion text
and the seed's expected results. The three-arm checks compare the emitted
bytes, scalar results and diagnostics. A checked conversion returning an
error has no Rust raw value. The harness compares its diagnostic alone.

The instrumented scratch audit keeps Rust's test bodies and logs helper
calls. The first replay failed on outside entries. All three arms produced
insertion order where the BTreeMap iterated in key order. Sorted insertion
and replacement corrected this. The stock workspace job and the separate
native K replay consume all seven solver crates. Their 1,789 output lines
match, including every class subtotal and all five refusals. The roughly
212 MiB of raw compiler dumps travel through the native ABI. The three-arm
suite uses the captured verdict maps, inventory, package sources, synthetic
sources, the saved typed tree and the example's full dump. This is weaker
evidence than replaying every raw dump on Pilot. The audit reads the pinned
Rust boundary, with no claim about detecting floats in K syntax.

The compact mutation inputs first missed fit tolerance, clamping, the
conflicting minimum and scaled shrink. An isolated negative factor removes
masking by other clamped factors. Two unequal shrink bases without active
bounds expose the weight difference. A shrinking line with a conflicting
maximum still converged to the right size after mutation. A growing line
exposes the wrong initial freeze. The final checks keep these extra cases
and the original faults.

The compiler moved to dc92ac9b during validation. A two-module probe
accepted a flat integer record and refused an f32 field. This removes no
join here. Division contains a wide quotient, available space contains a
tag, flex rows include floats, and helpers exchange records. Definitions
are centralized in types.lsrk. The first audit used local UTF-8 validation, arena
grouping, sorted table entries and unsigned decimal output. No numbered
base snapshot was available at that point. No Exact3 dependency was
copied. The native artifact contains no Rust implementation or libm call.

## Before independent review

The recorder collected 274,157 calls, with 141,807 distinct tuples in
70 blocks. Optimized native, forced-check ASan/UBSan and Pilot each passed
72 replay groups including the example, 43 audit vectors and 17 local
groups including the same example. Direct native comparison also covered
32,012 distribution calls plus refusal and retry. All 39 seeded changes
were detected. The first integration build needed a dependency search
path for the generated bindings and a copy of tools/browser/cargo.rs for
the dependent's paid_by_use test. Both are confined to scratch.

The [raw paired samples](oracle/baseline.csv) come from one invocation
on Apple arm64. Median elapsed time was 23,728,375 ns for Rust and
11,180,833 ns for K. Median peak process RSS from `/usr/bin/time -l`
was 2,293,760 and 2,097,152 bytes respectively. Every checksum was
5709410028309215504. The driver uses rustc -O and the reduced workspace
Cargo release profile. Generated C uses Clang -O3 -ffp-contract=off.
The machine was shared. The benchmark bypasses adapter marshalling and
omits the shipping workspace's profile overrides. Peak RSS includes
startup and reference preparation. These samples cannot establish
end-to-end performance or memory savings.

## Independent review and pinned rerun

The [response](AUDIT-RESPONSE.md) maps the findings to tests. The solver
agreed with the auditor's new arithmetic inputs. The mutation results
showed why the original random tests were insufficient. At the factor
clamp, an error of one bit in a 64-bit weight disappears on most lines.
The ratio 2 to 1 over exactly three units makes the error cross an
integer boundary. Reversing two source lines while keeping counts intact
similarly needs an ordering assertion before grouping.

The new Rust class vectors exposed an additional parser defect. K refused
an unknown class before the last assignment. Rust deferred validation.
I reproduced the mismatch with the oracle before moving validation and
separating file lookup from class lookup. The audit now uses base 003's
unchanged text and radix sources for UTF-8, span comparison, substring
search, digit classification and decimal output. Counts still parse inside
the table grammar with checked overflow, and sorted insertion compares
borrowed file and item spans. A scalar-key sort would lose the four-part
order. The mutation runner edits temporary joins only.

A fresh Cargo run on Rust 1.100.1 initially reused the reference test
binary for a different workspace. Its compiled manifest directory still
pointed at ref/layout/unit, so the stock scan could not open layout/api.
Distinct target directories now separate the three workspaces, with
a new output root on every invocation. The first allocation fault probe
used two rows, which fit the runtime's inline storage. At 4,096 rows both
arenas allocate, exposing the second-allocation cleanup path to the test.

The [pinned samples](oracle/baseline-pinned.csv) are one invocation to
verify the replacement for BSD time. wait4 reports each child's maximum
RSS. On Darwin arm64 the median Rust and K times were 29,835,583 and
14,993,000 ns, with peak RSS medians of 2,342,912 and 2,097,152 bytes.
All five pairs matched the original checksum. The reviewer also found
that small accessors through the adapter cost much more than inline Rust
and that a four-million-row line could favor Rust. Neither workload is
represented by the direct 32-item baseline. This evidence makes no
shipping recommendation.

## Second review

A maximum initializer error and an inclusive upper guard can fail on
different lines of input. The smallest separating case has one zero-basis
item with a zero maximum in a one-count container. The reviewer's mutant
allocates the count above the maximum. The original K and both Rust rules
return zero. The recorder now includes this case and its translated
10-count version. A repeated valid table section similarly exercises the
file lookup independently of final class validation.

The Rust adapter now routes its value operations into K. A recording
Hasher lets the tests compare K's four-word hash against the field order
the Rust derives actually use. This checks every key field without
depending on the current standard library's choice of hash algorithm.
The outer Rust Hasher receives a single digest in the adapter. The
historical timings above describe direct arithmetic calls only.
