## Ownership and cross-target replay

K owns the dispatcher. It requests a probe, a replacement, a bytes call or a drop and accepts only the expected completion. A malformed leading byte never calls the engine. A truncated list with tag 6 reaches the engine. The open JsEngine trait and caller-supplied factory remain host effects. The session stores configuration and module bytes at construction and reissues them for the factory and bytes call. Signature keys, argument order and optional result are held in K. The host can lend immutable Shape handles without exposing Arc storage. The typed Rust record view is reconstructed from the K log, including each source name, fault, counter, retirement flag and line. The bridge retains this view so it can return a borrowed Rust slice. Each module projection costs a copy per call. The native session test covers cross-session isolation, double initialization, invalid metadata, rejected completions, duplicate publication, invalid line lists and a retry. The small-budget variant forces partial writes during signature creation and publication.

The mode lookup uses a NUL-delimited name table and five bytes of policy per row. Explicit lengths reject embedded NUL. Extracting a comparison helper avoided a Lean cutpoint failure. Vectors query every row with all mode and actor combinations, enumerate both tables and try unknown names. Rust const evaluation of GlobalRule::access is unavailable across the ABI. At runtime this method calls K.

The unchanged Engine API, JS Value, plan and base snapshot 006 sources are in vendor. The native bridge projects the shared plan value decoder into a pre-order tape or two columns. The portable decoder uses the shared sticky reader directly. It dates from an earlier compiler with no Wasm arena support. Keeping it gives an independent replay on Wasm. Both replay 88 vectors on native O3, ASan/UBSan and Pilot. The portable version also runs on Wasm. A private portable case supplies invalid operation IDs, tags and text with ample output. A separate native case checks short and exact columns. The stateful session runs natively. Identity of pooled nodes is untested.

The Rust rule constants now come from the compiled K tables. The adapter exposes access at runtime, so the public const qualification is still missing. This makes execution_mode.rs partial. No local replacement for a missing Exact3 dependency is in use.

Earlier failures included an omitted base text dependency and an edit to the inactive decoder in a mutation trial. The latter is now tested against each decoder independently. After changing the signature ABI, Cargo discovered an old session example during a warm integration build. The driver now stages it before Cargo tests. A separate limited-budget invocation initially failed with KeyError for the limited selector. It now resolves the same JaSession reachability set as the owner mutation driver. The original dispatcher mutation escaped because each turn clears the initial retirement flag. A direct initial-state check now distinguishes it. Both decoders now test insufficient node space and the renderer tests exact and insufficient capacity. See mutation-survivors.tsv for equivalent changes.

## Generated comparisons and runtime checks

Both decoders consumed the same million generated lists and damaged byte streams. The generator covers all tag bytes, the 64-level nesting boundary, invalid UTF-8, count limits and nonfinite numbers. Rust rejects NaNs and infinities, so there is no NaN result to compare. For each accepted list the comparison reconstructs canonical bytes from the K tape, including the sign of zero. It checks BadArguments text on failure. A second million lookups includes known names, embedded NULs and unknown globals. The separate entry example exercises all 13 adapter bodies, including runtime access on a supplied row, fault formatting and the borrowed record view. Module, line and record lengths cross a checked ABI. The first bridge reserved twice the byte length in words and refused that product above i32::MAX. K now counts nodes before allocation. The million inputs also check the count and separate tag and payload outputs. Each slice must still fit a u32. Host memory exhaustion and inputs near 4 GiB are untested.

The live trace must change when any of 13 adapter entries is bypassed or when any of 15 K answers is altered after the call. The latter caught the audit's ignored-result pattern. See AUDIT-RESPONSE.md for the changed ownership and checks. Across seven implementation files kmutate sampled 240 changes. Tests refused 238. The two equivalent changes are listed separately in mutation-survivors.tsv.

## Update 6 results

Compiler 335a4d45 and rustc 1.100.1 (20ddd0171 2026-11-25) on Linux x86-64. The 88 main tests and 1 additional ABI case passed on native O3, ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each have 303 approved sites and 213 residual checks. The native residuals include 138 arithmetic overflow checks, 57 index checks and 18 slice, call or divisor checks. These remain runtime obligations. Both the crate and its dependent passed through the native adapter. See evidence.json for commands and individual counts.

## Measurements

Seven alternating release pairs from `./check.sh bench` on a shared host. The median was 1,355,035 ns in Rust and 13,100,719 ns in K. Both implementations run in the same process and check matching results. The wait4 peak below can include the launching process before exec. A separate direct run under GNU time peaked at 1,536 KiB for the combined binary. There is no per-language memory attribution.

```text
global_access 50000, Rust ns, K ns
1326151,12408220
2149847,14102813
1439662,13105777
4073015,9721455
1347654,16197669
1039812,13100719
1355035,12871615

peak RSS KiB 21504
```
