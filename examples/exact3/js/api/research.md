The mode lookup uses a NUL-delimited name table and five bytes of policy per row. Explicit lengths reject embedded NUL. The comparison helper avoided a Lean cutpoint failure. Vectors query every row with all mode and actor combinations, enumerate both tables and try unknown names. Measure alternating release batches of 50,000 global_access calls with checksum agreement and shared process peak RSS. Engine API, JS Value and plan K files are vendored unchanged. The native bridge uses the shared plan value decoder, validates a list root and walks its arena to produce a pre-order tape. For Wasm, decode.lsrk reads directly into the tape with the shared sticky reader because Arena fails Wasm code generation. Both paths replayed the same 81 tests on three arms. The caller-storage version also passed on Wasm. Seventeen seeded mutations were refused. An earlier mutation matched the portable function while replaying the other decoder and survived. It now runs in the portable suite and a separate mutation targets the native projection.

K owns the dispatch protocol including probe order, immediate retirement, retry, failed replacement accounting, key selection, structured log arenas and release. A malformed leading byte never calls the engine. A truncated list with tag 6 reaches the engine. The session stores configuration and module bytes at construction and reissues them for factory and bytes-call requests. A fresh module projection costs a copy per call. The adapter still owns typed Shape values, factory and VM. The K signature stores a handle, arity and optional result handle. It converts the K node tape into Rust Values without calling Value::from_bytes. No identity test for pooled nodes. The adapter retains a Rust projection of the log for &[CallRecord]. The K owner is native only. The direct session harness checks fresh and duplicate creation requests, two independent owners, configuration and module snapshots, signature key matching, refusal during pending publication, invalid text, retry, and duplicate publication. The portable tests exercise the same step function, argument decoder, fault formats and global table. Typed records use a fixed join because the plan reader has nested fields. Number formatting and UTF-8 validation use base snapshot 002. Missing text.lsrk caused the initial joined reader to fail no_alloc certification. Unmodified tests pass through the adapter (6 crate, 170 Ibex, 1 upstream ignored). The Rust adapter retains constants. GlobalRule::access loses const evaluation in the bridge.

The raw sample below includes the ABI. K scans individual bytes in a loop and was slower on all pairs. The RSS is for both implementations together on a second invocation. No allocation or speed parity conclusion.

~~~
global_access 50000, Rust ns, K ns
887982,11405579
829344,10801063
838458,10979040
1258037,11217007
745719,12066301
889574,11580032
899950,11146842

peak RSS KiB 1536
~~~
