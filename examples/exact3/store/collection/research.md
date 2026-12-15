# Collection port study

## Prefix baseline

Model fixtures supply collection IDs, supplemented with boundaries and 48 seeded
draws. All 59 distinct outputs match on three native arms and Wasm. Changing
the family tag fails. The store subset uses the original manifests, tests and
versions. The root workspace failed offline with `can't checkout from
https://github.com/expo/ibex3: you are in the offline mode`. Cargo fetch in
the subset supplied missing hashlink 0.12.3 and nix 0.31.4 once.

[Raw pairs](oracle/baseline.txt) measure a million prefixes per arm with
matching checksum. K took 3.53–3.87 ms versus 3.03–3.31 ms for Rust. Both
use six stack bytes for output. Combined peak RSS was 2,048,000 bytes.
This includes the generated K boundary and does not isolate allocator costs.
A path error in the first bench build (`couldn't read .../native/col.rs`)
was fixed before measuring. No integrated timing or parity claim.

The examples illustrate reservation before mutation, ticket lifetimes and
dual indexes. No original example was modified. Vendor contains unchanged
API K sources and base snapshot 002 text and SHA implementations.
