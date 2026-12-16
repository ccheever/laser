# Roster study

## Shared trials for semantics/difftest

The caller stores arithmetic operands as binary64 words in DtArithmeticCase.
Its numeral and dates are handles that only it can resolve. stdlib_trial
borrows the resolved bytes and returns a flat row. Calendar failure is
independent of numeric failure. The aggregate applies the same canonical
NaN rule as arith.rs. The existing one-operation rounding entry continues
to preserve its input NaN bits.

The distribution includes only the required K bodies and their private
dependencies. oracle/publish.py packages the decimal path from exact-num,
base_scalar from snapshot 007 and the local operations. The check compares
the result with the committed file, freezes the public declarations against
EXPORTS.md and runs the consumer in oracle/import_trial.lsrk separately.
No Unicode case tables, Rust adapter or generator are needed by the consumer.

The Rust harness streams the pinned arith.rs case generator with seed 717.
It retains RNG order, including draws for fields outside this interface.
For one million rows the six outputs agree with the original stdlib,
including 803,643 successfully parsed numerals, 612,563 valid date pairs
and numerals up to 71,007 bytes. The trial implementation refused all
six faults offered by kmutate. The existing Rust coverage counts do not
include the downstream 608-line file.

## Update 7

Snapshot 007 contains BASE_PAIRS and BASE_CONTEXT byte for byte as
generated locally for Unicode 18. Removed the duplicate tables and the
join override. Kept the two old snapshot tests in oracle/base_tests.lsrk.
The independent generator oracle/unicode.py accepts a local UCD directory.
The current harness compares 13 results for one million seeded rows and
the 49 ordered pairs of seven floating point edge values. Signed zeros
are distinct and NaNs compare by class. A separate reference test
exercises all 15 bindings and runs again for each forced adapter failure.
The samples below are the original one-time baseline.

## Audit revision

The [audit response](AUDIT-RESPONSE.md) describes an earlier revision.
See evidence.json for current counts and toolchains. The earliest
experiments below did not record the Rust compiler version.
The timing samples predate the audit fixes and do not measure them.

## Earlier experiments

Local decimal.lsrk adapts examples/decimal for the exact-num input path.
It retains 800 digits plus sticky state and lets the exponent grow beyond
the input length before clipping. That avoids allocating a shortened
string. K handles small integer output, truncation, floor and remainder
in place of exact-num and libm. The time domain bounds whole-day products.
The local UTF-8 reader duplicates the wire helper. Node supplies static
Unicode 17 data at build time, including Cased and Case_Ignorable.
K performs searches, full mappings, final sigma and output preflight.
The baseline will compare 100,000 parse_number calls per sample on four
literals, alternating order over five pairs after warmup. Compare bits and
report separate peak RSS. No performance conclusion about the full engine.

All 11 tests passed on the three arms and Wasm with 278/448 sites
approved per target, 170 residual. All 18 mutations failed. Rust matched
20,000 seeded rows, both case mappings and space checks over 1,112,064
scalars. Initial paired nanoseconds for Rust and K follow.

    73406708 54355291
    67473625 53378208
    70067542 50682334
    72070959 51858416
    72479250 47656000

Peak RSS was 2,490,368 and 2,129,920 bytes. The checksum was
13391066208533121968. K won these isolated pairs. No integrated claim.

## Replay checkpoint

The merged base and num code at ede7efbc replaces the local tables, UTF-8
reader and decimal core. Both copies are unchanged. The remaining K
preflight preserves no writes on refusal. The long numeral path computes
the place directly and calls num_decimal_slow. The Rust collector runs
all nine original tests with recording functions. The 166 generated
comparisons include seeded and boundary rows. The initial Wasm run
returned "Error: laser_test_stdlib_seed status 0" after the 65,545-byte
test array overran the default stack. A 1 MiB linker stack fixed that
sequence. The first integration missed kernel/tables/schema.json
("read the kernel node schema: Os { code: 2, kind: NotFound, message:
\"No such file or directory\" }"). Exposing that input restored the build.
See evidence.json for the 23 tests including two from base, 18 rejected
mutations and 87 integrated tests. The dependent exercises js_round.
No dependent coverage of the remaining operations is inferred.

The single check.sh bench run after vendoring gave these Rust/K pairs
in ns with the same checksum. Process RSS was 2539520/2146304 bytes.

    95297125 71267625
    98176583 66135959
    92517291 65996875
    94697250 66763250
    100371750 63659250

At dc92ac9b the native flat-record import can express the declarations,
but exported results still use records, stdlib_at_index uses standalone
usize, and tests join Wasm too. No duplicated declarations to remove.
During a rerun the shared driver changed while Bash was reading it.
The tests had exited successfully when Bash reported "integrate.sh:
line 49: syntax error near unexpected token &". Discarded that run and
restarted with a stable script.
