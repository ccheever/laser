## Ownership and cross-target replay

K owns the dispatcher. It requests a probe, a replacement, a bytes call or a drop and accepts only the expected completion. A malformed leading byte never calls the engine. A truncated list with tag 6 reaches the engine. The open JsEngine trait and caller-supplied factory remain host effects. The session stores configuration and module bytes at construction and reissues them for the factory and bytes call. Signature keys, argument order and optional result are held in K. The host can lend immutable Shape handles without exposing Arc storage. The typed Rust record view is reconstructed from the K log, including each source name, fault, counter, retirement flag and line. The bridge retains this view so it can return a borrowed Rust slice. Each module projection costs a copy per call. The native session test covers cross-session isolation, double initialization, invalid metadata, rejected completions, duplicate publication, invalid line lists and a retry. The small-budget variant forces partial writes during signature creation and publication.

The mode lookup uses a NUL-delimited name table and five bytes of policy per row. Explicit lengths reject embedded NUL. Extracting a comparison helper avoided a Lean cutpoint failure. Vectors query every row with all mode and actor combinations, enumerate both tables and try unknown names. Rust const evaluation of GlobalRule::access is unavailable across the ABI. At runtime this method calls K.

The unchanged Engine API, JS Value, plan and base snapshot 007 sources are in vendor. The native bridge projects the shared plan value decoder into a pre-order tape or two columns. The portable decoder uses the shared sticky reader directly. It dates from an earlier compiler with no Wasm arena support. Keeping it gives an independent replay on Wasm. Both replay 88 vectors on native O3, ASan/UBSan and Pilot. The portable version also runs on Wasm. A private portable case supplies invalid operation IDs, tags and text with ample output. A separate native case checks short and exact columns. The stateful session runs natively. Identity of pooled nodes is untested.

The Rust rule constants now come from the compiled K tables. The adapter exposes access at runtime, so the public const qualification is still missing. This makes execution_mode.rs partial. No local replacement for a missing Exact3 dependency is in use.

Earlier failures included an omitted base text dependency and an edit to the inactive decoder in a mutation trial. The latter is now tested against each decoder independently. After changing the signature ABI, Cargo discovered an old session example during a warm integration build. The driver now stages it before Cargo tests. A separate limited-budget invocation initially failed with KeyError for the limited selector. It now resolves the same JaSession reachability set as the owner mutation driver. The original dispatcher mutation escaped because each turn clears the initial retirement flag. A direct initial-state check now distinguishes it. Both decoders now test insufficient node space and the renderer tests exact and insufficient capacity. See mutation-survivors.tsv for equivalent changes.

## Generated comparisons and runtime checks

Both decoders consumed the same million generated lists and damaged byte streams. The generator covers all tag bytes, the 64-level nesting boundary, invalid UTF-8, count limits and nonfinite numbers. Rust rejects NaNs and infinities, so there is no NaN result to compare. For each accepted list the comparison reconstructs canonical bytes from the K tape, including the sign of zero. It checks BadArguments text on failure. A second million lookups includes known names, embedded NULs and unknown globals. The separate entry example exercises all 13 adapter bodies, including runtime access on a supplied row, fault formatting and the borrowed record view. Module, line and record lengths cross a checked ABI. The first bridge reserved twice the byte length in words and refused that product above i32::MAX. K now counts nodes before allocation. The million inputs also check the count and separate tag and payload outputs. Each slice must still fit a u32. Host memory exhaustion and inputs near 4 GiB are untested.

The live trace must change when any of 13 adapter entries is bypassed or when any of 24 K answers is altered after the call. The latter caught the audit's ignored-result pattern. See AUDIT-RESPONSE.md for the changed ownership and checks. Across seven implementation files kmutate sampled 240 changes. Tests refused 238. The two equivalent changes are listed separately in mutation-survivors.tsv.

The third audit identified unchecked binding errors. The adapter now validates lengths, spans, tags, actions, handles and records before using them. Eight injected invalid K results cover the render length, decoder projection, dispatcher action and record metadata. The tests require the adapter to finish without panic and the public output to change. The additional refusal check alters the message for an invalid list. These controls run on six traces. No binding error was observed with real K in these runs. Infallible methods have conservative defaults on an ABI fault. These are recovery paths, outside the verified results.

## Round 3 verification

Compiler 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25) on Linux x86-64. The 88 main tests and 1 additional ABI case passed on native O3, ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each have 305 approved sites and 211 residual checks. The native residuals include 137 arithmetic overflow checks, 56 index checks and 18 slice, call or divisor checks. These remain runtime obligations. Both the crate and its dependent passed through the native adapter. See evidence.json for commands and individual counts. The per-file compiler pins for the mutation sweeps are recorded in mutation-pins.tsv.

## Measurements

Seven alternating release pairs from ./check.sh bench on a shared host. The median was 1,047,843 ns in Rust and 8,245,372 ns in K. Both implementations run in the same process and check matching results. The wait4 peak below can include the launching process before exec. A separate direct run under GNU time peaked at 1,536 KiB for the combined binary. There is no per-language memory attribution.

~~~text
global_access 50000, Rust ns, K ns
1016877,5147609
1001815,7543938
1432381,8245372
1047843,9357452
1580724,11878256
884528,9171372
1503328,7924510

peak RSS KiB 22272
~~~
