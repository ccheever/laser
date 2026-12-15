# Pose audit response

The independent audit at `aa1a78cb3` confirmed the two source files and
three test files at rung 3. It found gaps in the checks and no numerical
or codec disagreement. [Coverage](coverage.csv) retains the five
confirmed rows. The integration merge from `f871cbfb9` resolved the
shared bookkeeping issue in finding 6.

## 1. NaN in the maximum fold

I first replayed the edit removing `or a!=a` in isolation. It passed
the old Wasm comparison. [The Rust capture](oracle/harvest.rs) now
passes a local X turn with scale `(NaN,0,0)` and with unit scale through
parents including `(1,2,3)`. It also projects the matrix with a NaN on X,
`1e30` on Y and Z, and translation `(1,2,3)`, both with and without the
origin fault. The unmodified Rust arithmetic supplies the expected
matrix flag and every output word. The edit now fails on packet 13835.

## 2. FarScaleAtOrigin

Changing `1e-10` to `1e-9` passed the old comparison. The new diagonal
scales have words `50000000`, `507fffff` and `50800000`. For the first two
the inverse factor is 2⁻³³. For the last it is 2⁻³⁴. Rust keeps `(5,6,7)`
on the first side and clears it on the second when the fault is active.
The fault-free controls keep it throughout. The edit fails on packet 13857.

## 3. Unequal third scale

The short replay accepted dropping `s.y==s.z`. It now compares the X
turn under both `(2,2,3)` and `(2,2,2)`. The first parent needs a matrix
for the unit-scale child, the second admits direct composition. The
first mismatch under the edit is packet 13844, in the NaN-scale case.
The full native old_step check remains in place.

The 30 extra packets are in [samples.hex](oracle/samples.hex) and the
[packed Rust stream](oracle/packets.bin.gz). Both the fast probe and
the full check read them. [mutate.py](oracle/mutate.py) builds each
of these edits and requires a comparison failure. Two more audit edits
could preserve the returned bits while changing a guard. Private tests
now exercise the dead-axis decision on zero, NaN and a live axis, and
the polar stop decision on equal columns with finite or NaN translation.
These two checks require an edge mismatch. A compiler failure or trap
does not satisfy the mutation runner.

## 4. Generated codec comparison

[codec.rs](oracle/codec.rs) links the unmodified crate and the production
native library. Each of Transform and WorldPose receives 1,310,720
seeded byte inputs with offsets 0 through 7 and lengths 0 through 64.
Cases include arbitrary words, both zero signs, subnormals, infinities,
signaling and quiet NaNs, truncations and trailing bytes. The check
compares raw decoded words, canonical re-encoding, skip, reader offsets
and the exact DecodeError, using the adapter's own progress mapping.
It checks that a refusal publishes no words. A mismatch prints the seed,
case, offset and input. Counts include 1,048,576 successes and 262,144
refusals per wrapper and 2,621,440 skip comparisons in total.

## 5. Returning Rust answers without K

The ordinary Cargo tests can pass with the original Rust bodies.
[calls.py](oracle/adapter/calls.py) instruments a disposable binding
after each successful K status check. [calls.rs](oracle/adapter/calls.rs)
clears the trace for each adapter operation and checks the specific
exports used by that operation. All 44 expectations across 30 K exports
must be observed. The check then replaces both adapters in the scratch
tree with the unmodified Rust files, runs the same calls, requires all
44 expectations to be missed and restores the adapters. Compilation
failure, a missing test or an incomplete export set fails the check.
The ordinary core, dependent and release runs use uninstrumented bindings.

## 6. Ownership, vendor drift and descriptor fields

* [evidence.py](oracle/evidence.py) checks the source hashes, line
  counts, exact GROUPS.tsv ownership and absence of Pose paths from
  both the root and sibling ledgers. The lead removed the generated
  copies from the root CSV in the integration merge. The aggregate
  report is now generated separately in scratch. Each of the five
  files has one authoritative row.
* Refreshed `vendor/data/types.lsrk` including GDOrder. All eight
  vendored files match their game/data and game/math sources at
  `aa1a78cb3`. The projection is unchanged. The stale-base list has no
  Pose entry.
* [schema.rs](oracle/adapter/schema.rs) checks K against the original
  shapes and emits the Rust tag and inline constants from K. The
  positional name follows the tag. [wire!](oracle/adapter/pose.rs)
  validates all seven fields at run time, including the Pose child,
  field count, default presence and positional form. Rust still provides
  the static trait declarations and generic field migration cursor.

## Additional mutation search

I ran kmutate on each file in [join](join) with seed 2 and the
[committed-vector probe](oracle/probe.py). Added private cases for raw
integer bits that look like an f64 NaN, all 16 near-unit cache entries,
quaternion norms below and at the minimum normal square, and each
supported codec kind. The final run rejected 234 of 240 edits, with
no timeout. [The survivor ledger](mutation-survivors.tsv) explains
the four math and two skip equivalences and retains the earlier seed's
root fast-path equivalence. See [README](README.md) for reproduction.

## Verification

The full run used a clean archive of `b649f6789` on Linux x86-64
with compiler `2f0700f0` and Rust 1.100.1. The build with RUST_TREE
unset produced identical K source, static library, ABI bindings and
Wasm. The 239 replay blocks passed on all three arms. The core suite
passed 887 tests and Drift passed 16. The explicitly selected upstream
mid-tick diagnostic failed identically on both sides, as recorded in
[evidence.json](evidence.json).

After merging `f871cbfb9`, I compared the production and replay joins
with the archive, reran the changed World join on all three arms and
regenerated the receipt with the root ledger check enabled. The receipt
was byte-identical. The lead's generated report has 166 rows. All five
Pose rows are at rung 3 and each occurs once across the 423 checked-in
Exact3 coverage tables.
