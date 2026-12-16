# Third audit response

The reviewer confirmed the two source files at rung 3 and found an
untested wake-budget boundary. All 122 independent parity probes matched
the original implementation. F1 required a witness for a faulty program.
The ordinary wake decision was already correct.

## F1 and mutant A

The last finite budget now has its own two Rust host traces. Each creates
a host with ten item slots, registers task t and requests three items with
no interruption. Each also reads back history. The adjacent unlimited
budget runs the same pair independently.

| Duration limit | Cost | Rust and K outcome | Drained | Remaining |
|---|---|---|---:|---:|
| u64::MAX − 1 | u64::MAX | BudgetExhausted | 0 | 3 |
| u64::MAX − 1 | (u64::MAX − 1) / 2 | BudgetExhausted | 2 | 1 |
| u64::MAX | u64::MAX | Drained | 3 | 0 |
| u64::MAX | (u64::MAX − 1) / 2 | Drained | 3 | 0 |

[The Rust generator](oracle/vectors.rs) records these in zero-based
rows 170–173 of [the fixtures](oracle/vectors.jsonl).
[Targeted checks](oracle/mutations.py) 165–168 independently move the
cutoff down by one and insert the reviewer's override after the quotient
calculation. Both edits must fail with each cost. Checks 169–170 also
require that charging the unlimited budget by division fails. The
three-arm runner requires complete reports with named failed tests.
A compile rejection or hash mismatch cannot satisfy those checks.

## Mutant B and combining marks

Rows 174–177 compare the settled reply directly with Rust Debug output
for empty code, empty message, combining acute marks after base characters
and ordinary one-byte strings. The public host typically supplies nonempty
diagnostics. The direct entry still has to support empty fields. Seeds
171–174 change those length guards and escaping decisions. Each must
fail its assigned witness. The ordinary replay includes wasm32.

## Additional observations

- [The join](order) imports four base providers and grants/text. The
  other 108 vendored K files are snapshots of dependencies. They are
  excluded from all compiled and tested counts. The base check compares
  content with the newest snapshot. The detached archive uses committed
  hashes. Snapshot 007 matched all four files.
- The adapter now decodes the typed history only on first borrow after a
  revision change. K selects the bytes and live rows. The growth check
  requires zero history calls during 1,500 registrations. Rewriting
  flat K state still gives quadratic aggregate work for those insertions.
- The earlier redirect packer could panic when a length did not fit.
  Checked arithmetic now selects a streaming K parser for oversized
  fields or aggregates. Every single hop uses the same path. Tests
  compare small varying loans against Rust on every Unicode scalar,
  exercise 64 KiB boundaries and check arithmetic through usize::MAX.
  Long registration IDs use scalar-aligned parts. Long field names
  need only a prefix longer than every K descriptor. Host and reducer
  JSON snapshots, commands and replies still need contiguous ABI buffers.
  No actual 4 GiB allocation or larger nested snapshot was tested.
- The adapter check derives 34 entries from the implementation and its
  trait descriptors. Each probe compares the reference and adapter,
  rejects the original Rust implementation in the measured slot for
  missing K use and separately suppresses K results within that call.
  The full vector trace also substitutes the original Rust validator.
- The reviewer's macOS run confirmed the Swift typecheck in tests.rs.
  [The integration driver](oracle/integration.py) now invokes both
  ignored tests in swift_tests.rs on Darwin. This Linux host lacks
  xcrun and Xcode. Those 541 lines remain untouched at rung 0.

## Third review verification

[The complete run](evidence.json) passed on Linux with compiler
3214567e. Each of three arms passed 499 cases. All 189 targeted
mutations were refused. The generated comparison matched 15,568,896
results. The unmodified suites passed 9 package and 41 registry tests.
There were 23 registry ignores. The two macOS probes were unavailable.
The traced adapter matched 178 vectors and reached 74 K bodies and
13 direct bindings. All individual skips were detected.

[The fresh sample](oracle/audit3-automatic.tsv) refused 118 of 120 edits
immediately. The surviving scheme deletion had left short invalid URLs
invalid. A new witness compares abcd://X with http://X using a matching
HTTP grant. It refused the changed program in Wasm and the targeted run.
At native line 204 changing the second strict comparison to inclusive
only assigns count to itself on equality. This survivor is recorded
in [the equivalence list](mutation-survivors.tsv). See [the study](research.md#latest-checks)
for the separate repository checks and wrapper timeout.

# Second audit response

The second review verified all five earlier fixes. It found no output
difference, then identified four gaps in dependency checks, adapter
verification, boundary coverage and ownership reporting. The sections
below use the finding numbers from that review.

## F1. Published base code

[The provider check](oracle/providers.py) runs before the K join. It
checks every vendored base file against the published snapshots and
requires the latest release. It also checks the exact file set and
[SHA-256 values](oracle/base.json) from snapshot 006. A detached archive
without the sibling base directory can verify the same bytes locally.
A scratch checkout with the old radix file failed with
`1 files need 006`. An edited fields file in a detached crate also failed.

The refresh replaced text, number and radix. Fields was already current.
[The wire decoder](wire.lsrk) uses base_hex4_strict for JSON escapes.
The private test checks both 0041 and +041, and seed 146 reverts the
call to the permissive reader. The raw JSON transport requires canonical
serde tokens. Alternate spellings such as a Unicode escape for a printable
ASCII letter are outside that interface.

## F2. Direct validation call

[The trace](oracle/trace_calls.py) logs direct calls at the generated Rust
bindings and body entry separately in C. A call to bg_validate from K's
scheduler can contribute only to the latter. The check forces an early
return once at each boundary for each export. It then substitutes the
original Rust validate_sync_registration body in the scratch adapter,
requires identical output and a nested bg_validate hit, and requires
exactly bg_validate to disappear from the direct calls. The unaltered
adapter must show all direct calls. The integration tests run before
instrumentation.

## F3. Teardown of the last possible request

[The new private test](oracle/private.lsrk) calls bg_door with one queued
request at u64::MAX. The state must remove it and the continuation must
be `["cancelLease",18446744073709551615,[]]`. Seeds 143 and 144 lower
the starting bound and make the comparison strict. Both fail the test.
A separate state check exercises M10 by passing discretionary=true
through the door. Seed 145 drops the rule that forces it to false.
The four new negative tests each failed on all three arms while all
22 unmodified private controls passed.

## F4. Rust traits and growing hosts

[Coverage](coverage.csv) marks both source files partial. Rust retains
Serialize and Deserialize for TaskConstraints and SyncRegistration in
lib.rs and HeadlessWakeBudget, WakeOutcome and AccountSchedule in
native.rs. The runtime package operations execute in K. The adapter
also projects typed ABI values and invokes the caller's ModuleDoor.

[The adapter](oracle/adapter/native.rs) sizes its first buffers from the
snapshot, command and completion, with saturated arithmetic and space
for framing. The bounded retry remains available. A successor under
one quarter of the buffer capacity releases excess storage. The
[scale test](oracle/scale.rs) compares every active task ID after 1,500
distinct registrations and counts actual calls through the binding.
The check fails on an extra attempt. A single flat snapshot still costs
O(N) to scan and rewrite at size N. Building a host with N growing
registrations therefore still takes O(N²) total work. This remains a
performance limitation and is recorded in the native coverage row.

## Scope of the evidence

The [full check](evidence.json) on compiler 9d7587d8 and Rust 1.100.1
passed 480 cases per build, 170 Wasm vectors, 7,784,448 generated
comparisons and five adapter limit tests. All 147 targeted mutations
failed on the expected test. The independent skip tests rejected 10
binding overrides and 10 body overrides. The substituted Rust validator
matched the vectors but lost the direct validation call. The trace
entered all 70 package bodies with the unmodified adapter. The scale
run observed 1,502 native calls for construction, 1,500 registrations
and one final read. No retry was needed.

The original package and registry suites passed 9 and 41 tests
respectively. The registry ignored 23. The local evidence supports
rung 3 for both partial source rows and the replayed tests.rs row. The serde trait implementations remain
outside the port. The two ignored Swift probes and the Swift typecheck
in tests.rs still require macOS with Xcode. No rung 4 is claimed.

---

# First audit response (historical)

The independent audit lowered lib.rs to rung 2 and native.rs to partial
at rung 1. The results below are local checks for the next review.

## F1. Debug escaping

[Regression vectors](oracle/vectors.rs) went in first at 9d1be7457.
The original K passed 6 of the 15 added cases. Tests 155 through 161,
165 and 166 failed on optimized native, ASan/UBSan and Pilot. The seven
reported inputs were NUL, backspace, vertical tab, form feed, DEL, U+0085
and U+200B. Combining characters and a joiner also differed.

[bg_debug](door.lsrk) decodes compact JSON string tokens, emits Rust short
escapes or lowercase hexadecimal escapes and quotes the result for the
outer JSON string. Both Custom fields use the same path. A committed
[table](debug_table.lsrk) holds 24-bit transition points between literal
and Unicode escape runs. The full check rebuilds the table with the pinned
[Rust generator](oracle/debug_table.rs) and checks it byte for byte.
The K-only build reads it directly.

[The differential example](oracle/generated.rs) passes each of the
1,112,064 valid Unicode scalars to bg_settled_reply in both a single-scalar
code and a message with surrounding letters. It compares output bytes
with Rust's Debug for the original DoorError. No result depends on the
external door retaining the error string.

## F2. Host boundaries

With only an api.example HTTPS grant on port 443, vectors 167 and 168
deny bpi.example and api.examplf. Vector 169 grants api.example.
[Seeds](oracle/mutations.py) 130 and 131 skip the first and last bytes
respectively. The generated URL chains also vary scheme, authority,
port, delimiters and hop order.

## F3. Invalid path bytes

[The private test](oracle/private.lsrk) test_bg_invalid_tail uses the
same grant and the same valid prefix with a final x or byte FF. Only
the second URL returns tag 1. Seed 132 drops UTF-8 validation. The
release generator checks all 256 single-byte tails against Rust UTF-8
validity. A Rust string cannot carry an ill-formed tail.

## F4. Admission arguments

The [Rust mirror](oracle/doors.rs) records the full admission request
using the package and flags it supplies to the live admission API.
[Native and Pilot replay](oracle/host.py) and [Wasm replay](oracle/wasm.js)
compare the entire serialized request before returning the completion.
This includes the original call, package, user activation, foreground
and owner-sync flags. Seeds 133 through 136 change each flag and the
package separately.

## F5. Tool identity

[The driver](oracle/run.py) takes K_PIN, then LASER_PIN, then the Git
revision containing the resolved compiler. The compiler binary and
checker have independent SHA-256 entries. A scratch test with an
intentionally different compiler-pin file still selected K_PIN.
Rust identity comes from EXACT3_PIN or the reference checkout and
the actual rustc version.

## Scope

The adapter projects typed Rust values across the ABI, supplies buffers
and performs K's requests on the caller's ModuleDoor. K owns the
package logic, including grant parsing, reducer updates and settlement.
The check also forces an early return from each exported K body in a
separate instrumented adapter run. A successful unchanged replay in
any of these runs fails the check.

The two ignored Swift probes and the macOS-only typecheck in tests.rs
remain unverified on Linux. They require macOS and Xcode.

## Verification on Linux x86-64

The [full check](evidence.json) ran from an archive of ffb9db228 with
Laser 2f0700f0 and rustc 1.100.1. Each of the three builds passed 477
cases. Release Wasm passed 170 vectors. The seven input entries agreed
with Rust across 7,784,448 generated comparisons. All 143 targeted
mutations failed on the expected witness. All four length tests passed.
The original tests passed through the release adapter, with 9 package
and 41 registry tests passing and 23 registry tests ignored. The trace
observed all 70 package bodies and rejected each of 10 skipped exports.

[The new automatic sample](oracle/audit-automatic.tsv) covers 270 edits
across all seven implementation files. Of these, 254 failed immediately.
Three more failed after adding multi-wake and truncated-escape tests,
confirmed by rerunning all 40 door edits. A changed whitespace cursor
stalled and was stopped by the replay timeout. The remaining 12 edits
are [equivalent](mutation-survivors.tsv). The ledger of equivalents
also covers the auditor's separate M10. The generated Unicode data file
is checked by regeneration. The automatic and targeted samples overlap.

The original coverage assessment was superseded by the second audit.
