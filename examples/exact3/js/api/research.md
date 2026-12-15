## Ownership and cross-target replay

K owns the dispatcher. It requests a probe, a replacement, a bytes call or a drop and accepts only the expected completion. A malformed leading byte never calls the engine. A truncated list with tag 6 reaches the engine. The open JsEngine trait and caller-supplied factory remain host effects. The session stores configuration and module bytes at construction and reissues them for the factory and bytes call. Signature keys, argument order and optional result are held in K. The host can lend immutable Shape handles without exposing Arc storage. The typed Rust record view is reconstructed from the K log, including each source name, fault, counter, retirement flag and line. The bridge retains this view so it can return a borrowed Rust slice. Each module projection costs a copy per call. The native session test covers cross-session isolation, double initialization, invalid metadata, rejected completions, duplicate publication, invalid line lists and a retry. The small-budget variant forces partial writes during signature creation and publication.

The mode lookup uses a NUL-delimited name table and five bytes of policy per row. Explicit lengths reject embedded NUL. Extracting a comparison helper avoided a Lean cutpoint failure. Vectors query every row with all mode and actor combinations, enumerate both tables and try unknown names. Rust const evaluation of GlobalRule::access is unavailable across the ABI. At runtime this method calls K.

Unchanged Engine API, JS Value, plan and base snapshot 005 sources are in vendor. The native bridge projects the shared plan value decoder into a pre-order tape. On Wasm, decode.lsrk writes the tape directly with the shared sticky reader because Arena did not compile for Wasm. Nested records and booleans require the joined build. Both decoders replay the same 85 vectors on the three arms. The portable version also runs on Wasm. One extra private test supplies invalid operation IDs, tags and text with enough output room to distinguish refusal from truncation. No identity test for pooled nodes. The session owner runs natively.

Earlier failures included an omitted base text dependency and an edit to the inactive decoder in a mutation trial. The latter is now tested against each decoder independently. After changing the signature ABI, Cargo discovered an old session example during a warm integration build. The driver now stages it before Cargo tests. A separate limited-budget invocation initially failed with KeyError for the limited selector. It now resolves the same JaSession reachability set as the owner mutation driver. The original dispatcher mutation escaped because each turn clears the initial retirement flag. A direct initial-state check now distinguishes it. Both decoders now test insufficient node space and the renderer tests exact and insufficient capacity. See mutation-survivors.tsv for equivalent changes.

## Generated comparisons and runtime checks

Both decoders consumed the same million generated lists and damaged byte streams. The generator covers all tag bytes, the 64-level nesting boundary, invalid UTF-8, count limits and nonfinite numbers. Rust rejects NaNs and infinities, so there is no NaN result to compare. For each accepted list the comparison reconstructs canonical bytes from the K tape, including the sign of zero. It checks BadArguments text on failure. A second million lookups includes known names, embedded NULs and unknown globals. The separate entry example exercises all 13 adapter bodies, including runtime access on a supplied row, fault formatting and the borrowed record view. Module, line and record lengths cross a checked ABI. Host memory exhaustion and allocations near the signed slice limit have not been stress tested.

## Measurements

Seven alternating release batches each query 50,000 globals. Both implementations include call overhead and must produce the same checksum. Peak RSS covers both implementations in a second process. K scans the table byte by byte.

~~~
global_access 50000, Rust ns, K ns
1040823,7719068
1022885,9029906
1054453,7297906
1020251,7023715
1049145,7222972
1026090,6992577
1058479,7735243

peak RSS KiB 22272
~~~

On compiler 2f0700f0 the portable program has 305 approved sites and 209 residual checks on both targets. The native plan join has 603 approved and 306 residual. The 17 hand-seeded mutations failed in the three-arm runner. The unmodified six API tests and 170 Ibex tests passed through the bridge, with one upstream ignore. Both native owner traces passed. All seven implementation files were passed to kmutate, including the declarations file with zero selectable faults. The 240 seeded changes yielded 238 refusals and two equivalent plan changes. The paired samples describe this shared machine.

The line above reports wait4 for the child launched from Python. It can include the launcher's pre-exec memory high-water mark. A separate direct Linux time run of the same benchmark binary measured 1,536 KiB peak RSS for both implementations together.
