# Motion port findings

## Pointer velocity

[observed] The earlier [spring experiment](../../spring/README.md) borrowed a Rust history. This port keeps the oldest index, length and sixteen time/x/y triples inside a K value. Nonfinite z or w still refuses a push. After validation those components and the color flag cannot affect estimation. The next K value publishes the entire change. Reset forgets every slot. The adapter holds a generated record and performs only conversions and forwarding. All six K functions have no heap use. The four exported functions certify no allocation and no trap. Lean approved 9 of 9 sites on each target in the tracker-only build.

[observed] The original engine test module ran through a recording public tracker in 21 cases, one of which uses it directly. A further seeded and boundary test covers time ties, invalid values, full-ring replacement and eviction, reset, old and future samples and degenerate weights. [171 operations](oracle/velocity.txt) agreed across three Laser arms and wasm32, including both signs of zero and canonical NaNs. Seven mutations failed. Both the 273 motion tests and 13 web-motion tests passed with the Rust tracker bypassed. Other owners still ran in Rust. This gives no full engine replay credit.

[observed] The [measurement rule](PLAN.md#acceptance) preceded the [raw nine rounds](baseline.json). Median ns per seven-sample drag were 110.09 in stock, 100.36 in the duplicate stock control and 171.95 through the K adapter. Paired median change was +59.3%, with ranks 3 and 7 at +49.5% and +80.0%. Control was +0.6% with ranks −11.4% and +4.8%. All output checks matched. The inline record takes 392 bytes against a 24-byte Rust vector header excluding heap storage. Process median peak RSS was 2,015,232 bytes with K and 2,146,304 in both Rust controls. Process peaks include the runtime. There is no measured heap delta or whole-engine memory result.

[inferred] Returning a large record across the foreign boundary on each event could explain some of the loss. Inline arrays would simplify index selection. A bulk call inside the eventual K engine needs separate measurement. Keep shipping Rust. This result does not justify dropping the ownership checks.

## Reproduction limits

[observed] The full workspace command `cargo test --offline --locked -p exact-motion` failed before compiling with `failed to get ibex-bc as a dependency of package exact-js-ibex` and `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`. The isolated package closure avoids unrelated Git resolution. The per-file line counts follow the assignment, which counts the empty segment after a final newline. The compiler update to dc92ac9 accepts fixed-width integer record imports. MotionValue and the tracker need floating fields and cross-file record signatures, so the checker joins sources.

## CSS words and the first join

[observed] Group 02 and group 01 compile into a single library, using one unmodified types.lsrk. The checker prepends the required number sources and emits a single Rust binding for both groups. UTF-8 validation and decimal rounding come from the unchanged K number port. Motion admits syntactically valid overflowing numbers and leaves infinity for the calling grammar to diagnose. A finite-only CSS helper would silently reject them too early. UTF-8 input borrows end at return. The Rust adapter packs a borrowed string table and resolves the K-selected index. Production K needs neither retained pointers nor heap scratch for this call.

[observed] 132 vectors cover all the original word test literals, all keywords and function names, Unicode, signed zeros, subnormal values and seeded decimal inputs. The joined three-arm and wasm32 replays and both integrated Rust suites passed. Eight additional mutations failed. Native and wasm32 verification retained runtime checks in numeric and slice operations. There is no timing comparison for the keyword packing path.

[observed] The dependency sources in vendor/num and vendor/color are unchanged copies of the K implementations at the starting Laser tree, including the libm license. Base snapshot 001 supplies text helpers. The word group uses num_utf8 already present in the number dependency.

## Deterministic math

[observed] K now computes all six functions of the motion math profile. The vendored color trig kernels supply sine and cosine. The color transfer functions restrict their input range, so math.lsrk extends the exponential reduction to negative scales, handles subnormal and exceptional logarithms and ports expm1 from libm 0.2.16. The libm source notice is in vendor/color/LIBM-LICENSE.txt. No host math answers enter the K call.

[observed] 509 inputs including the inline Rust fixtures, neighboring threshold values, subnormals and seeded full-width patterns matched all six outputs. NaNs compare canonically. Each kernel has a refused mutation. These probes do not exhaust the binary64 domain or test floating exception flags. Debug builds of both Rust suites still pass with all math bodies replaced. The velocity baseline predates this join.

[observed] The initial freestanding build [failed to link](oracle/missing-runtime.log) with `undefined symbol: __multi3` for checked u64 multiplication. Local wasm_runtime.lsrk computes both halves from wrapping limbs. The C shim implements only the compiler calling convention. Node checked 1,024 full products modulo 2¹²⁸. The rebuilt Wasm library and joined replay succeeded.

## CSS easing

[observed] Adapted the previous motion experiment’s Bézier solver, steps and repeated-stop search in easing.lsrk. K now owns validation order, keyword selection, progress on either side of a discontinuity, diagnostic text, serialization and short-buffer retry. Bad public piecewise progress without an upper bound returns absence and the adapter preserves the Rust panic. Rust retains caller-owned enum storage, packs the slice of pairs, and materializes a String only from a successful writer. Number spelling uses the unchanged num writer. A whole f32 below one billion uses the integer path, which also removes the sign from negative zero.

[observed] The harvest instruments public progress and validation calls in a scratch copy of all nine original easing cases. It never patches the oracle crate. 317 records carry both progress answers, validation error, finiteness, CSS and diagnostic bytes. Three arms and wasm32 matched. Eight additional mutations failed. The final argument-count test needs two more parsers, so the test file stays partial. Both original Rust suites ran without any edits to their tests. There is no evidence here about the latency or allocation cost of packing unbounded stop lists. The differential checks cover up to 65 stops.

## Springs and UIKit

[observed] Spring sampling adapts the earlier spring experiment. K handles overflow rescaling, the three damping regimes, diagnostics, a first-rest scan at 240 Hz and the final snap. It sizes the frame list before publishing any pairs. A short call returns the negated required frame count and leaves the output unchanged. The adapter converts the successful buffer to a public Rust list. The first [adapter compile](oracle/spring-abi.log) failed with E0308 because MotionSpringSample crosses by value. Passing the value fixed it. The original test covering engine-driven lowering still depends on the Rust engine.

[observed] The UIKit solver reproduces the probe’s fixed iteration limit, the failed-root decision, the final critical crossing and Core Animation’s swapped coefficients for the overdamped branch. The resolution buffer holds the physical coefficients, speed, an optional end and branch. K performs every validation before writing. A status code carries refusals to the adapter. No UIKit framework dependency runs in the replay.

[observed] All 11 spring and 14 UIKit cases ran during harvest. Stock returned 14,049 spring records including complete frame and stop lists, and 22,755 UIKit records including the pinned probe data and seeded extensions. All three native arms and Node wasm32 agreed. The six-module library rejected all 47 mutations. The integrated scratch workspace passed 273 motion and 13 web-motion tests without editing their test bodies. These observations cover the particular empirical fixtures. They cannot establish equivalence to every OS version.

## Absolute paths

[observed] Each command uses one verb byte and seven parallel doubles. K checks both input shapes and shared capacity, writes only a fully reserved result, then publishes row and byte counts. All seven components interpolate, including unused arguments. Only arc flags switch sides at 0.5. Rendering writes the active arguments with the K num formatter. It normalizes negative zero and encodes even unknown high verb bytes as UTF-8. The caller supplies storage and drops the previous buffers. The scratch adapter copies between public Rust vectors and those buffers.

[observed] The inline Rust path test contributes its actual pairs. The 352 vectors also include every verb byte, seeded coordinates, overshoot, nonfinite unused arguments and mismatched paths. Two K tests cover differential replay and refusal/retry. Eight additional mutations failed, the three builds and wasm32 agreed, and both Rust suites passed. A first test build gave `invalid lowered Beam [LSR0002] expected binding name; found “out”`. The binding is now named result. Transitions and path tracks are still Rust, so the engine test file remains open. A mismatched interpolation call violates the Rust method's precondition. The K entry refuses it before publication.

## Property values and color

[observed] K keeps both wire and engine-only discriminants, the CSS alias, shape information and the separate premultiplied Oklab flag. A mixed pair converts to Oklab before the arithmetic. For an arbitrary Rust callback K produces the ordered arguments, the shim invokes the closure, and K consumes four replies. A panic publishes nothing. The Rust adapter transcribes the public constants, spans and value representations. The three const constructors become runtime calls, so their use in compile-time Rust expressions is untested and unsupported through this adapter.

[observed] Property inputs cover all 256 wire bytes, each spelling, axis tags, mixed color spaces, seeded pairs and the exact order of callback inputs. In [the first join](oracle/duplicate-lean.log) a private helper clashed with an easing helper. Renaming it left a [stale mutation](oracle/property-seed.log). Both mistakes are now checked before compilation. The full color library joins in the order supplied by its vendor manifest.

[observed] The host keeps one process-wide atomic cell. K asks it to publish the canvas bit and then the motion bit, preserving the order of the two original OnceLock installations. Races retry the same idempotent request. This approach stores no callbacks. There is no cross-process persistence or concurrent stress evidence. Buffer and state publication stay in K. The adapter only performs atomic access, conversions and forwarding.

[observed] All inline color and canvas test literals are harvested and tried before and after linking, with additional wide forms, seeded colors and all 256 alpha bytes. The first [replay](oracle/color-first.log) failed on record 169. The written alpha of 0.5 in oklch(0.7 0.1 200 / 0.5) remains 0.5 for the animation, but even parse_exact on the canvas takes 128/255 from the clipped wide pixel. Switching to its pixel alpha fixed the comparison. This failure would not have been visible in a test comparing only final byte readbacks. A scratch Wasm debug build failed with `<stdin>:3240:37: error: expected ';' after top level declarator` because a hyphen in the source stem reached a C symbol. Using an underscore worked.

[observed] The ten-source integration passed 39,487 rows, including 593 property records and 609 color records. All 88 mutation checks refused the altered answers. Native and wasm32 had 1,663 approved sites, 423 residual checks. The 273 and 13 tests passed in both workspaces. The original paint tests still use the animation parser and engine. The new silent-failure notes prompted a check for dynamic eq_at needles, missing motion calls, f32 constants, i64 slices and arena limits. No such use was found in the joined K.

## Transition declarations and active state

[observed] The K selector covers engine-only path, border sides and the two halves of box-shadow. It chooses the last applicable declaration. Validation retains error precedence and duration rules. Running start converts a mixed pair and its reversing origin into Oklab, resets the mixed spring velocity, scales negative delay and measures settle time on all active components. The pending clock can freeze a sample while moving its public deadlines. The adapter presents the Rust structs as fields and packs borrowed easing stops. Policy and all state calculations are in K. The engine still decides when to replace or remove a running value.

[observed] The public Rust oracle harvests literal declarations and list matching. The private Running type is inaccessible to a dependent, so the observer also compiles the unchanged pinned transition.rs by path against the stock property, spring and easing modules. The 645 records include 200 running states and full lowered frame arrays. Twenty additional mutation checks failed as intended. Both unchanged suites passed with the module bypassed. This is evidence about the transition module. It does not cover each engine interruption sequence differentially.

[observed] Two early K checks on the joined scratch file reported `K line 6573: expected a function name and return type` then `K line 6602: use an explicit return, binding or assignment`. A writer takes an explicit unit return and the caller binds its result to an underscore. The linker now reserves 1 MiB for the Wasm stack, including large replay buffers. Library callers still supply variable-size output storage.
