# Entry observations

The keyed reveal test supplies Inline, Defs and Frames. The first
differential checks those tier decisions and the default. It does
not infer any result about expanded nodes. A Cargo JSON list of
rlibs alone missed proc macro dependencies (E0463). Searching the
pinned toolchain's per-package output directories fixed the link.

For the baseline use package line lookup over seeded u32 values and
the band edges. Compare release Rust and K including the generated
ABI, alternating order, keep every elapsed time and checksum, and
measure process peak RSS. No speed claim from a shared machine.

The original cx.rs compiles inside a private probe with numbered payloads
for otherwise private fields. Each of 16 option combinations transfers
six fields twice. K uses the frozen sibling records and distinguishes
an absent icon observer from one with no recorded paths. These probes
exercise handle movement, not the contents of a design. The ABI needs
two disjoint slices to expose both sides of the transfer.

## Checked job and element state

The lead's group assembler supplies the canonical declaration bodies.
A small replay selects their transitive names and imports the original
types.lsrk as a sibling. This keeps private helpers in one compilation
unit. The input vendor tree is shared with the lead. The base text,
fields, radix, cursor, table and libm remainder files compare byte for
byte with snapshot 007. No local dependency fork or new base primitive
was needed. Neither example owner needed copying. The entry work stack
uses the same reserve-before-change discipline as Directory and LayoutGraph.

The job tests build a checked file lease, request the actual builder
interface, stop at a retention, view or refusal boundary, and return the
loans. Stale and duplicate completions, a pending body, cancellation and
unsealed publication are negative cases. The tests do not supply a
synthetic successful element dispatch. A private element stack holds
all twelve changed fields. A failed push does not update the current
parent. Property and style bindings use cl_bind_push with the Plan cell
budget. The first test mistakenly supplied three cells to a four-cell
row. All three builds refused that append. The test retains the short
loan as a failure case and separately checks two complete rows.

## Timing

[Raw samples](oracle/bench.csv) use 1,048,576 calls per sample. On this
Linux x86-64 machine the median release Rust call batch took 1,772,851
ns and K through the generated ABI took 2,054,224 ns. The Rust control
is a third measurement in each row. Peak RSS for the combined process
was 81,120 KiB. That includes process startup and both implementations.
The input vector contains 16,384 u32 values. Neither lookup allocates.
The baseline covers package_line alone. It does not measure a full
lowering or separate ABI overhead. This sample favors Rust.

## Differential and integration boundaries

On the frozen lead order, 106 rows from the pinned Rust public API
and the context probe produce 79 distinct replay inputs. Private cases
cover the job protocol, binding capacity, restore points and other
misuse. The 94 cases passed optimized native code, sanitizer, Pilot and
Wasm. The reachable entry module has 235 of 334 sites certified by Lean,
leaving 99 runtime checks. The module includes shared work. The portable
claims do not prove semantic agreement with the Rust reference.

The [fixture capture](oracle/fixtures.tsv) is from a scratch copy of
the original application tests. It retains 626 input records and 485
lowering outcomes across 34 cases. Some cases never call lowering.
The adapter passes arguments through the generated ABI at runtime.
Plan digests, diagnostics and the other captured results are compared
byte for byte. The original Rust tests run separately without trace
edits to their bodies. Handwritten Rust still constructs the syntax
and checked file, walks nodes, runs the builder and holds typed payloads.
A returned site flag covers its presence only. Only the decisions in
the [entry ABI](README.md) receive integrated credit.

The first sweep left eight survivors. Of these, three exposed missing
coverage of invalid publication. The additional test closes the lease
before a merge and checks the caller's untouched order buffer. It then
tries a short diagnostic, checks the live builder and retries with the
complete row. The [survivor table](mutation-survivors.tsv) records two
redundant flag masks and three redundant preconditions. The bound on
the sample is 40 faults per production file. The [archive](oracle/sweep.json)
binds the shared prefix, types, cases, production bodies, checker and
compiler to the campaign. The explicit test mutations still run every
time. These are sample results and leave untested mutants possible.

## Failures and changes

* The first direct rustc link produced E0463, `can't find crate for
  contract_lower`. The driver now uses Cargo's dependency directories
  including build outputs.
* The two archives initially failed with `rust-lld: error: duplicate
  symbol: laser_base_compare` and the same for base_scalar, base_validate,
  base_reserve and base_append. Keep only the entry archive's base exports.
* A missing shared function produced `[LSR0102] Error line 364:5
  (13201..13377): unknown K function` for cl_put. It is now selected
  from the same unaltered join as the other functions.
* The binding test returned false on all three arms for a short budget.
  Its refusal case and the successful round trip are separate assertions.
  The private test also had an `expected binding name` error for the
  reserved word out and an `unknown identifier` error for i. The fixed
  loop uses an explicit binding.
* The first integrated check stopped with `FileNotFoundError: [Errno 2]
  No such file or directory` for mutation-survivors.tsv while the first
  sweep was under review. The inventory now records the five equivalents.
* The 642-file aggregate check failed with eight LSR0102 diagnostics.
  [Full output](oracle/combined-failure.log) and the [lead request](NOTES.md)
  identify the missing collections imports. The lead owns the aggregate
  source assembly. The group's reachable entry library builds independently.

## Constant compatibility

The separate [constant capture](oracle/constants.tsv) holds the graph
bytes, source expression and expected string from main_constant.rs for
each of 1,963 generated inputs. A minus sign denotes None. A leading
plus denotes a present value in hexadecimal, including the empty
string. The styles adapter projects the syntax and links called
functions through K. The test-local evaluator supplies the independent
answers. The unmodified compatibility test exercises the same inputs
again in the integrated library.

The direct replay runs 31 batches in optimized native code, sanitizer,
Pilot and Wasm. The first three arms passed before the initial Wasm build
reported `stack frame size (262176) exceeds limit (65536) in
'laser_test_cl_entry_constants_1920'`. The last batch includes the
repeated string doubling cases. Its test buffer is 256 KiB. Passing
`--wasm-ld-arg=-zstack-size=524288` to the test build preserved all
inputs and all 31 batches passed. This is a test stack setting only.

The collections parent helper supplies the seven missing names but
[exposes two collisions](oracle/collections-failure.log) on its own.
The function bodies match after normalizing the private params prefix.
The scratch test qualifies the two private declarations and four calls
in params before staging the helper. No shared source has been edited.
The test-only overlay reports a dead-code warning for the unused
`Reply::limit` helper in the borrowed adapter. The instrumented tier
fixture also leaves the original `lower_at_tier` import unused.

## Results and coverage

On Exact3 fa6a2bcc with Laser 3214567e and rustc 1.100.1, the reference
and the disposable adapter both passed 205 contract-lower tests with
three ignored and 177 exact-engine-origin tests with two ignored.
The two integrated suites called the K preparation, revisit and finish
functions on 791 and 332 lowerings respectively. The unmodified support
test reported zero mismatches. Both fixture files matched the committed
SHA-256 in [evidence.json](evidence.json). Only after the ordinary
suites had completed did the harness append a separate control test.
It passed normally and rejected 30 skipped or substituted replies
across 15 ABI functions, including less common package and capture
operations. The ordinary suites alone do not exercise every ABI call.

The entry tests rejected 15 explicit changes. The independent sampled
sweep rejected 206 of 211 changes with no timeouts. Its five equivalent
changes are reviewed above. The three source rows remain partial at
rung 3 for the integrated paths only. The three support test files
are replayed at rung 3. Five cross-cutting test files stay at rung 0
until the missing producers in [NOTES.md](NOTES.md) can supply all
their inputs and outputs through K. No complete source row is claimed.

The separate [join probe](oracle/join_probe.py) reproduced the
three-module scratch assembly exactly. Lean verified the portable
claims and postconditions, certifying 36,711 of 58,388 sites. The
[probe report](oracle/join_probe.json) records 21,677 residual sites,
the three hashes and both pins. This experiment checks the corrected
assembly. The lead's existing driver still lacks that assembly step.
A fresh `./check.sh` reproduced both evidence files byte for byte.
