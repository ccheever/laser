# Receipt study

The pin slice compares the three test inputs, boundary bytes and seeded mismatches. K borrows both digests, scans for lowercase hex, and compares bytes with base snapshot 002. Error strings and all stateful checks remain to be covered. The two seeded edits change length and mismatch decisions. See evidence.json for the three runs and Lean counts.

The registry workspace helper and runner started from documents-parity. The scratch clang launcher selects the Xcode linker on macOS because LLD 21 rejects the SDK stubs. It preserves the sanitizer, forced checks and optimization flags. The isolated workspace uses the pinned registry dependency graph.
