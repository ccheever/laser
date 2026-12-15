# Delivery experiment

The first join admits four Rust names including both Belfry declarations,
a zero-length name and UTF-8 with a NUL. The invalid suffix is a K boundary
test. All three arms agreed. Names use the lead's copies of game/data text
and digest. Keep the ordered join for the nested GcCueKind and GcSpan.
The adapter and outbox were absent from this first replay.

The primary baseline appends one tick of repeated and distinct cue
keys, consumes its confirmed rows and compares the final digest, count and
keys. Alternate optimized K and Rust, report raw times and memory and
make no shipping decision from shared-machine timings.

Nine state traces now compare every emission byte, step count, ordinal,
pending count, digest and transferred list against the private Rust
Outbox compiled unmodified alongside the public crate. Six traces use
a deterministic xorshift stream. Three force distinct numbering modes.
They cross the 8 and 32 entry growth boundaries. A missing source and
the maximal entity share hash bits. The extra presence comparison matters.
The table rebuild uses the same final comparison as partition_point.
The message and cue streams use canonical bytes as their keys and
payloads, avoiding a second persistent payload store. A drain compacts
only streams with a nonempty confirmed prefix. The full fixture runs exercise the same operations through the Rust interface.

The load path reconstructs offsets and validates both lists on detached
storage before installation. The frozen GcCue and GcMessage hold ranges
into those stores. The data port supplies codec.lsrk and shape.lsrk
unchanged, with GDReader projected from types.lsrk. The base already
owns GDSip. No local hash, UTF-8 library or allocator dependency is needed.

A Rust stable const fn cannot directly call a Laser export (E0015). The
test adapter uses const_eval_select in a separately compiled bridge.
Only that rustc process sets RUSTC_BOOTSTRAP=gc_names. Constants remain declarations using game/data's const
fnv1a. The generic Rust Data implementation materializes validated bytes.
K handles its shape, length and scalar admission. Arbitrary custom Rust
decoders, the caller's lifetime Rc, store and confirmation logic remain
outside the port. No independent review in this lane.

## Differential and negative controls

The recorder links the pinned core crate and compiles the original private
outbox module alongside it. The small state vectors carry the admitted
row, expected key, work, lengths, digest and both transferred lists.
The 23 tests include private refusals and retry, invalid encoded values,
a loaded maximal ordinal and stable ordering after a nonmonotone load.
All passed in native -O3, forced ASan/UBSan, Pilot and freestanding Wasm.
The production join has 403 Lean-approved sites out of 673 on each target.
The remaining 270 retain runtime checks. The test join has 543 approvals
and 323 residuals. The 28-source aggregate also built on both targets
with the Rust tree unset after the integration merge.

A separate scratch harvest records calls at World and Sim boundaries
while the original tests run. It includes the ignored cue measurement.
Of 15 cases, 12 emit or take an entry. The two Garden cases have their
own lead evidence. The immediate capability rejection has no delivery
trace. The 129,318 distinct digest inputs replay in 173 K tests per arm
and again in Wasm. Deduplication is by prior digest, tag and complete
canonical row. Only the integrated comparison checks the full fixture
histories' cue work and transferred lists. The standalone traces give
three-arm coverage of those operations at smaller sizes.

The first mutation trial reported surviving or invalid edits in generation,
tablelimit, payload and order. The first two lacked a distinguishing
generation and a last admissible table growth. The payload edit caused
LSR1003 by reading an exclusively borrowed cursor. The order edit was
equivalent because the insertion pass repaired the merge tie. The
revised trial adds both missing cases, drops the trailing-byte check
and reverses the final equal-tick comparison. All 49 individual edits
now fail a runtime test. A compiler error alone earns no credit.

The trial also exposed a Lean cutpoint failure in the replay's inner
comparison loops. Moving them into a slice helper and spelling the
five policy setup calls directly allowed the entire test join to verify.
A failed direct rustc link (E0463) required Cargo's artifact directories.
Using the default Bun 1.3.14 failed the registration check. The runner
selects installed 1.4.5 from the workspace pin. Enabling the intrinsic
on the whole core with nightly or a feature-enabled stable build changed
ten compile-fail diagnostics. Nine gave E0271 in place of E0277. One
gave E0061 in place of E0057. The isolated adapter preserved all 74
ordinary doctests.

## Cue baseline

[Raw samples](oracle/bench.csv) compare eight fresh 8,000-cue histories
per timed sample, with one warmup, reversing the first arm each pair.
The wrappers construct the same entities and payloads, take the confirmed
lists, check count and compare the emitted digest and an order-sensitive
checksum. Rust uses -O and checked overflow with one codegen unit. K
uses the Lean release library and its actual Rust ABI adapter. Both
include setup, host storage, transfer and drop. The K path also pays for
decoding the canonical output to the host's public types.

The medians were 27.34 ms Rust and 33.69 ms K. The median paired change
was +35.83%, ranging from +17.39% to +60.78%. A second Rust process
versus the first varied from -20.30% to +36.57%. Median peak RSS was
3,072 KiB in each arm. These process high-water marks cannot isolate
outbox storage. The small noisy sample shows a regression and cannot
establish shipping parity. Keep the Rust engine in production. A future
measurement should separate the cross-language call and materialization
from table and digest costs.

## Integrated result

The unchanged core tests passed through the shared base and the delivery
adapter. Cargo reported 887 passes, including 74 doctests, and 19 ignored.
The Drift dependent passed all 16. The separate harvest passed 15 of 15
in both builds, including all six cue cases and seven hash cases. The
12 histories matched byte for byte across 149,976 cues, 852 messages
and 316 takes. The [receipt](evidence.json) gives per-case counts and
SHA-256 hashes. The adapter passes the two output lists back to Rust for
typed construction. The host still checks lifetime, confirmation, sealing
and fork restrictions. These runs cover the delivery group in the shared
core crate. The other groups retain their own coverage decisions.

Of 1,080 assigned Rust lines, 341 are the lead's three previously
verified base rows. The new source row covers 289 lines and the two
replayed Rust test rows cover 450. No K reimplementation of the Rust
tests is counted for these new rows. Independent review remains with
the coordinator.

## Typed declarations on the current compiler

Rust's Shape encoding erases sequence and string capacities. With only
those bytes, an overlong Seq could report an invalid growing count before
the declared capacity was checked. The adapter now projects the declaration
limits as LE32 words in preorder. K installs them on the decoded nodes and
checks the fixed sequence length before reading elements. It checks a
string's UTF-8 before the byte limit, as Str::new receives a decoded str.
Fixed zero-width arrays and sequences need no repeated reads. A growing
list with a nonempty count and zero-width elements is invalid.

The additional immutable game/data dependency is fixed.lsrk for
gd_seq_length. sequence.lsrk projects GDSeq from the existing types file
for that library. The codec and shape snapshots remain the ones used by
the lead's prelude. No compiler change or duplicate shared core type is
needed. The Rust adapter still supplies T::shape and materializes T after
admission. The declaration must describe the payload. Arbitrary custom
Data hooks with a wire format that disagrees with their declared Shape
are outside the shape reader's evidence.
