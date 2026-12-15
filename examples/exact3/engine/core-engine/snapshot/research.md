# Snapshot experiments

The first workload builds child adjacency for 128 admitted nodes, reused
storage and many equal orders. Keep all ten alternating pairs and compare
the complete directory and IDs after each pair. The [first run](baseline.txt)
used 1,544 bytes of writable tables in K and 11,352 bytes of Rust Vec storage
including the Vec headers. This excludes the shared input, stack and ABI.
Rust preallocates eight entries for every bucket including empty ones. K
also checks the row domain and produces a first-Each table. Both costs
limit the inference about the shipping implementation. K was slower in all
ten pairs. No replacement or integrated performance claim follows.

Both embedded fixtures and five seeded permutations gave the same directory
and order in Rust and K. Two private checks cover empty input and refusal.
The seeded stable-tie and first-Each faults failed the replay. K owns
grouping, stable ordering, range checks and directory storage layout.
The caller supplies capacity up front. The directory can be discarded
as one allocation on refusal. The Rust adapter currently reifies the
nested child vectors to satisfy the rest of the builder.
