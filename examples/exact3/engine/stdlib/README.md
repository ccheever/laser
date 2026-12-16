# Plan-free roster

| Rust interface | K counterpart | State and owner |
|---|---|---|
| number, js_round, js_max, js_min | stdlib_round, stdlib_max, stdlib_min | K binary64 arithmetic with raw bits at the boundary |
| parse_number | stdlib_parse_number | K decimal accumulator, stack limbs and optional result |
| at_index, range_count | stdlib_at_index, stdlib_range_count | K returns value and status, including nonfinite error |
| text, is_js_space, length, trim | stdlib_space, stdlib_length, stdlib_trim | K validates UTF-8 and returns offsets into the input or UTF-16 units |
| lowercase_bounded, uppercase_bounded | stdlib_case | K Unicode tables, context and size preflight before publication |
| time, iso_date, iso_day, calendar_diff | stdlib_iso_date, stdlib_iso_day, stdlib_calendar_diff | K checks calendar fields and returns signed values |
| wall_ms, format_time | stdlib_wall_ms, stdlib_format_time | K clips and shifts time, allocates the formatted prefix |

The caller lends input and result storage for one call. K owns temporary values,
all sizing decisions and rejection. The oracle directory contains test scaffolding.

## Arithmetic trials

[EXPORTS.md](EXPORTS.md) lists the stable interfaces in
[shared/stdlib_trials.lsrk](shared/stdlib_trials.lsrk). The combined
operation takes binary64 words and three borrowed byte slices. It returns
the six arithmetic results that semantics/difftest needs, with independent
numeral and date failure handling. The shared file includes its private
dependencies. Copy it as a single sibling module.

## Reproduction and ABI

Run `./check.sh k` here to verify and build committed K without a Rust
tree. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
to absolute paths. Set K_PIN or LASER_PIN to the compiler commit for
sweep verification. Use clang and Node on PATH. Wasm linking and execution
require wasm-ld. Both targets undergo Lean verification even if it is absent.

For `./check.sh` also set RUST_TREE to the Exact3 pin and provide Rust
1.100.1, Cargo with a populated offline cache, Python 3, Git and llvm-ar.
The driver honors CARGO_HOME or uses Cargo's default. It creates private
workspaces under CARGO_TARGET_DIR/exact3-check, resolves the package
subset offline and builds with --offline --locked. It rewrites evidence.json.
Run `./check.sh bench` for paired samples. Shared drivers live under
engine/wire/oracle relative to examples/exact3.

Snapshot 007 supplies both Unicode 18.0.0 case and context tables.
The join uses vendor/base/text.lsrk unchanged. The adapter supplies Rust
slices and materializes returned strings for contract-types. The native
comparison checks whitespace and both mappings for every Unicode scalar.
It checks floating results by bits, including signed zero. Per R4, NaNs
are compared by class. Every float position receives both zeros, both
infinities, NaN and both signs of the least positive subnormal.

The input and output unsigned words hold binary64 bits. Count status 1
means invalid or absent and 2 indicates nonfinite range input or short
case storage. The latter returns the required size after preflight. A
zero day, -2147483648 day count or difference and canonical NaN wall time
denote invalid results. Invalid formatted time is empty. Length 9 means
short format storage. The caller can release buffers on return. Keep
1 MiB of Wasm stack for the full fixture build.

## Scaffolding

The local oracle has 1,617 lines including vectors, manifests and test
drivers. A further 84 lines under oracle/adapter provide integration
scaffolding. Both counts exclude ported code. Shared drivers are counted
once under wire. See [the audit response](AUDIT-RESPONSE.md) for limits.
