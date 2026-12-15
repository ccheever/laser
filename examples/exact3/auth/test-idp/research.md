# Port study

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The second differential replays 120 provider requests in 16 traces plus
nine challenge vectors. It imports the original private protocol and wire
files in a Rust example, harvesting constants and callback lists from the
test suite. Random outputs are consistently renamed to deterministic
base64url strings before replay. K decodes the form, checks the callback
and challenge, spends grants, tracks expiry and emits chooser, redirect,
JSON and journal rows. The sorted packed arena makes insertions and
removals linear. Pruning inspects at most eight deadlines but may move
the full suffix. No claim of map or tree complexity parity.

Eleven traces initially failed because eq_at with a variable operand
compiled as a zero-length match. Using base_compare restored all cases.
Wasm reported "RuntimeError: memory access out of bounds" on the default
stack. A 1 MiB linker stack accommodates the same corpus, including
the full 16 KiB form workspace. Seven seeded changes failed. This
checkpoint covers protocol behavior before the loopback adapter.

## HTTP and loopback integration

The final oracle compares 161 provider requests in 21 traces, nine PKCE
cases, 12 request reads, four response writes and eight command-line cases.
The expanded callback set covers encoded dot segments, opaque paths,
embedded IPv4, IPv6 compression, empty authorities, Unicode and ports.
Original wire functions read and write over loopback. The seven invalid
argument cases invoke the original binary. The valid switch mapping is
harvested from its source. Four additional K tests check hold order,
shutdown, the pruning budget and refusal before mutation. A first
argument extractor panicked with `called Option::unwrap() on a None value`
while locating fault fields. It now reads the FaultConfig declaration.
The initial release-counter mutant survived with `"passed":2,"failed":0`.
The hold test now checks the next epoch after release.

The host shim performs socket I/O, entropy, time, locks, thread scheduling
and destruction. K decides what to read or write, when to park a response,
and the order of wake and join operations. Fault strings are borrowed.
The shim holds the current Rust fault record under a mutex. Private unit
tests additionally project K rows back into their original test shapes.
The integration runner links the K archive into the test provider and
uses the OAuth crate as a real dev-dependent. The differential harness
uses deterministic substitutes for random opaque identifiers. It does
not measure entropy quality or compare thread schedules.

The local helpers in bytes, fields, redirect, wire and store implement
form decoding, callback parsing, HTTP framing and deadline storage.
Base 002 supplies UTF-8, number, JSON, digest and codec primitives.
The comparison covers this fixture's protocol. General URL and HTTP
parser conformance, Unicode whitespace around headers, very large TTLs,
allocator failures and arbitrary scheduler races remain unproven.
Nanosecond deadlines saturate. Time is sampled once per decision and
entropy once per request. Very large configurations and histories must
fit in u32-indexed loans. The host obtains fresh output and scratch
vectors for each response. Copying and linear arena compaction could
dominate larger workloads. Keep the shipping Rust implementation.

An intermediate Lean check reported `auth.function 101 failed Lean
cutpoint check` plus three callers, even though all 58 tests passed.
The backward UTF-8 search now visits at most three continuation bytes.
A smaller reproducer and the exact compiler errors are in the lane's
BLOCKERS.md. The stack change above is needed on Wasm only.

The final [run](evidence.json) passed 58 cases on the three arms and
on Wasm, with all 16 mutations rejected. Lean approved 1,041 sites and
left 903 checks in place. All 15 original provider tests passed, including
three private unit tests and 12 loopback cases. The OAuth dev-dependent
passed 109 tests. No tests were ignored in those two packages.

## Baseline

[Raw pairs](oracle/bench.csv) cover 20,000 challenges per side with
output allocation and equality included. Rust took 1.41–1.59 ms and K
3.90–4.00 ms. K lost all eight pairs. Peak RSS was 2,272 KiB for the
joint process. This isolates one algorithm. It gives no estimate of
integrated request latency, thread overhead or separate heap use.
