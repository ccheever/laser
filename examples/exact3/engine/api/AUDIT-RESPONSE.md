# Response to the independent audit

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
