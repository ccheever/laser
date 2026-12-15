# SDUI wire audit response

## F1 — native geometry

The first committed regression set failed before the fix. For
`Sub(Ident("m"), Ident("i"))`, bold, size bits `0x418d609a`, Pilot
returned true and both native arms returned false. The Rust vector
requires width `0x41abb539` and second run x `0x4184219c`. With F2,
the focused run passed 9 of 11 tests. After both fixes it passed 11 of 11.

`math_layout.lsrk` binds arithmetic factors to typed f32 locals so native
multiplication rounds before the following addition. The rest of the
crate has no inline f32 literal arithmetic. `oracle/math.rs` records
the reported tree, indexed roots, scripts, delimiters, mixed matrices,
the size threshold and a maximum finite size. `sw_math_step` checks
run positions, metrics, rule points and text with both recorded and
built-in measurements. Only NaN results compare by class.

A later maximum-size mixed row exposed the remaining NaN sign difference.
`test_sw_math_40` failed on all three arms before the correction.
When two positive infinite dimensions are subtracted, the x86 Rust
reference produces the negative quiet NaN bits `0xffc00000`. K's float
conversion discards the sign. The encoding in `sw_shift` matches the
pinned host for this case. Round 2 covers the platform dependence of
NaN signs and payloads.

## F2 — checked encode precedence

Both profiles originally returned the wrong error in the three arms
for a 5,000-deep Unary(Neg) calc with either a 65-byte cell name or
five series. The preflight used the graph evaluator's 4,096-depth
guard. `sw_header_skip` now counts pending children and uses temporary
links in the typed input tape for interpolation lists. It restores the
links before encoding. The preflight can reach later count limits
without evaluating the calc. The ordinary encoder then checks the
earlier cell and the calc in wire order.

`test_sw_deep_0` checks BudgetExceeded in the four reported cases and
DepthExceeded in the two otherwise legal skeletons. The generator
verifies the repeated unary pairs before compacting them. K reconstructs
all 10,000 words. The graph evaluation limit stays in force.

## F3 — checkout independence

The scripts take the tool paths, build directories and reference from
the environment documented in README.md. Cargo runs offline and locked
with the environment's Rust 1.100.1. `check.sh` regenerates both the
binary observations and their K representation and checks them against
the repository. `check.sh k-only` also ran in a directory containing
just K, the order file, the shell entry point and the Python join driver.

The adapter extracts Rust types and original constants in its scratch
integration workspace. No K build extracts data from Rust. Rust owns
backing buffers, enum conversion and the reference budget's counter
storage. K computes the charges. A supplied custom measurer remains a
host callback. Constant reads in Rust cannot test K lookup tables, so
the 300 name and tag observations directly call the K functions.
The integration claim covers runtime use with std. It excludes Rust
const evaluation and no_std consumers.

## F4 — mutation results

`oracle/audit.py` reproduces each review edit separately. It requires a
named failing test for every mutation. The complete unmutated replay
runs on Pilot, optimized native, sanitized native and Wasm.

| Audit cases | Added or retained observation |
|---|---|
| M01–M05 | Depth chains across both limits, self and forward parents, 256 and 257 rows, infinite props and calc self-reference |
| M06–M07 | Four string bytes against three and four credits, oversized declared allocation relative to remaining bytes |
| M08–M10 | Flag 16, grid zero and keyword 64 in nonempty SIR1 |
| M11–M12 | Preset rule over the table count, stream prefixes one below, at and one above both profile limits |
| M13–M16 | 32 and 33 parts, 8 and 9 scans, noncanonical bool bytes, zero columns |
| M17–M21 | Oversized sandbox style and math blobs, 65 patches, checked sink 6, 256 and 257 byte titles |
| M22–M24 | Descending rule order, a trailing byte and duplicate emit keys |
| M25 | Private 66-slot storage distinguishes the 64-entry semantic cap from the usual 65-slot capacity check |
| M26–M28 | 65,536 and 65,537 byte vector declarations, event payloads through 4,097 bytes, 16 and 17 row values |

The separate kmutate sweep covered every file in `order`, including
both dependency snapshots. It used the default seed 1 and 40 edits
per file. The record-only types file had no candidates. For example,
from this directory run

```sh
kmutate codec.lsrk --root . --run 'python3 oracle/probe.py "sw_(codec|deep|bound)_"'
```

For the last math_layout sweep the same probe used `--native` to call
the joined tests through a Lean-checked development library. The probe
joins the selected tests and their dependencies in the copy
provided by kmutate. Use `sw_.*|base_.*|wire_.*` to run every group.
`oracle/kmutate.tsv` records 720 selections with zero-based character
offsets. Spaces in edits are escaped as `\s`. The recorded per-file passes reported
588 refusals, 3 timeouts and 129 survivors. The tool counts any
unsuccessful command as a refusal, including syntax errors. Three
decimal mutations turn signed exponents or padding lengths into huge
unsigned loop counts. The bounded repeat timed out on those three.
They are separate from the named test failures.

Each survivor was rebuilt against the extended tests with the probe's
`--native` option. 100 now fail named tests. One range mutation in
`sw_needs_storage` was previously outside the selected join. Its new
storage test pulls in the function and the compiler rejects `..<=`.
The other 28 have individual explanations in `mutation-survivors.tsv`,
including edits to assertions within the dependency snapshots. The
sweep samples paths and cannot establish exhaustive equivalence.

The last sweep also led to `test_sw_math_capacity`. A fraction with
two identifiers fits exactly 27 result words. With 26 words K refuses
before writing any result. This checks both rule sizing and the final
capacity guard.

## F5 — SIR1

`oracle/sir.rs` checks 662 style payloads through the unmodified Rust
first-party frame decoder. K runs the bounded SIR1 parser directly on
these payloads. The cases include selector flags, subscriptions and
indices, rank and order, property and value pairs, malformed lengths,
and 1,024 and 1,025 rules. M08, M09, M10 and M22 fail this group.

## F6 — Wasm stack

README.md and research.md document the two linker arguments for an
8 MiB stack. Default-stack graph and stream traps and incorrect math
answers remain a deployment hazard. The Wasm check exports and invokes
each local test with the larger stack.

## F7 — counts and capacities

The coverage rows use `wc -l` at the reference pin. They sum to
4,779 source lines and 803 test lines. The 88 three-arm tests comprise
60 vector batches, 21 private tests and seven vendored tests. Private
tests cover scratch exhaustion, malformed tapes, credit state, error
latching, snapshot and turn rejection, and untouched output prefixes.

The general frame batches still use bounded scratch. A dedicated group
decodes and re-encodes a 65,558-byte frame with a 65,536-byte vector
scene. Rust verifies the bytes before zero-run compression and K
compares the entire reconstructed frame. Stream replay uses 1 MiB
partial-frame storage. The maximum-length prefix cases test header
acceptance and incomplete finish, separately from complete frames.

## Round 2

### R2-1 — custom measurer NaNs

The reviewer's two-identifier row at 17 pt failed the original bitwise
comparison with `FAIL test_sw_math_160`. The seven new vectors override
the width of “i” and keep proportional measurements for “m”. They include
`0x7fc00000`, `0xffc00000` and `0x7fc00001`, positive infinity, both zeros
and −1. The input triples retain their original bits. The Rust recorder
stores one canonical word for NaN geometry so regeneration is portable.
K replay and the native comparison require both values to be NaN in
that case. All other results compare bit for bit. `test_sw_math_guard`
also checks that infinity cannot match NaN in either direction and that
the two zeros remain distinct. README.md and the math coverage row now
state the sign and payload limitation.

### R2-2 — header preflight restoration

The previous codec replay accepted N2, which leaves interpolation progress
in the high half of the count word. `sw_restored` now rereads the original
tape and compares all 64 bits of every word after each checked frame
encode, even on rejection. Two new nested interpolation frames have
2 and 33 outer parts. Rust accepts the first and rejects the second.
Replacing the restoration with `d[head+1]=d[head+1]` now fails
`test_sw_codec_120`, `test_sw_codec_360` and `test_sw_codec_440` on all
three arms. `oracle/mutate.py` runs N2 on every full check. The test
coverage row now lists both K test files alongside the replay driver.

## Verification

The clean archive rerun used compiler `378c10b8` and Exact3 `fa6a2bcc`.
It regenerated all 2,571 observations, passed 88 of 88 three-arm tests
and 81 of 81 local Wasm tests, and refused all 49 specified edits.
Six reference tests and six additional native comparison groups passed.
Integration passed six wire and 17 host tests. The standalone K-only
run passed 88 of 88 and Lean verification. See [evidence.json](evidence.json)
for the full run and [coverage.csv](coverage.csv) for the row assignments.
