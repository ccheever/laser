# Response to the audit of 31a620780c

The review confirmed nine replayed files and thirteen partial files.
The native guard applies to the two partial source rows for viewport and
collections. The other eleven partial rows remain at rung 2.

The clean standalone export passed 336 checks per path. The full run
on e55a5e78d5 passed 613, compared 58,759 vectors, rejected 97 targeted
faults and matched nine million generated cases. Both Cargo profiles
rejected all eleven substitutions. The enabled totals were 70 default,
108 selected and 41 worker tests. The two ignored native failures matched
on stock, instrumented Rust and the adapter.

## G1 and earlier F7

The reviewer reached the stock dependency build and could not run the
adapter. The previous entry bits also allowed a body to call K, throw
away the answer and return the original Rust value.

The scratch overlay now exercises this precise fault. The stock executable
in oracle/guard.rs records eleven named public observations. The bridge
in oracle/adapter/install.py can change a successful native value or a
written word. For each export, oracle/adapter/runtime.rs requires the
corresponding public observation to change. The negative control in
oracle/adapter/challenge.py runs the original Rust method after the same
K call. For formatting, it defers writing the K bytes so the original
formatter can write its answer. The gate requires full native entry,
both fault markers, exact stock output and an ignored-answer rejection.
Viewport errors borrow static storage by the actual returned bytes.

The broader check in oracle/adapter/probes.py also replaces successful
results for each binding in each probe. Matching entry logs alone
cannot satisfy it. The two early-return Cargo controls remain separate.

## G2 and earlier F5

Before the fix to the tests, K2 switched exponent 13 to fixed notation.
With tests/exponents.lsrk the original passed and K2 failed
test_ea_box_exponent_13. The DrawBox covers 1e12, 1e13 and both signs
of the reviewer's 0x558f2d7e magnitude. The positive result is
`1.9678194e+13`. oracle/generated.rs also compares this box directly
against stock serde_json. No production formatting change was needed.

## G3

tests/remedies.lsrk checks successful store remedy lengths with n−1,
n and n+1 bytes. The first case requires -1. The untouched source
passed. K4 trapped writing byte 25 with a 25-byte loan. Both K2 and
K4 are also explicit mutations in oracle/mutate.py.

## Additional observations

* The payload test failed before the viewport change. Segment, region
  and projection copies now transport the u32 words directly. The ABI
  preserves the sign and payload of quiet and signaling NaNs. Validation
  still interprets the floats. oracle/viewport.rs checks 13 bit patterns
  in each of 48 fields. These are copies, so exact bits are observable.
* A loan one word short failed the two-slot batch before the change.
  The K index now allocates just the missing suffix. tests/work.lsrk
  varies dirty loans from zero through eight words, including the exact
  seven-word boundary. It checks publication and an idle retry.
  oracle/generated.rs uses no loan for the 100,000-report test.
* All seven local base files equal snapshot 007. The older URL helper
  retains the reviewed behavior. K3 is recorded at arrival.lsrk line 31
  in mutation-survivors.tsv. The four current sweeps also exposed gaps
  in the fold-only status, undefined segment, region flag, dirty loan and
  mixed changed/unchanged batch tests. The reruns left four equivalent
  edits with one explanation per edit. The other files keep their
  original compiler pins and are excluded from the fresh count.

# Response to the third independent audit

This round uses compiler 91ed8193 and integration base 513a16a27.
The clean export of 714478f44 passed 460 K tests per build and 85
targeted mutation checks. Its evidence records the actual toolchain,
58,759 replay inputs and the separate generated comparisons.
All six source rows remain partial. Linux x86-64 is the measured host.

## L1 — portable check

oracle/build.sh writes executable sh launchers that exec the original
rustup linker by its absolute path. Clang can look up either the plain
or versioned name. oracle/env.sh disables release LTO for the Cargo
artifacts consumed by bare rustc. oracle/matrix.py reads just the pinned
inventory fields with Python 3.9 facilities and cross-checks them with
tomllib when available. The Rust tests still parse the full inventory.
The standalone and full gates exercise these paths. A macOS arm64
rerun remains unverified.

## F1 — independent Cargo integration guard

The overlay adds ea_runtime alongside the unmodified upstream tests.
The same public API calls in oracle/guard.rs run against stock and the
overlay. In both default and selected configurations the guard requires
identical output and all eleven native entry bits from the generated C
functions. A stock viewport replacement cannot set the seven viewport
bits. The stock substitution in a scratch build failed with mask
1920 instead of 2047. This check runs inside Cargo without probes.py or EA_TRACE.
oracle/adapter/run.sh also requires Cargo to fail with the expected
diagnostic when ea_lookup_segment or ea_collection_kind is skipped.

## F2 — accepted mutations

tests/third.lsrk exercises both sides of posture 1/2, grid 4/5 in
both orientations, the count below an otherwise valid grid, recovery
1/2, step 3/4, refusal 14/15 and the mask boundary at 16. The K gate
seeds A1, A2, A4, A5, A6, A9 and A14 in oracle/mutate.py. It also
removes the depth retry. The broader sweep is recorded by file in
mutation-results.tsv with each equivalent edit in mutation-survivors.tsv.
The sweep rejected 1,126 of 1,160 mutations across 31 files. There were
34 equivalent edits and zero timeouts.

## F3 — valid JSON with a short stack

Before changing the reader I reproduced the stock success and K refusal
on a 65,536-level unknown array with 65,536 bytes lent. The outer object
needs another byte. All three new short-loan K tests also failed.
ea_fields_in now retries on stack exhaustion using a local growing byte
arena. The scan skips quoted strings and allocates in proportion to
maximum open depth. The original grammar still decides acceptance.
oracle/depth.rs compares box, image and list readers with serde_json
for arrays and objects at depths 65,535, 65,536 and 600,000, with an
empty loan, 65,536 bytes and depth plus one. All 54 comparisons match.
Allocation failure and the u32 ABI length limit remain resource limits.

## F4 — uncalled exports

The image fixture checks the direct batch path on matching scopes.
ea_extra compares a K byte adapter for six types, location and authority
operations against a stock Rust driver. probes.py derives the production
export set from generated bindings and requires a successful return for
every member. Only the two differential-only probes are excluded. It
also bypasses every called binding in each mode and checks output and
status separately from the marker. These extra examples leave generic
serde and host operations in Rust. The four affected rows stay at rung 2.

## F5 — collection snapshot

vendor/collection/lib.lsrk matches store/collection-api at 513a16a27.
The UTF-8 path now uses base_validate. tests/third.lsrk checks the
updated path, and the generator compares one million collection names.
oracle/snapshot.py checks the seven base copies against snapshot 006.

## Further test coverage

oracle/census.lsrk implements set ordering, prefixing and deduplication
for the four selected receiver enums and checks all eight configuration
names. oracle/names.py regenerates the Rust answers for byte comparison
with tests/names.lsrk. enum_names.rs and receivers.rs are partial because
Rust still supplies declaration metadata and performs the source probes.

oracle/fixtures.lsrk increments each capability field and checks the
expected refusal and side effects. It also checks state and scene bytes
in stock error order, formats response bodies and supplies the fixed
platform metrics. oracle/fixtures.py regenerates expectations using the
original private helper and independent definitions from harness.rs.
Private engine access, scene formatting and typed callbacks stay in Rust.

---

# Earlier response to the independent audit

The audit used aa1a78cb3. All six implementation rows are partial. The
K byte codecs have their own differential tests. They do not replace
arbitrary Rust serde visitors. The notes in [coverage.csv](coverage.csv)
identify the remaining host work.

## F1 — collection diagnostics

I reproduced the assigned-character and invisible-character errors
before changing the escape table. The seven shared helpers now match
base snapshot 006 byte for byte. The manifest escape ranges were
regenerated separately with the pinned rustc. The snapshot check
rebuilds the case, property and printable tables and compares them with
the committed K data. The native generator compares all Unicode scalar
values as ProductLinks names against the original Display implementation.
The formatter sink, enum conversions and store calls remain Rust.

## F2 — ReplyStamp

The overlay removes both serde derives from ReplyStamp. The generic
visitor and serializer consult ea_stamp_valid. The byte interface has
ea_stamp_read and ea_stamp_write. A million generated stock comparisons
cover numbers, malformed and out-of-range values, and accepted encodings.
The public probe checks the serial, scene generation and error strings,
including zero and negative one. The latter exposed an incorrect
invalid-type diagnostic in the initial visitor. Rust retains the
generic u64 transport, serde diagnostics, NonZeroU64 construction, lock
and entropy source.

## F3 — ImageSize, DrawBox, DrawList and DrawFailure

These rows remain partial. In the integration overlay K supplies schema
keys, counts, duplicate and completeness checks, and variant decisions.
Rust serde decodes and formats the primitive values, strings and lists,
walks unknown fields, and constructs format-specific errors. The
independent K JSON entry points produce status codes on malformed input.
They do not reproduce the public line and column diagnostics of a
generic Rust deserializer. The generated comparison checks acceptance,
decoded values and serialized bytes against stock. The integration
probes exercise image and drawing serde separately so restoring one
stock implementation cannot borrow the other's call markers.

## F4 — unknown values and depth

The review tests first failed on unknown fields containing lone
surrogates, overflow numbers and nested arrays. The derived-record
reader uses base_ignore with one byte of caller storage per open
container. It validates keys and interprets known values separately.
Arrival follows the untagged content path and keeps its stricter rules.
The native cases include depths 126, 127, 128, 129, 200, 4096, 8192 and
16000. The fixed stack in tests/loans.lsrk is for small replay examples
only. No such stack is embedded in the public record readers.

## F5 — numbers

The review tests also failed before repair on the three audited DrawBox
decimals and Arrival 1e-45. The new reader consumes serde-compatible
integer and binary64 events, then narrows a binary64 value for a single
precision field. The native generator includes every power from 1e-325
through 1e309. Its serialization comparison found another error for
8723348577832221. The dimension writer now preserves the rounded
digits and applies the f32 fixed-notation exponent range of -6 through
12. Review tests cover fixed and scientific output around these ranges.
Finite values and signed zero are compared by bits. JSON rejects NaN
tokens and nonfinite dimensions serialize as null.

## F6 — mutation coverage

The direct tests reject a zero drawing acknowledgement stamp, both
half-zero image dimensions, and reserved scene generations. M4, M5
and M6 are also in the regular three-arm mutation gate. The additional
faults command runs kmutate on each implementation in order and on the
matrix implementation. The [results](mutation-results.tsv) and
[equivalence arguments](mutation-survivors.tsv) cover the final seeded
samples. The sweep uses checked Pilot with the committed corpus. The
regular gate runs the freshly harvested corpus on all three arms and
Wasm. A sampled sweep cannot establish exhaustive mutation coverage.

## F7 — skipped K calls and viewport

The generated bridge in the scratch overlay marks successful returns
after checking native status. Three public programs compare their output
with stock. The gate also requires the expected K calls for each mode
and reruns it with each binding individually bypassed. A restored Rust
body loses the required return marker even if its output matches. The
negative run must actually enter the bypass. The evidence separates
output or status changes from failures detected by the missing marker.
All 55 bypass trials failed the comparison. In 51 of them the output
or status differed. I also substituted the stock probe executable in
scratch and confirmed that byte-identical stdout with no return markers
failed the same check. No reference source was modified.

The public probe covers segment and region lookup, negative dimensions,
projection, all eleven validation diagnostics, and the successful case.
The strings now come from K. Rust interns the returned messages for the
static borrow. The seven viewport const methods still lose const
qualification in the runtime overlay. Const callers need the Rust API.

## F8 — image batches

The caller lends 3 * slots + 1 u32 words for a hash index and a pending
report per live slot. The implementation compares full keys on collision
and publishes only after all checks pass. It never rescans earlier
reports. Expected work is linear in slots, reports and source bytes
under ordinary hash distribution. Colliding keys can increase lookup
cost up to the slot count. The native stress case uses 100,000 identical
reports and a second case with a conflict in the final report. Direct K tests cover
collisions, short workspace, invalid live ranges and maximum identities.

The packed byte and row ABI still uses u32 offsets and lengths. The
example adapter refuses a source arena above that range. It does not
claim equivalence for a larger Rust Vec. The host owns scene production,
publication and storage. The stress case is a K invariant check. Scoped
batch comparisons use the actual Rust fixture.

## Reproduction

Run ./check.sh for the full comparison, ./check.sh k with RUST_TREE
unset for committed vectors, and ./check.sh faults for the extra sweep.
See [README](README.md) for the tool environment. The run writes
evidence under the target directory. The two ignored native failures
are compared separately on stock, harvest and overlay. Their failing
observations and the enabled totals are in [evidence.json](evidence.json).
