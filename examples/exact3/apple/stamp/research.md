# Apple stamp port study

## Manifest impact

The pinned schema fits a u16 byte-offset index. K keeps one byte of impact and the original key at each offset, probes by binary search and exports the ordered constants for the Rust interface. Base snapshot 005 supplies byte comparison. No per-lookup heap or persistent state is needed. The consumer still owns its serde types. The directory and layout graph examples informed the ownership split. No code from them was needed.

The first replay used the unmodified manifest module and its build script in isolation while Cargo compiled the full graph. All 372 comparisons passed. A zero-return mutation failed 22 tests. An initial mutation sweep found missing short-buffer checks in the tests and one equivalent branch. Added exact-fit, one-short, unknown-scope and out-of-range probes. The initial nonadvancing search mutant required stopping its Node worker. The replay now runs under a VM timeout.
