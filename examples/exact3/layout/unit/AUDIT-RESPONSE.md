# Response to the independent layout/unit audit

The review found no arithmetic disagreement in the unmodified implementation.
The regression suite below covers the nine accepted mutations and the
thirteen previously caught only by the native differential or workspace
scan. [Evidence](evidence.json) records the checks. The integration scope
is the default Rust suites. The extra ignored workspace test still fails.

## F1. Portable build, reference and benchmark

`check.sh` takes its tools, trees, pin strings and output roots from the
environment. The scripts no longer source a lane file. Native shared
libraries use position-independent objects and `-shared`. The Wasm build
uses `LASER_WASM_CC` or discovers a clang with the wasm32 target. The
benchmark collects each child's RSS with wait4 and converts Linux KiB to
bytes. Each run takes fresh source copies. Separate target directories
prevent a compiled-in CARGO_MANIFEST_DIR from pointing at an earlier copy.

I exported just the crate from Git to a directory containing a space and
invoked the script from its parent with the lane and KPORT variables unset.
The full check started with empty Cargo and Laser output directories.
`bash check.sh k` also ran with RUST_TREE and the revision variables unset.
The conversion table is committed K. The full check regenerates and compares
the [committed edge fixture](oracle/edges.lsrk). The solver and scanner build
without the oracle. The [portable benchmark](oracle/baseline-pinned.csv)
ran once. These runs used Darwin arm64. Linux execution awaits the rerun
on the reviewer's host.

## F2. Upper factor weight

`review_edges` in [record.rs](oracle/record.rs) obtains Rust's ordered
outputs and diagnostics for both policies. The truncating cases include
3 with [1048576, 524288] giving [2, 1] and 1048577 with [infinity, 1,
negative infinity] giving [1048576, 1, 0]. The m34 mutation subtracts one
from the upper weight and fails the replay.

## F3. Exact conversion capacity

Opcode 23 now lends exactly the Rust text length for all eleven rows and
compares every byte. `test_lu_conversion_capacity` checks refusal and
unchanged guards at 35 bytes, followed by a successful 36-byte delivery
for row zero. The m22 mutation refuses the exact fit and fails.

## F4. Malformed text and truncated scalars

K uses the unchanged base 003 text implementation. The Rust recorder
supplies 30 decoder inputs and `str::from_utf8` verdicts. All three builds
exercise them, including ED A0 80, F4 90 80 80, E0 80 80, F5 80 80 80
and incomplete prefixes at end of input. The native driver also inserts
29 into comments in an otherwise valid package. NUL is tested directly
because it separates bundle fields. The a1 through a4 and a8 mutations
target the corresponding branches of the build copy of base_scalar.

## F5. Boundaries on optimized native, sanitizers and Pilot

The arithmetic recorder, exact-size replay, K-only checks and audit
recorder feed `laser test`. The [mutation runner](oracle/mutations.py)
first runs an unmodified control. A failed compile alone never counts.

| Mutation | Regression |
|---|---|
| m01, m02 | Raw thresholds 2147483648 and -2147483649 with checked and saturating conversion |
| m15 | Largest positive total times weights 8193 and 2^-20, crossing a 64-bit product |
| m16, m17 | Negative fractional shrink and a half-weight share from 10,000,000 |
| m18 | Equal container and hypothetical size with different factor diagnostics |
| m19, m36 | Negative target below i32 range next to a frozen maximum, and both one-past-maximum cases from round 2 |
| m23 | Rust panics for zero and negative scales, mapped to K validity zero for edge and span |
| m29, m30 | Positive 2^63 quotient and an end one count below i64::MIN |
| m32 | Three rounds with maxima 35 and 10 around a minimum of 80. A stale violation freezes the first row too early |
| a6 | Inspect two equal-kind sites in reverse line order before grouping hides order |
| m27 | Direct private pool test with opposing initial and remaining space signs. No claim that the public loop produces this state |
| a7 | Rust table vectors for missing, unknown, valid and overwritten classes |

The a7 investigation exposed a real difference. Rust keeps the last class
assignment. The old K rejected an unknown value immediately even when a
later valid assignment replaced it. Adding the Rust vectors first produced
48 passes and one failure. K now checks duplicate file names independently
of class, then validates the final class. The same 49 cases passed before
adding the decoder and ordering checks. A final unknown class now reaches
the bound tested by a7.

The native [allocation test](oracle/alloc.c) additionally denies each of
the three arena allocations, including the second flex allocation. It
checks live allocation counts, every output sentinel and a successful retry.

## F6. File accounting

[Coverage](coverage.csv) uses newline counts from the pinned files. Both
tests are replayed. The two library files and the example account for 539
complete lines. The two test files account for 1,423 replayed lines.
Rung 3 covers 864 lines and rung 2 covers 1,098. There is no rung 4 claim.

## F7. Value semantics and adapter ownership

The [README](README.md) identifies exactly which derives the Rust adapter
uses, its eight lost const functions, and the K equivalents. K exposes
signed ordering, equality, default values, field projections and a seeded
key hash. `test_lu_value_keys` checks field order, extremes, tag identity,
inactive payloads and hash consistency. Mutations target each. Round 2 adds a direct comparison of runtime adapter calls
with the original Rust derives, detailed below.

## F8. Pinned evidence

The full check queries `rustc --version` and checks the version against
RUST_TREE's rust-toolchain.toml. The current K pin comes from the
compiler pin file when available, then from the environment. The audit hash covers the actual byte stream,
including toolchain-dependent spans in the seed's compiler dump. This
host's dump contains absolute Rust standard library source paths. Raw
hash equality across hosts is outside the claim. The full workspace
comparison uses the Rust report generated on the same host. Rust 1.100.1
still reports five findings. The exact diagnostics and Cargo exit 101
are retained under ignored_audit in the evidence.

## F9. Wasm capacity

[wasm.js](oracle/wasm.js) calls both distribution entry points under both
rules at 0, 1, 4,095, 4,096 and 4,097 rows. With equal weights and a total
equal to the length, each fitting row must receive one. The driver checks
the entire output, unused tail and guard word, including no writes on
oversize status 8. This gives 20 boundary checks in addition to the
exported K tests.

## Round 2

### F5. The reviewer's m36

The earlier maximum initializer mutant exercised a different branch. The
[runner](oracle/mutations.py) retains it and now changes the actual upper
guard from `change<as_i64(item.upper)-%base` to
`change<=as_i64(item.upper)-%base+%1`. Under each distribution rule the
[recorder](oracle/record.rs) gives a zero-basis, zero-minimum item unit
grow and shrink weights. Container 11 with maximum 10 must yield 10 and
container 1 with maximum 0 must yield 0. The committed Rust vectors check
both answers on the three K builds.

### F7. Derived value operations

The [generator](oracle/adapter/generate.py) removes the original trait
derives except for copying, cloning and the Debug cases in the README.
The adapter uses K keys for equality, hashing and field projection, K
signed order for all three scalar types and K defaults for all eight
defaultable types. The Available helpers flatten the nested tag at the ABI.
Nine [tests](oracle/traits.rs) compare the adapter with the pinned package
in one executable. This includes signed extrema, changing one geometry
field at a time, all tags, defaults, and regular and alternate Debug.
The hash reference folds the stock Rust field writes independently
according to the [K key convention](README.md#values-and-derived-traits).
Rust retains the formatter and the outer Hasher. The adapter writes one
digest, so Rust's byte stream and arbitrary final hashes can change.

### F10. A file listed twice

[The recorder](oracle/audit_record.rs) repeats a valid section in a small
table and appends it to the entire stock table. Both Rust results must be
`layout/unit/src/lib.rs: listed twice`. Mutation n6 removes the lookup
from the refusal condition. The recorded table cases exercise it on all
three builds. The [native check](oracle/audit.py) also requires status 2
with no output for the repeated stock section.

### Coverage, F11 and E1

The library row now names `wasm_runtime.lsrk`, which implements the wide
product. The coverage totals and rungs are unchanged. F11 describes a
NaN sign difference between evaluation contexts. The recorder uses
runtime inputs and makes no cross-host NaN-bit guarantee. For E1 the
compiler pin file takes precedence when available and the evidence writer
checks it again before writing results.

### Mutation sweep

For each local implementation module I ran the following command with
the corresponding suite and an output path outside the copy.

```bash
kmutate "$file" --root . --jobs 3 --run "python3 oracle/sweep.py $suite" --out "$tsv"
```

Use `core` for types, lib, distribution, seeded_float_sum and wasm_runtime.
Use `audit` for audit_text, audit_source, audit_typed, audit_table,
audit_output and unit_throughout. The driver builds native K from the
current copy and checks committed Rust vectors and local assertions.
The audit driver also bounds individual local arenas to one record in
test copies so failures in collecting names or sites are observable.
The vendored base snapshot is unchanged. Its decoder and comparator are
also exercised by the named mutation suite.

The sweep sampled 40 edits in each of eight modules, 12 in the seeded
example and eight in the Wasm helper. The declarations in types had no
candidate edits. Of 340 edits, 119 survived the initial commands.
I reran the affected lines in scratch copies with additional assertions,
including both positions for repeated operators. The new tests distinguish
108 of those 119 edits. The remaining 11 are listed individually below.

Follow-up tests cover signed zero, unequal buffers, a
partially growing item beside an overlarge basis, every conversion row,
span boundaries, source scope, typed operands, inventory ordering and
refusals during output. [Survivors](mutation-survivors.tsv) gives the
equivalence argument for each remaining edit.

### Final verification

On Darwin arm64 with Rust 1.100.1 and compiler pin 378c10b8, both
`bash check.sh` and `bash check.sh k` passed. The latter ran with Rust
tree and pin variables unset. [Evidence](evidence.json) records 24 local,
73 replay and 94 audit groups on each of three builds, 68 refused named
mutations, 9 trait comparisons, 136 integrated passes and 4 ignored tests.
The separate ignored Rust workspace run exited 101. All 1,789 report
lines matched, including the five findings. The repository's 60-second
`npm run check` timed out twice in reference validation. Its four commands
passed separately, including 22 regression tests and 1,497 references.
