# Conformance audit response

The independent review confirmed both production rows and the 15
replayed Rust files. It found no differing public result on the schedules
it tried. The checks below also exercise two limits directly by calling
the private reference or substituting a deliberately invalid generator.

## G1. Mismatch text and typed replies

The lib.rs coverage note now names the host work. Rust owns the typed
Wire encoding, std and store-api Debug implementations, static operation
labels and external callbacks. The K driver chooses what to compare.
sc_reply checks the complete byte streams, including variant tags and
lengths. sc_preview and sc_difference implement the 512-byte cut, UTF-8
boundary, ellipsis and joined diagnostic. The adapter no longer pre-cuts
the text at 516 bytes. It passes the input up to the ABI length limit.

The complete row covers the conformance driver's own behavior. It makes
no claim for the Rust implementations of external traits. The generated
preview and difference comparisons, the defect transcripts and the
successful-result mutations exercise this boundary.

## G2. Reference batch before candidate batch

A separate Cargo example substitutes invalid operations in the first
generator step for both drivers. Its candidate builder panics if called.
Before the fix, the K-backed driver called that builder. The Rust driver
reported reference batch. The committed vectors record the four Rust
answers, including an empty key, an oversized key, a reserved prefix
and a batch over budget. A later invalid key checks refusal order.

K now requests the independent reference validation first and charges
each submitted operation through sc_batch_entry. The adapter only calls
the candidate builder after that request succeeds. The model publishes
after both constructors succeed. The linked example in oracle/invalid.py
compares the complete error strings. The K replay also checks exact
credit, one byte over, duplicate charges and key-before-budget precedence.

## G3. Reference storage and range capacity

Before the fix, the private model refused a 131,073-byte value and
returned 280 of 281 rows. The new oracle/growth.rs tests compare it
with the actual Rust memory store. They repeat both writes, scan in
both directions and test limits 279, 280, 281 and usize::MAX.

The adapter grows its loans before the call. A packet uses two more
header bytes per entry than the internal format. Existing storage plus
the full packet bounds a merged table, including an all-new batch.
The offset loan allows one triple per possible row, bounded by the
requested count and the live registry byte count divided by seven.
Each packed row needs a six-byte header and a nonempty key. The private
model still uses u32 slice offsets and refuses unrepresentable capacity
or allocation failure. The two lease slots cover the overlapping writers
in one drive. No row or byte limit depends on the generator's key pool.

## G4. Sibling memory code

The vendor directory now includes the sibling's types, registry, reads
and writes with the local API prefix substitution. The short read loan
returns the larger of the immediate requirement and double the loan
when doubling fits. The K test sc_credit_edges observes both branches.
There are no vendored base snapshots in this crate.

## F1. Entry and returned result

The integration runs each early-return fault and a separate change to
each successful return value. The latter calls K first and preserves its
status. The check requires a failing caller or a different transcript.
The transcript includes the diagnostic text and the keys observed by
a recording store, including lookups for missing keys. This observes
changes even when the error category or the result of a lookup is the
same. The evidence records separate witnesses for the two fault classes.

## F2. Generator stream in the linked driver

The extra linked test encodes the Rust Step values decoded by the real
adapter. It compares all recorded schedule prefixes with the stock Rust
lengths and hashes. The runner then rebuilds the K object with the shift
changed from 30 to 29 and requires that specific test to report a stream
mismatch. It restores the archive before running the binding checks.
The unmodified Rust suites and the million complete step comparisons
remain separate.

## F3 and F4. SQLite faults

The SQLite response records the hex boundary vectors and the proof
for the serial-width edit.

## F5. Host identity

The independent review reproduced the previous Linux counts on macOS
arm64. The new evidence records the current Linux run, rustc --version
and K_PIN. The review did not run this revision on macOS.

## Additional mutations

The second independent sample is in `oracle/kmutate-5.tsv`. Each of
the four implementation files received 40 faults. The unchanged copies
passed and 144 faults failed immediately. Ten more failed with tests
for the driver state length, script transitions, both message previews,
range registry shape, request order, maintenance exhaustion, snapshot
loans, a key at the end of the buffer and a row with exactly 12 bytes.
Six edits were equivalent. The reasons in `mutation-survivors.tsv`
cover the zero byte at key index 21, the unused durability field in
two operations, an exhausted cursor, a redundant index assignment and
the invariant for the script's return value.
