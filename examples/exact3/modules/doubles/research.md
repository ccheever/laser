# Double study

The schedule trial expands indices into a caller-supplied u32 buffer. K orders original, swap, and duplicate rows. Rust materializes opaque elements by index. The harness checks row counts, lengths, order and repeated entries with 14 deterministic vectors and two edits. The timing includes the copy back into nested vectors. See oracle/baseline.json for raw pairs and RSS.

The original broad false-to-true mutation hit an unused JSON literal in the vendored parser, not the K Bool default. The first run reported {"ok":true,"passed":55,"failed":0}. Qualifying the seed with the output writer targets the intended branch. The separate private probes cover request sequencing and refusal.

## Session replay

The expanded harness links the original crate, runs all four test functions with probes in a scratch copy, and replays selected values and schedules. A separate run overlays the library only and passes the four unchanged tests and the nine OAuth tests. The first session comparison covered 55 differential vectors plus two private tests across all three arms and Wasm. It refused 17 edits. Lean approved 720 sites with 368 residual checks. The effect loop requests authority before dispatch, and the replay branch consumes the reducer result without publishing its effects. The clock snapshots and orders the due set before firing. The adapter still owns the public concrete Rust maps, callback invocations and JSON value conversion. A complete all-K reducer trace would require the external reducer and module door. The vectors check hashes of snapshots recorded at checkpoints, not an independent all-K construction of the same snapshots.

The schema, engine API and door K sources are vendored. The upstream door lease implementation uses an Arena and cannot share the caller’s live Rust ModuleDoor. Local stand-ins are the admission code mapping and the command loop. Base 002 provides scalar processing, JSON quoting, SHA-256 and comparison. The local schema table uses length-prefixed fields with a caller-sized explicit expansion stack. The published L0 map images use local sorted byte pairs from the notification trial. The reset mask preserves durable data and the clock. The generic Rust element and externally mutable public collections are limitations of the current ABI. The index benchmark was faster in this sample, with no parity inference for session work.

## Snapshot encoding

K now owns the snapshot field order, binding spelling, quoting, punctuation, numeric map keys, callback triples, domain separator and digest. The earlier adapter serialized the entire snapshot. The revised loan passes raw string fields, decimal counters, entries in public BTree order and two opaque reducer JSON values. Three additional vectors cover all three bindings, numeric ordering, escaped keys, empty keys, repeated callbacks and the maximum u64. The snapshot digest in the vector comes from the original Rust library. The check passed 58 differential cases, two private checks and 19 mutations. Lean approved 796 sites and retained 377 on each target. Four unchanged tests and nine OAuth tests passed.

The refreshed engine, door and schema sources are vendored. Base 003 provides shared record definitions, quoting and hashing. Integer-only record imports cannot yet carry the borrowed declarations or the external reducer. The session's mutable public fields still require representation in the adapter and the reducer's own state remains opaque to K. In particular a callback producing a new JSON value is a Rust operation. This is partial coverage.

## Final compiler run

The last run uses base 004, compiler 378c10b84 and rustc 1.100.1 (20ddd0171 2026-11-25). See evidence.json for the commands, source hashes and exact pins. All 58 Rust comparisons and 6 private checks passed on all three arms and Wasm. The suite refused 19 directed edits. Each Lean target approved 899 sites with 423 residual checks. Integration passed 4 package and 9 dependent tests.

The generator tried up to four faults per implementation file, seed 1. Of 24 generated changes, 10 initially survived. Additional probes exercise a short stream index buffer, both purity phase boundaries, a trailing snapshot field, table reads, insertion and byte writer limits. The affected files were rerun and all sampled changes were refused. A generator refusal can include a compile error. The sample does not establish exhaustive branch coverage. The checks deliberately retain the original tests and their external dependencies. See oracle/kmutate.tsv for each first and final outcome.
