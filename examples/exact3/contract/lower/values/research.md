# What the values port established

## Scope and ownership

The assignment covers nine source files and one Rust test file. The
implementation has 17 K files. There is no Rust input to the K join.
The driver imports the frozen declarations in types.lsrk and joins
functions in the lead's order. The aggregate and standalone programs
use the same production bodies. In standalone mode the program takes
the three host-property helpers it needs from params. The rest of the
prefix comes from foundation, tags, locales and the lead's copies of
base, syntax, kernel schema and num.

K owns spelling and grammar choice, computed string-arm lookup, lexical
links and memoization, transform composition, overflow pair order and
uncertainty, field placement, replacement text and refusal decisions.
The borrowed projections and their lifetimes are described in
[the interface](README.md) and [the handoff](NOTES.md). K uses caller
storage for variable-sized work, including four scratch words per
computed-arm node. A failed rewrite leaves the input generation intact.
The overflow caller can retry capacity failure with more scratch.

Local helpers include formatting in format.lsrk, numeric sign and whole
integer checks in literals.lsrk, CSS suffix handling in containment.lsrk
and track token boundaries in style_syntax.lsrk. The safe-area, detent
and image-edge checks in admission.lsrk and style_checks.lsrk use local
names for the schema rules absent from the joined subset. The lead
supplies the shared numeric reader and writer. No platform math function
is needed here.

## Evidence and limits

The scratch oracle adds observers to a copy of the pinned workspace.
It keeps the original functions and includes the three original
values/tests.rs cases. They issue five arm queries. Three more
cover a successful match binding, typed arms and lexical shadowing.
Comparisons include the offending span and actual visit count. The new capture also borrows the original
overflow case sequence for order checks. The 2,910 rows cover 24
families. A dash denotes an empty byte string in a hex column.
The 22 extra observations in oracle/bindings.txt check adapter
paths that can otherwise return the right default by accident.

The stock suites run first against the replacement modules, with no
generated comparison bodies installed. The driver then replays the
private observers through that adapter and checks both files byte for
byte. It runs each binding bypass in its own process after a clean
control. A skipped call must be reached and cause a mismatch or a
failing test. Some bindings are reached only by the additional probes.
The two suite traces in evidence.json describe actual stock coverage.

The generated native test uses a deterministic grammar with repetition.
Each iteration checks 23 entries, including style admission on a rotation
of 15 rows, prop admission on five props, choice transforms, two ARIA
helpers and constant templates. The
separate optimized target-name comparison has its own seed. A million
iterations per entry does not imply a million distinct values or full
branch coverage. Generated Rust free functions are installed only after
the stock runs. They can share providers with the replacement code.
The committed vectors independently check against the original workspace
and run on the three K engines and Wasm. The native and Wasm test count
includes schema tests and private checks as well as vector batches.

The integrated caller still uses Rust for the other groups and crates.
Pure type projections can infer unused leaves eagerly. This matters for
cost even when the K visit count matches. The parent will have to supply
the corresponding checked generation and producer replies. No performance
claim extends to whole-program lowering.

## Faults and friction

The first mutation passes missed a successful match binding, malformed
attribute ranges, the two gap rows and the exact lower bound of one for
orphans and widows. Added probes retain all original cases. The style probes cover mixed clearing replies, an unknown transition
property and an out-of-range diagnostic opcode. The private
role test checks an empty edit even when the caller ignores its bytes.
The seeded kmutate sample is three faults per source with seed 41.
The wider default-seed sweep uses 40 faults per file. It compiles the
mutated copy with the joined dependencies and runs a native main that
requires success from each selected test. The driver follows references
from tests to the file inside the selected vector families and includes
the boundary tests. The unchanged copy must pass first. Reasons for
equivalent changes appear in [the ledger](mutation-survivors.tsv).
This is a sample of the mutation space. Bypass tests check that a
binding matters, without proving every branch within it.

A nested transform scan needed separate argument and function scanners
for Lean to certify the loop boundaries. On Darwin the system linker
handled the installed SDK where ld64.lld rejected its TAPI file. The
driver changes the linker choice for laser test only. The lane report
records earlier failures and their output. Residual sites retain runtime
checks. Shared declaration imports avoided a second copy of the lead's
records. The group still joins function definitions for cross-file calls.

## Target-name baseline

[Raw paired samples](oracle/bench.log) came from `./check.sh bench`.
The benchmark validates one million generated inputs, then repeats the
first 4,096 names 128 times per timed sample. Eight pairs alternate
which implementation runs first. Each side accepted 283,776 out of
524,288. Median Rust time was 2.934 ms (178.7 million calls per second)
and median K time was 22.076 ms (23.75 million calls per second).
The K path was about 7.5 times slower here. It includes a binding call
and UTF-8 validation on each typed Rust string. Combined peak resident
memory was 2,572,288 bytes. It cannot be assigned to either side.
These are initial shared-machine measurements of one predicate.

A [repeat from the clean archive](oracle/bench-portable.log) used
the portable RSS collector and compiler 335a4d45. It measured median
Rust 2.779 ms and K 18.175 ms for the same work, a 6.5× ratio, with
2,621,440 bytes of combined peak RSS. Both runs took place on a shared host.

## Integration checks beyond the replay

The regular contract-lower invocation exercised all 13 original tests
in these files, six in edits, four in overflow and three in values.
All passed. The three ignored tests in the wider crate are full-width
operand checks. I ran the same operand_limits binary from the adapted
stock suite separately with `--ignored --test-threads=1`. All three
passed. [Their log](oracle/operand-limits.log) is separate from the
default suite counts. The joined parent module with 288 sources verified
with Lean at integration commit b6a8643bd. It certified 15,681 of
25,113 sites. The parent inventory projection returns 186 distinct
paths and one row for each assigned file. Its separate status check
stops on termination.rs, which the term group marks partial while the
parent marks that group done.

## Audit results

The initial wider sample missed malformed graphs, nested glass-group
initializers, exact buffer sizes, implicit flex components and refusal
priority. New checks include a stale scratch slot beyond the last
node, invalid UTF-8 before a fast path, exact and short work arrays,
u32 shift overflow, type mismatch after a valid detent, and a failed
grouped-metric debug assertion. The observer compares the panic text
from Rust with the message K returns to the adapter. Lengths and
ordinals use checked conversion. The ABI wrappers also check slice
lengths before calling K. The two nonliteral eq_at needles are the
two- and four-byte style row sets. Each comparison checks the shape
before indexing. The only f32 conversion is a finite-range check.

The [independent audit response](AUDIT-RESPONSE.md) records the
retained-body negative control and paired fixed vectors. The update
preserves all 2,888 earlier observations and adds 22. The [wider
sample](mutation-audit.json) ran on all 17 implementation files with
compiler 335a4d45. It rejected 671 of 680 seeded faults, with nine
equivalent changes and no timeout. The new projection also passed the
native comparison across 4,296,015,881 repeated literal bytes. This
does not establish support for a single physical slice over u32::MAX.

The Rust-free run with RUST_TREE and EXACT3_BASE unset passed all 285
tests on optimized native, ASan/UBSan, Pilot and Wasm. Its production,
parity and Wasm source files match the ones in the full run from an
archive of e4faa5b04 under a path with spaces. Both ran on macOS arm64.
The earlier Linux audit reproduced the previous counts but the shared
compiler changed before it could publish evidence. Linux has not been
rerun here on the new pin.

The standalone join certified 2,708 of 4,059 sites with Lean and kept
1,351 runtime checks. The three-arm runs rejected all 24 directed
faults, including the percentage, perspective, signed-number and metric
kind edits. Each fails its intended test.

The adapted crate passed 205 active tests and exact-core-eval passed 25.
Both suites reached K prop validation. The two captures matched byte for
byte, and every one of 64 binding bypasses spoiled the result. The
seed-41 sample rejected 50 of 51 changes. Its only survivor is the
equivalent empty numeric prefix before the px suffix. There were no
timeouts in either mutation sweep.

All 24 million generated comparisons matched. The clean archive retained
the same contents and modes across 51,341 files and symlinks. The
[recorded evidence](evidence.json) includes the live compiler digest,
the count of logical bytes in the large iterator and the measured
results for each generated parser.
