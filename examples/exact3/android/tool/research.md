# Android tool experiment

## World names

The comparison covers the private Cargo name predicate through the public world_stem entry. K trims Unicode scalars with base snapshot 006, validates every byte, strips the prefix once and returns offsets into the immutable caller input. Rust still materializes owned results and formats errors. No allocation or release crosses this call. Caller-local storage follows the reserve-before-publish pattern of directory.lsrk and layout_graph.lsrk. No example source was copied.

[Paired samples](oracle/bench.json) include Rust result allocation and formatting on both sides. Each arm ran 330,000 calls per sample. K was slower on all six pairs. Process high-water RSS includes the executable, startup and allocator, so this comparison cannot isolate a per-call allocation cost. It says nothing about integrated APK performance. No optimization was attempted.

The short prefix check first trapped on a one-byte name. The revised guard and the invalid UTF-8 test protect different boundaries. See the [mutation run](oracle/world.tsv). The Rust oracle uses actual test literals and also compares a seeded million strings against the native ABI, including the full public error. Pilot and the two native test builds compare the packed result on the smaller committed corpus. The compiler pin comes from the environment because the generated binding header names the working tree.

## Dependencies

base/text.lsrk is unchanged from snapshot 006. No local substitute is needed for the world name algorithm. App JSON, workspace TOML, package discovery, generation and file effects remain Rust at this checkpoint.
