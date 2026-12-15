# Collection API study

[observed] Stock workspace resolution stops at
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
A smaller workspace using the same Rust sources passed 15 unit, 12
origin, 17 packet and 25 source tests. No fetch was needed.
The installed Rust toolchain splits rlib and rmeta. Passing both to rustc
resolved the initial "only metadata stub found" linker error.

[observed] The rollback slice uses scalar inputs and stack records only.
All 10,000 seeded comparisons, one three-arm test and one Wasm replay
passed. Lean approved 7/7 sites. An exclusive upper bound failed the
same test on all arms. The error payload reuses both input versions.

[inferred] Measure repeated version checks and a data-dependent collection
workload in release mode. Alternate Rust and K, check all outputs, report
elapsed samples and memory without a replacement claim.

[observed] Permanent numbers and FNV digest passed 1,000 random collections.
Five evolution tests passed on three arms and Wasm. A reversed selection
mutation survived the order-independence check alone. Adding the expected
digest (8826854337611662971) caught it. Four mutations now fail.
The small-schema selection scan has quadratic cost and no sorting allocation.
store.lsrk mirrors only the store constants and refusal mapping needed here.
The directory and space_table examples informed reserve-before-publish
and equality after lookup. Freestanding Wasm lacks LaserArena (see lane
BLOCKERS.md), so K allocates offsets in leased words instead.

[observed] K streams length-prefixed UTF-8 parts into a 64-word SHA-256
schedule. The constants come from std/sha256.lsr. All 1,024 seeded digest
comparisons passed, including multi-block inputs and empty iterators.
The native and Wasm builds approved 163/249 sites with evolution included.
A u64 shift with a compound u32 count needed a named u32 binding.

[observed] number.lsrk adapts the exact division path from
examples/decimal/decimal.lsrk. The source grammar excludes leading plus,
leading zeroes and missing digits. Saturating exponent growth above ten
billion suffices for a u32-length significand. Nonzero remainder or a
discarded bit rejects integral numbers. All 15,171 Rust comparisons passed,
including million-byte inputs. The stack workspaces cost 960 bytes plus
locals. Omitting the fast path simplifies exactness at a speed cost.

[observed] All 6,532 framing comparisons matched Rust for the packet
fixtures, every truncation, appended bytes and seeded byte mutations.
The structural run passed 17 three-arm and Wasm tests with 794/1346
approved sites. Scratch links defer vector reservation until each item
has decoded, at a cost of two extra words per item. Byte strings use a
packed length and eight bytes per word. Refusal tags 24 and 25 remain
retired. The oracle fixtures also run Rust's seeded failures, whose
messages such as "decoder accepted a trailing byte" are expected.

## Revised evidence rules

[observed] After merging ede7efbc the lane compiler pin remained
af0e038d40604495d1dd9d5f1d0fccee0baa4487. The merged base directory
has no numbered release yet. The vector harvester compiles copies of the
Rust test drivers with observation points, linking unmodified libraries.
Source allocation metering excludes the observer. The origin observer
records calls either side of the Rust tests' mutations, with the original
port's response as the reference. The 1,440-case run observed 237 commits,
124 committed sets and 126 missing-key refusals.

[observed] The first revised check passed all 31 laser tests, 17 Wasm
tests and ten mutations. Lean approved 896/1622 sites on both targets.
The harness stores one little-endian operation byte, three u32 words
(input length, error, answer length) and both payloads. Equal stateless
vectors can share one replay. Generated fixture inputs and actual replay
counts are separate fields in evidence.json.

[observed] The adapter makes a separate scratch workspace, forwards through
generated K bindings and keeps tests unchanged. The first run replaced
digest_id, source::number::convert and Descriptor::validate_owners.
All 69 API tests and 313 exact-collection tests passed, with 18 ignored.
The dependent count includes one compile-fail doctest. Its SQLite, web,
file and memory backends remain Rust. The adapter concatenates string
parts for FFI and therefore bounds their total to a single slice.

The descriptor and validation replay passed 74 three-arm tests. Native K
matched 9,152 vectors after adding source conversion. Source plans hold
resolved slots and field metadata. A counted input supplies arity before
field decoding, so this representation has different visitation behavior
from a callback iterator. Refusal rewinds staged words. At present, 256
hash buckets cap initial storage and make collision chains linear in the
worst case. The ordered-key encoder shrinks each reservation on success.

[observed] Freestanding Wasm failed to link "__multi3" for checked u64
text charges. Widening the two known-u32 lengths and multiplying them
with explicit wrapping semantics fixed that failure. Both targets approved
1,210 of 2,542 sites in this build. The 17 Wasm tests passed. Compiler
update 1 adds flat integer record imports. Calls sharing CaReader across
records and wire still pass editable records. The join remains necessary.
The compiler changed during a long vector run. A subsequent full run
must certify the new pin.
