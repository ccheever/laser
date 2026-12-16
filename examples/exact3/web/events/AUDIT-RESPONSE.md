# Web events audit response, round 2

The reviewer tested 31a620780c on compiler 3214567e. The accepted
mutations concerned the evidence for web/src/events.rs. No original
Rust result differed from the unmodified K in that audit. The four
previously confirmed sources retained their classifications. The
[earlier response](AUDIT-RESPONSE-1.md) records round 1.

## F1. Census joins the real provider

The old one-argument call failed after the provider added a program
parameter. Passing the program alone left two public definitions of
base_quote. Even separate modules reproduced LSR0203 in a trial here.

oracle/census.py reads the provider's ordered production files and
calls stage_records(work, program). It checks the staging signature
and the complete signatures of web_census_repeated, web_census_take
and web_census_expression. It verifies the inlined writer against
the vendored JSON function before routing both callers to that one
definition. The stage records the assembled source digest and the
staged dependency hashes in [census.json](census.json).

Run `./check.sh census`. The repeated focus admission and command
site tests execute the sibling's K on native, sanitized native, Pilot
and wasm32. Neither test depends on a substitute provider.

## F2. Runtime, row clicks and control audit

The old vectors missed eight of the ten seeded changes. The Rust
harvest now produces 2,085 ordinary vectors and 42 more in a second
Cargo build with EXACT_CONTROL_AUDIT=1. All previous vectors remain.
The 42 comprise 32 argument and ten runtime cases. The row click is
the exact substring inserted by Rust row_wire, located by rendering
the same template with a unique marker. The test does not reproduce
the attachment condition. The combined [vectors](oracle/vectors.jsonl)
include 45 runtime and 69 click results, of which 35 are row clicks.
The focused replay passed all 117 cases in a fresh export. Applying
M3, M4, M5, M6, M9 and M10 together failed test_web_events_1056,
the plain Blur case.

| Round 2 fault | Rust input and expected result |
|---|---|
| M1 | Input, flags 137219. Audit marks the saved value in the 839-byte helper. |
| M2 | Text, count 1, index 0, audit enabled. The argument is `e.target./*control*/value`. |
| M3 | Submit, flags 16384. Ordered rows without routing emit 532 bytes. Both individual flags and the pair are covered. |
| M4 | Contextmenu, flags 0. No menu pointer helper, 245 bytes. |
| M5 | Message, flags 65536. Native forwarding emits 506 bytes. |
| M6 | Blur, flags 0. Plain handler, 245 bytes. |
| M7 | One handler. The existing view_pan test rejects the inclusive boundary. |
| M8 | The existing view_rows test checks the second key parameter. |
| M9 | Press, multi, inline only. The row click keeps the attachEvent wrapper. |
| M10 | Heightrelease, flags 0. The 7,800-byte helper includes drag velocity. |

`./check.sh test` replays the committed answers. The proof stage
seeds the original ten faults, these ten and five further changes to
Checked, Number, Control and the two other composition templates.
oracle/reviewer.py requires a named failing wasm assertion for each.
The event cases have the prefix events.M in [proof.json](proof.json).

`./check.sh direct` also builds the stock and adapted modules side by
side twice. Each build compares 60,008 runtime helpers and 60,008
complete row_wire results byte for byte, including errors, and 32
argument results. The seeded cases include empty and complete sets,
all 92 singleton kinds, repeats, sparse and dense hook combinations,
all three control dispatch choices, reach geometry, and click strings
with non-ASCII and escaped characters. The test prints the first
differing input. It checks the compile-time setting against the run
environment and the actual control markers.

## F3. Checkpoint identity

The earlier c0c7f63f fingerprint predated a change to active/auth.lsrk.
The check now hashes relative names and contents, including the census
stage and ordered sources, region and window inputs, the shared plan,
active sources, adapter, tests, vectors and drivers. It checks this
identity again at completion. Both report commands check the pins,
host, rustc, source identity, mutation inputs and TSV digests before
combining saved checkpoints. Results are in [evidence.json](evidence.json)
and [rung2.json](rung2.json).

## F4. Agreement with Rust

The reviewer reported zero differences on 240,009 inputs. That number
belongs to the reviewer and is excluded from this lane's totals. The
K implementation did not need a correction. Each of 37 direct entries
has a bypass test and a second test that changes a successful K result
inside the binding. All 25 events bypasses return the original Rust
answer. The second test detects an ignored answer even when a call was
observed. See [direct.json](direct.json).

The adapter's growth calculation now saturates at the u32 binding
length. The direct test checks both sides of the last doubling and
the final two lengths without allocating gigabytes. An actual slice
larger than u32::MAX and invalid plan offsets outside the plan loader
contract remain outside the comparisons. No test claims otherwise.

## F5. Compiler-specific mutation evidence

oracle/sweep.py now requires equality with K_PIN. oracle/mutate.py
hashes the selected K and projected replay, the pin, shared and
vendored sources, and runner scripts. The check also hashes the result
table. The previous 18 old-pin measurements were invalid. The new
runner inputs invalidate the other four projections too. Each result
is saved separately so an interrupted sweep can resume with verified
files. Report mode refuses a stale cache without modifying it.

The fast command runs the affected K assertions in Wasm against the
recorded Rust answers. Only surviving changes need the native,
sanitized and Pilot pass. kmutate gets at most 40 faults per file and
two jobs. See [inputs](oracle/kmutate/inputs.json) and the
[equivalence notes](mutation-survivors.tsv).

### Result

All 22 source files were measured on 3214567e. The check rejected 838
of 856 faults with no timeouts. The 18 equivalent results have
individual explanations. The first eight projections completed before
the full run reached its sweep stage. It verified their new hashes
and ran the remaining 14. All 40 runtime mutations were rejected.

The saved rung 2 report passed in the lane and a separate export with
fresh caches. Changing only runtime.lsrk's recorded compiler back to
335a4d45 in the export made the verifier exit 1 and identify just that
file. The unchanged clean export also passed both census consumers
and the 2,184-test replay without access to a Rust source tree.

The event row is complete at rung 2. No row advances to integration or
independent confirmation on the strength of this response. The full
linked results and remaining ownership limits are in [REPORT.md](REPORT.md).
