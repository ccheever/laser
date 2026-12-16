# Preparing one element

The governing design is PLAN.md and the ownership guidance in LLP 0041,
“What the ports taught us”. LLP 0041.004, “One decision before verification”,
keeps row indices at u32. The source join imports the shared records.
The directory and layout graph examples separate a committed prefix from
temporary work. Neither example owns a node input used here.

## Inline runs

The attr_cuts authoring fixture supplies a strong run inside a p. Its
color-scheme refusal also occurs under text, strong and em. A column
allows the same run with a scheme. Both mapping modes yield the same
classification. Rust still parses the source, checks it, expands it
and constructs the diagnostic. A missing p parent is visible to the
differential. This test alone says nothing about a node's final sites.

## Ordered bindings

The Rust driver inserts the original BTreeMap loop from nodes.rs into
a row projection and verifies each moved origin. K uses open addressing
and publishes input ordinals plus a competition bit. With n inputs it
uses two n-word output buffers and a private power-of-two index of at
most 262144 words. The upper bound follows from the 17-bit key domain.
A failed allocation or invalid projection publishes no prefix.

The 106 vectors cover both authored modes, empty input, repeated prop
and style IDs and 48 seeded lengths. On the first Linux run, nine
alternating pairs of 400 passes over the 53 inputs took about 16.6 ms
in optimized Rust and 5.8 ms in K including ABI and output collection.
See oracle/bench.tsv for Rust ns, K ns and checksum. Peak RSS for the
combined process was 1536 KiB. These numbers include reification of
Rust rows and the output buffers. They cannot isolate the languages,
individual memory peaks or integrated performance.
