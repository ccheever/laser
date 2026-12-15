# Response to both independent replay audits

The reports examined the same replay sources at f871cbfb and 513a16a27.
The findings below use the later report's numbers unless explicitly
identified as earlier. The crate remains partial. See [coverage.csv](coverage.csv)
for Rust owners and [evidence.json](evidence.json) for the actual run.

## F1 in both reports and earlier F4 — pending inputs and providers

I added the count-one event with a trailing byte, the truncated second
event and the count-three truncated list to the Rust oracle. The K tests
failed in the pending batch before the provider refresh. A separate
leading-plus radix case failed in the radix batch. Both passed after
updating the two queue files and the four base files. Both delivery
settings now return the invalid-buffer sentinel on all three malformed
buffers. Well-formed reserved messages still produce 760 or 761.

[The provider check](oracle/providers.py) compares every file used by
the join against this checkout, requires the newest numbered base
snapshot and prints all byte-identical matches. It runs even for the
Rust-free build. The generated driver feeds a million lists directly to
the gate in each delivery mode. Its independent answer comes from Rust
decoding the entire list before checking reserved topics. The overlay's
typed input alone could never expose malformed trailing bytes.

## F2 in both reports, K and M3 — escaped text

K now identifies E0954 and E0955, returns the valid prefix length and
invalid sequence length, and distinguishes invalid digits from broken
UTF-8 in each hex pair. This includes errors in the decoded name, with
positions in the decoded bytes. The adapter transfers the selected
fields. Constructing a String from an invalid K success fails the check.
Rust cannot convert such a success back to the expected refusal.

The token tests cover valid escapes, incomplete sequences, one to
three invalid bytes, a split scalar, invalid hex, a leading plus and
the reported %ff and %fFA inputs. Targeted mutations remove each check
and change the diagnostic fields. The generated driver compares a
million inputs each to unhex and unname, including the complete error
Fragment and public text. It also compares the public binary and text
readers on one million inputs apiece.

## F3 in both reports — shared K exports

The old per-export trace could miss a Rust implementation of hex when
name still called gr_escape. The same applied to unname and unhex.
The harness now compiles a separate test access function into disposable
copies of stock and overlay sources. For every invocation it measures
the successful K calls on that thread between entry and return. It also
substitutes the reference answer in four negative processes. Each must
fail for the named missing call. The source [manifest](oracle/required-callers.tsv)
checks individual caller and callee counts in the constructed overlay.
It complements the existing runtime controls that return early from
each observed K export. No test files in the Cargo runs are edited.

## F4 and earlier F5 — accepted mutations

* B now fails the structure test. The generated B12 regression appends
  a required crash marker and one optional pending frame to the legacy
  fixture, then tries a second pending frame. It reseals both versions.
  One succeeds and the duplicate must match Rust's complete refusal.
* D and M6 now fail the structure test. It exercises pending tick equality
  and the immediately preceding tick, plus 16 and 17 bytes for one event.
  The overlay calls gr_frame_open. The additional gr_frame_data checks
  run in K differential tests. Rust still decodes typed InputEvent values.
* M1 lost its duplicate length predicate. The shared gr_binary_gate has
  exact and over-limit tests. The generated public comparison supplies a
  sealed 16 MiB capsule and then adds a byte.
* M10 now fails the spill batch on equality. The pinned history.rs defines
  SPILL_BYTES as 1 << 20 (1 MiB). The 16 MiB limit applies to capsules.
* J is equivalent because a positive cadence and the interval count
  bound the product by the tick range. [The ledger](mutation-survivors.tsv)
  records the argument. The other reported mutations were already refused.

## F5 — Wasm link

The portable build passes [a freestanding memmove](oracle/wasm.c) as a
Wasm shim. It handles overlap in either direction with volatile byte
accesses. A link failure or a failed Node assertion stops the check.
The audit machine's wasm-ld-18 error was an undefined memmove symbol.
My Linux environment uses the rust-lld fallback with Clang 21. I have
no independent LLD 18 or macOS result.

## Other observations

Enum discovery now uses the shared balanced tree with six lent words
per entry. Fingerprint lookup in gr_print uses binary search on triples
in gr_name_order order. The enum directory and name tests compare the
resulting positions and values with the Rust vectors.

The public binary and text readers test their u64 lengths before
borrowing input, including a synthetic 2^32 length. The Vec sink now
lends bounded windows. The generated comparison crosses windows, tests
EOF and uses offsets through u64::MAX. Other in-memory projections
still require individual slices and counts to fit the u32 ABI. I did
not allocate a 4 GiB object. This remains a host limitation outside the
protocol-bounded readers.

A recorded K export establishes only the call that ran. The per-file
inventory separates directly observed exports from helpers without a
direct integration trace. Rust still decodes typed frame payloads in
the codec, history and text bridges. These three rows remain partial.

## Additional independent mutations

I ran kmutate for every implementation file with seed 1 and the default
40 faults. The command joined the K copy under test and executed its
reachable committed vector batches. Four text survivors led to checks
for the exact rate limit, a bare crash marker, a short frame and a blank
first line. The event sample added scalar-leaf state, last-node width,
variant kind, invalid label bytes and same-id fingerprint lookups.

After rechecking the changed cases, 596 of 600 mutations failed. The
four equivalent changes are the kind-five return in cause, tag ordering
in events, an EOF read in history and a copied flag in recorder. Each
has a line in the equivalence ledger. For the two less-than operators
on events line 275 I separately ran both changes. Only the tag change
is equivalent. One capsule timeout was rerun and rejected. The final
[table](oracle/independent.tsv) includes the rerun outcomes.

The final integration merge also updated the data codec, sorting loop
and shape traversal. The Rust-free and full runs both use those copies.
Private GcSim lifetime and checkpoint helpers exist in core/history.
Replay still needs live game save and counter access, and cannot use
those private helpers with the Rust simulation.
