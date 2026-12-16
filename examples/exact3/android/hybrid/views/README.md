# Native views

See the [public interface](../README.md) for all names. K accepts the
host capability query and splits a borrowed payload at the first NUL.
The properties are opaque bytes. Missing or empty properties select
the literal empty object.

The snapshot lends native payloads, parent and child links, covered
roots and authored flags. The flag walker returns an ordered dirty
list or a new set of remembered ancestor flags. The tail writer
accepts the previous membership and revision streams and publishes
its draft together with the membership change bit. The reader
returns node IDs and borrowed UTF-8 ranges in wire order.

## Interface

The first 17 words identify the scene kind and side tables, display
mask, entry and coverage changes, and lengths of the following
regions. A snapshot row holds 12 words. These are node, presence,
kind, parent, cover bit, authored state, inherited inert bit, remembered
flags, child offset and count, payload start and length. Live IDs,
changed native IDs, removed table and ID pairs, authored IDs, node and
kind pairs, projected IDs and children follow. The session holds one opaque
`AhNodeSet` backing store for live IDs and one `AhPathFlags` directory
for the last reported state of each ancestor. The K merge operation
combines live IDs, remembered paths and event keys in ascending order.
The adapter supplies scene rows for those keys. Each replacement asks
for any missing capacity before publishing a new directory. A missing
row differs from a retained row with two false flags.

The first bit of each scratch word is membership. The next two request
publication or retirement. A path walk marks visited rows with bit
three, stores the remembered flags from bit four and appends dirty IDs
in visit order. Forced self updates precede the shared-ancestor check.
The encoder reports the byte count below the membership change bit.
All ones requests a new draft. On decoding a zero result means malformed
input. An all-ones count requests more storage. The decoder uses base
snapshot 007 to sort a permutation of all IDs. Duplicate detection
covers both halves and leaves the wire order unchanged.

## Comparison

Run `./views/check.sh` from the crate root for the differential, Wasm
and replacement tests. `./views/check.sh audit` also seeds new copies
of the mechanical changes. `./views/check.sh bench` prints nine pairs
of Rust and K nanosecond samples for 200,000 payload splits. The K ABI
validates UTF-8. The Rust signature already requires valid UTF-8.

The adapter projects the scene and passes the resulting K marks to
`ah_live_publish` and `ah_path_publish`. K releases the old membership
and clears remembered flags on reset. The Kotlin and JVM source checks and
the ignored handset journey do not supply a complete K replay. The
additional parent-cover test runs against both implementations and
checks the acknowledged and unacknowledged walks separately.

The native harness also runs one million turns over live and retired
versions of the same map snapshot. Each turn compares the original
writer and walker to K on membership, dirty order, revision relevance
and exact EXNV bytes. It compares all keys and flag bits after both
reported and deferred changes.

The three implementation files have 300 K lines. The three Rust
adapter files contain 319 lines and reuse a 34-line shared loan.
Test scaffolding uses 516 Rust lines, 254 K lines, 106 Python lines
and ten shell lines. These counts
exclude generated bindings, the unchanged base permutation provider,
vectors and the parent check.
