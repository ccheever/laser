# Motion port findings

## Pointer velocity

[observed] The earlier [spring experiment](../../spring/README.md) borrowed a Rust history. This port keeps the oldest index, length and sixteen time/x/y triples inside a K value. Nonfinite z or w still refuses a push. After validation those components and the color flag cannot affect estimation. The next K value publishes the entire change. Reset forgets every slot. The adapter holds a generated record and performs only conversions and forwarding. All six K functions have no heap use. The four exported functions certify no allocation and no trap. Lean approved 9 of 9 sites on each target in the tracker-only build.

[observed] The original engine test module ran through a recording public tracker in 21 cases, one of which uses it directly. A further seeded and boundary test covers time ties, invalid values, full-ring replacement and eviction, reset, old and future samples and degenerate weights. [171 operations](oracle/velocity.txt) agreed across three Laser arms and wasm32, including both signs of zero and canonical NaNs. Seven mutations failed. Both the 273 motion tests and 13 web-motion tests passed with the Rust tracker bypassed. Other owners still ran in Rust. This gives no full engine replay credit.

[observed] The [measurement rule](PLAN.md#acceptance) preceded the [original nine rounds](oracle/baseline-initial.json). Median ns per seven-sample drag were 110.09 in stock, 100.36 in the duplicate stock control and 171.95 through the K adapter. Paired median change was +59.3%, with ranks 3 and 7 at +49.5% and +80.0%. Control was +0.6% with ranks −11.4% and +4.8%. All output checks matched. The inline record takes 392 bytes against a 24-byte Rust vector header excluding heap storage. Process median peak RSS was 2,015,232 bytes with K and 2,146,304 in both Rust controls. Process peaks include the runtime. There is no measured heap delta or whole-engine memory result.

[inferred] Returning a large record across the foreign boundary on each event could explain some of the loss. Inline arrays would simplify index selection. A bulk call inside the eventual K engine needs separate measurement. Keep shipping Rust. This result does not justify dropping the ownership checks.

## Reproduction limits

[observed] The full workspace command `cargo test --offline --locked -p exact-motion` failed before compiling with `failed to get ibex-bc as a dependency of package exact-js-ibex` and `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`. The isolated package closure avoids unrelated Git resolution. The per-file line counts follow the assignment, which counts the empty segment after a final newline. The compiler update to dc92ac9 accepts fixed-width integer record imports. MotionValue and the tracker need floating fields and cross-file record signatures, so the checker joins sources.

## CSS words and the first join

[observed] Group 02 and group 01 compile into a single library, using one unmodified types.lsrk. The checker prepends the required number sources and emits a single Rust binding for both groups. UTF-8 validation and decimal rounding come from the unchanged K number port. Motion admits syntactically valid overflowing numbers and leaves infinity for the calling grammar to diagnose. A finite-only CSS helper would silently reject them too early. UTF-8 input borrows end at return. The Rust adapter packs a borrowed string table and resolves the K-selected index. Production K needs neither retained pointers nor heap scratch for this call.

[observed] 132 vectors cover all the original word test literals, all keywords and function names, Unicode, signed zeros, subnormal values and seeded decimal inputs. The joined three-arm and wasm32 replays and both integrated Rust suites passed. Eight additional mutations failed. Native and wasm32 verification retained runtime checks in numeric and slice operations. There is no timing comparison for the keyword packing path.

[observed] The dependency sources in vendor/num and vendor/color are unchanged copies of the K implementations at the starting Laser tree, including the libm license. Base snapshot 001 supplied the original text helpers. The final join uses 005. The word group uses num_utf8 already present in the number dependency.

## Deterministic math

[observed] The first implementation computed all six functions of the motion math profile. The vendored color trig kernels supplied sine and cosine. The color transfer functions restrict their input range, so math.lsrk extends the exponential reduction to negative scales, handles subnormal and exceptional logarithms and ports expm1 from libm 0.2.16. The libm source notice is in vendor/color/LIBM-LICENSE.txt. No host math answers enter the K call.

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

## Transition shorthand

[observed] K now splits top-level words and commas with signed parenthesis depth. A reusable text operation uses base snapshot 001 for scalar decoding. Local motion_parse_space covers the Unicode white-space set for trim and linear-stop fields. Declaration splitting uses its distinct CSS separators. The parser preserves whole-text, declaration and token spans to report the same offending string as Rust. A staging buffer holds uncommitted rows and interleaved stop pairs. Only a successful count and length publish the result. Reusing scratch after the eighth valid entry keeps a later syntax error ahead of the final list-size failure.

[observed] The first [Lean verification log](oracle/parse-lean.log.gz) identified a mutable range bound in motion_parse_parts. Binding its value before the loop fixed both failed cutpoints. A [scratch adapter compile](oracle/parse-adapter.log) needed TransitionError in ordinary builds as well as tests. The first [wasm32 replay build](oracle/parse-wasm.log) then failed Lean certification. The harness used a record field directly as a loop bound. A local length fixed the failure. Check.sh now verifies the joined replay separately before running the mutations.

[observed] The six parser cases contributed the original shorthand strings. There are 223 rows including seeded extensions, the 64-stop boundary, multiple interpolated stops and overflow followed by invalid syntax. The harness compares errors, exact text and complete packed declarations. All eight names in the bounded-motion test are also harvested in the selector replay. The twelve-source build passed 40,363 records, 125 mutations, native and wasm32 replays and both stock and integrated test suites.

## Keyframe timing and scheduling

[observed] The immutable keyframe holder lends five fields per frame and a separate set of six-field property rows, with the dark overrides after the light values. Each easing stores eight fields and a variable run of stop pairs. K validates the rows and merges underlying endpoints into each requested track. Each stop retains the source index so the adapter can restore borrowed Rust easing references without looking up offsets again. K computes the phase and fill, selects the directed iteration, decides the before flag at a jump and chooses the next wake. The shorthands and keyframe grammar still belong to Rust at this checkpoint.

[observed] The observer runs 16 selected cases and records 679 rows including 397 sampler states, wire bytes and list behavior. The integrated preflight and full run passed 273 motion and 13 web-motion tests. The 14-source build passed 41,042 records, 20 K tests and 153 mutation refusals. Each target had 2,177 approved sites and 741 residual sites. The [first repository check](oracle/root-ref.log) caught an invalid anchor in a property comment. Pointing it to the motion-values section fixed it and the repository checks passed.

## Animation declarations and keyframes

[observed] K scans the original spans for shorthand words, repeated roles and longhand patches. A syntax error leaves the prior value intact. A well-formed assignment is published before validation, so a validation error can leave a new negative duration in the record. The [first replay](oracle/animation-replay.log) exposed this distinction on record 68. A spring rejected as an animation timing function was already in the row. A separate patch buffer now isolates the old easing on refusal. An earlier precedence error required parentheses around the shifted role before testing equality.

[observed] The keyframe owner stores at most 32 sorted headers, each addressing a stationary 408-cell value block. It merges equal offsets only when their timing functions compare equal. A replacement removes the previous dark override and every old variation axis of the same property before adding the new list. The original tags retain declaration order. A host can supply 104,448 bytes of value scratch at the grammar boundary. This bounded staging cost can exceed Rust's allocation on short rules. It is absent from the velocity benchmark. The K writer uses binary64 shortest spelling for these CSS values and escapes names. Rule resolution returns the requested index and then the kept or dropped destination. Rust projects the results into the caller's Vec, Arc and owned strings and supplies user callbacks.

[observed] The observer executes all 18 original animation module cases plus the step-argument case from the easing suite. The 327 records include before and after longhand rows, complete parsed values, exact CSS bytes, distinct errors and all 16 lookup success masks for a four-name list. Link state on native is initially true. The Wasm refusal test passes the unlinked state explicitly. Process-wide atomic publication remains a host operation.

[observed] A toolchain change invalidated the old library path in an isolated harvest. The [compiler log](oracle/animation-compile.log) contains E0514 for stock and its dependencies and E0624 on a private property helper. The scratch probe also reported StopIteration when looking for the libm artifact in debug/deps. Cargo 1.100.1 placed build dependencies under package-specific directories. The checker obtains the artifact paths from Cargo's JSON output now, including libm. The property probe uses the public wire list and two named engine-only variants.

[observed] The 15-source build passed 41,369 vectors on all three arms and in wasm32. All 184 seeded errors were caught. Both targets had 2,652 approved sites and 1,102 residual checks. The stock and integrated runs both passed 273 motion and 13 web-motion tests. All original easing cases now run through K, including the transition and animation grammars. The remaining engine and gesture bodies are still Rust.

## Sparse engine slots and method tables

[observed] The two sorted K indexes track masks per node and explicit properties per key. The first read of a default value borrows zero or one. A mutable read expands an implicit value. Returning to identity can compact it again unless a live payload remains, a zero has a different sign or its Oklab flag differs. The facade holds a parallel Rust payload projection for callers that borrow a Slot. K assigns insertion and release positions and decides whether the host must extend either backing slice and retry. This ordered representation can shift a suffix of the keys on insertion or retirement. The original hash table usually avoided that cost. No large-scene time result has been measured.

[observed] The dispatch builder reads 27 routes for each mode directly from the compiled K code. Rust provides the corresponding function-pointer signatures, including full handlers still owned by other engine modules. K selects each response for a settling engine, validates values and time, and chooses which changes to publish. The initial [builder failure](oracle/links-zip.log) came from Python 3.9 rejecting the strict keyword to zip. Explicit length assertions remain.

[observed] The [mixed compiler run](oracle/slots-pin.log) rejected 205 mutations and passed both suites but failed the final pin check. It earns no new rung. Update 2 arrived during execution. The silent findings document names game/steer motion code, a separate crate. This owner still joins record-using files as the public import rule does not cover these signatures.

[observed] On 378c10b8 with Rust 1.100.1 the [repeated benchmark](oracle/baseline-378c10b8.json) matched every checksum. Medians in ns per drag were 149.57 stock, 146.10 duplicate control and 247.12 through K. Paired median overhead was 65.28% with ranks 3 and 7 at 59.24% and 68.73%. The control was 4.80% with ranks −0.72% and 6.78%. Median process peaks were 2,113,536 bytes stock, 2,129,920 control and 1,982,464 K. Tracker sizes still measured 24 bytes for the Vec header and 392 bytes inline for K. These numbers describe a narrow kernel on a busy machine.

## Engine transactions

[observed] The K observation step reads a sparse slot and the selected timing rows. It returns either a refusal or a mask of ordered updates to the slot, pending, running, dirty and played sets. The same masks drive snapping and advancing. The K index owns key order, lookup, insertion, retention and the size requested on exhaustion. Rust projects keys and typed payloads in parallel vectors for the borrowing facade and the remaining sibling modules. The mask does not reserve all the backing stores in a single transaction. A host allocation failure is fatal. The Rust facade also visits keys for packing and applying the edits, which can be expensive. No throughput result is available for an entire engine.

[observed] The first [observer](oracle/eprobe.log.gz) put a thread-local test fixture under src, triggering a source audit in the suite. Its body now lives outside src and is included only in the scratch observer. The first [adapter](oracle/engine-pre.log.gz) had lost the engine documentation, now preserved. The initial [debug projection](oracle/index-debug.log.gz) showed unused capacity after cancellation. Logical map and set formatting fixed the unchanged rest assertion.

[observed] The first [replay](oracle/engine-first.log) disagreed on row 139, a reversal after a quarter second. A spring can carry a velocity. The packed easing row has no such field and now zeroes its payload. A separate scratch diagnostic first passed bytes where wasm required a pointer to a pair of u32 words and trapped with “RuntimeError: memory access out of bounds at wasm-function[446]:0x52857”. Passing the slice descriptor located the mismatch. The corrected isolated engine replay passed 7,728 rows on three arms. It includes a seeded ordered-index comparison and active, quiescent and descriptor checks on all property ordinals.

[observed] On 378c10b8 the joined engine build passed 66,174 records in 26 K tests across three arms and wasm32, 230 refused mutations and 273 + 13 stock and integrated tests. Native Lean approved 2,868 sites with 1,256 residual. Eighteen sources complete and five test modules replayed at file rung 3. Eight partial tests and 35 untouched files at rung 0. The original engine test module also exercises holds and external playback, so its status stays partial.

## Playback, origins and timeline seeks

[observed] The private engine observers replayed 1,057 frame, clock and scheduling records and 1,632 animation and seek records on all three arms. They record the answers from the Rust branch, including skip decisions, pending times, duplicate name assignments, dirty masks and whether a node keeps a place in the animation index. The pinned stock and integrated test trees contain no observers. The first combined adapter preflight for all five files passed 273 + 13 tests. Final mutation evidence is pending.

[observed] The phase calculation in engine_clock.lsrk uses binary scaling and subtraction for the floating remainder. Even maximum finite dividends divided by the least subnormal period preserve the remainder. Alternating cycles double the duration before computing the phase. Timeline seeks retain a separate hold-presence bit because an inactive binding holds NaN. The declaration-order binding table and the sorted node tables have different ordering rules. Rust still projects typed declarations and executes the edits, performing derived record equality on two declarations with the pause state aligned. The clock name lookup currently repacks all names for each search and idempotently revisits a name for simultaneous joins. This gives no evidence for a scene with many clocks.

[observed] A parameter named override in K produced [invalid Rust bindings](oracle/animate-keyword.log.gz). Renaming the parameter removed the error. The first [storage test build](oracle/players-precedence.log) needed parentheses around a shift before comparing it. Neither change altered a Rust assertion. A two-test scratch experiment with deliberately false functions returned two failures on all three arms. Each source mutation still runs in its own test invocation.

## Path snapshots and external playback

[observed] K selects the current sample or prior target, reversal snapshot and easing shortening. The facade holds shared references for the Arc return type. Its scalar carrier uses the K running-curve code. The player handoff moves live keys to the played index. A reclaim before the deadline samples the retained curve and a terminal reclaim clears it. The two reclaim methods differ on whether to restore the target after completion.

[observed] The first integration preflight passed 273 + 13. The private observer ran 368 rows on all three arms including 96 seeded handoffs. It also observes the original descriptor, path, played, engine and first-frame modules. Three rows added after the first pass exercise a shape mismatch after draining the dirty set. Without those rows, a prior publication could have masked a missed invalidation. The adapter keeps the Rust allocation and clone behavior of shared path views. No standalone K reference counting is claimed.

## Temporary ownership and terminal release

[observed] The native process counter is an AtomicU64 in the adapter. K issues each compare-exchange request, handles exhaustion and computes the next candidate after a lost comparison. The adapter supplies the actual relaxed atomic operations. The VM or wasm host must keep that same counter for engines sharing a token domain. Module reloads still require a host incarnation check. A transform takeover checks both slots, time and both sample values before requesting two serials. A single takeover validates a supplied value before time. Both kinds check identity before an update can move time. Return curves retain a separate serial authority until cancellation or completion.

[observed] The [first private observer build](oracle/holds-import.log.gz) omitted Curve from the shared slot codec's imports. With the import added, 1,606 rows including 239 serial reservations and 663 token checks passed all three arms. The recorder includes the original private exhaustion cases and nine external test modules. The full engine adapter passed 273 + 13 tests in an isolated build. None of those counts replaces the pending joined mutation and wasm run.

## Recognizer declarations and gestures

[observed] The gesture observer covers all 4,096 pairs of permission masks, CSS for all 256 input bytes, 797 validation results, 245 swipe computations, platform presets, pointer constructors, every top-level gesture error and constructor defaults. The [missing documentation failure](oracle/gesture-probe-doc.log.gz) came from adding a public validation observer in a private workspace. Documentation restored, all 5,421 rows passed three arms and both original test suites passed the preflight. The facade cannot call K from Rust const evaluation. This affects PlatformFeel presets and the three TouchAction bit methods. Public constants are still mirrored in the Rust type declarations. The constrained and inverse linear rubber-band functions used by swipe live together in gesture_mod.lsrk.

## Gesture commits

[observed] The K projection emits ordered bytes for engine calls, haptics, presentations, lifecycle events and commits. A failed pan acquisition stops its suffix. The native frame contains the copied host values and token. K clips terminal velocity independently on both axes and determines the committed lifecycle flag. The String facade stages exact payload size before allocation, including over-limit strings callers may wish to inspect. The publication predicate separately rejects a reorder larger than 1,024 escaped UTF-8 bytes. This uses a local JSON string escaper and the vendored Rust-style number writer. No general JSON parser is involved.

[observed] The integrated preflight passed 273 + 13 tests, including the three original commit cases. The 490 records passed on all three arms. The recorder initially printed a machine-size hex length. The checked stream uses a two-byte little-endian length and the generator checks conversion before emitting it. The test includes invalid scales, control characters, UTF-8, a valid 1,024-byte payload and longer refusals.

## Joined playback checkpoint

[observed] At d0f3bc2c the check ran 68,863 records in 30 tests on three arms and wasm32 and rejected all 288 mutations. Native Lean approved 3,024 sites with 1,284 residual and 453 of 632 functions fully verified. Both builds passed 273 motion and 13 web-motion tests. Six more original test modules now exercise K for all cases. The first-frame and animation suites also require the new holds or played adapters. Their file credit awaits the next run.

## Program validation and transfers

[observed] The program observer interposes on the original module in a private workspace. It captured 3,384 calls including the original program suite, all 32 distinct diagnostic strings, malformed programs, motion across the shrinking clamp interval, singular and extreme scales, ties and overflow in projected detents. Three arms passed, with a second K test for short-buffer refusal and replacement of a 64-bit node. The [initial compiler diagnostics](oracle/program-compile.log) required a binding on unit calls and a decimal point or expansion for an exponent literal. Integrated preflight passed 273 + 13.

[observed] The 38-cell program header keeps the node in two exact limbs. Detents, haptics and companions have separate borrowed spans. The adapter projects the Rust declaration into those spans and owns the allocations returned to Rust. K computes required cue counts, all defaults, domains, rejection order and transfer calculations. For the multiplicative rubber band the initial port extended the vendored positive-base power kernel with libm special cases and the near-one expansion at large exponents. Bit comparisons treat NaNs as one class. Unbounded host memory pressure and adversarial invalid float combinations are not exhaustively covered.

## Declarative gestures

[observed] All 297 DSL records and a private staging test passed three arms. Integrated preflight passed 273 + 13. The recorder captures both direct parsing and runtime registration of declarations from the original suite. The separate syntax pass matters for a later mismatched delimiter. The parser stages numeric and symbolic conversion before publishing either table. It checks 64-bit index overflow separately from a parsed index beyond live capacity, including when replaying native vectors in wasm32. An input that overflows 32 bits but fits 64 bits therefore follows the native host diagnostic on both targets.

[observed] K tests prospective edges in dense live-ID order. Its bounded explicit stack traverses sequence edges before dependency edges. A duplicate set member has its own result so a live arena can coalesce it while the parsed declaration preserves its spelling order. Two tests distinguish the eight-edge depth bound from a cycle. Rust provides aligned scratch slices and decodes the published lengths into owned typed values. The scratch reservation of 121 doubles per possible clause is conservative for short recognizers.

## Gesture script owner

[observed] K owns a contiguous script, including copies of variable hit chains, interpolation, release endpoints, pointer order, phase and the replay cursor. The facade allocates the requested words and executes one receiver call at a time. Failure discards the event batch and leaves completed receiver mutations in place. The private Rust script layout and derived Debug output change. Rust has an infallible builder while the K API refuses append sizes beyond the 32-bit address space. The facade treats such a refusal as fatal.

[observed] The recorder captured 814 builder and execution records from three original test modules and seeded scripts. Its receiver traces include 64 failed executions for each receiver. Three arms passed two K tests, and the isolated integration passed 273 + 13. Script replay checks request order and the point of refusal. The full arena and runtime must separately account for event bodies.

## Contact and recognizer arena

[observed] The observer attaches an owner ID in the private copy and records outer calls separately from calls a method makes on its own receiver. The 1,833 records include 78 reset markers, 1,755 calls, all 13 request tags, event content and order, monotonic generation, clock, deadline, active count, permission and arbitration outputs, and the exact text or kind of each refusal. A failed photo registration rolls back the recognizers but consumes the IDs already allocated. A cancellation uses the last emitted payload. The direction of a pair and accumulation order of a centroid depend on pointer IDs. The arena preserves both when reusing a contact slot.

[observed] K lays out the arena and manages dense recognizer rows, stable contact slots, generation and retirement, copied hit chains, disabled nodes and edges. It requests additional backing words before edits. The adapter owns the backing allocations and converts event words to Rust. Graph insertion and wakeups use the same direction conventions as the DSL. Each recognizer embeds space for a sixteen-sample velocity ring. The host-visible private layout and derived Debug representation differ. Linear search over relations, per-call scratch allocations, and the event reservation are intentionally conservative. The sort follows the hit-depth, explicit exclusive priority and ID comparator. A nontransitive user-supplied set of exclusive priorities could make the order sort-implementation dependent.

[observed] The first local hypot and pan cone tangent were based on libm 0.2.16, and the rotation path uses the vendored atan2. Rust uses the platform tangent for the cone. Extremely close calls at the last bit of a cone boundary have no cross-platform guarantee. Verified event data use exact payloads except for NaN class. The [initial Lean attempt](oracle/arena-lean.log.gz) reported nine cutpoint failures. Moving the waiter counts to local immutable bounds cleared that path. The [second run](oracle/arena-lean2.log.gz) isolated the remaining failures to the competitor pass and its callers. Explicit while cursors cleared those. The integrated preflight then approved 4,473 sites with 2,559 residual, passing 273 + 13 tests. The three-arm replay passed both before and after the refactor. Reserving the largest array only for the stress arena and skipping redundant lookups on an empty disabled set reduced wall time from 157.6 to 34.9 seconds on a shared host. The timings are diagnostic only.

[observed] One of eleven targeted mutations survived. See [the output](oracle/arena-mutants.log). Disabling an unregistered node returned the default mask even if the wrong ID was stored. Registering a constrained recognizer before disabling and re-enabling the node raised the trace to 1,854 records. Three arms passed and the same mutation was refused on rerun.

[observed] A complete default run through b806272d matched 76,748 records with 38 tests on each native arm, Pilot and wasm32 Node, plus 1,024 wide products. All 371 seeded mutants were refused. Native Lean approved 3,232 sites with 1,309 residual and fully verified 524 of 713 functions. Both builds passed 273 motion tests and 13 web-motion tests. This advances 29 source rows and 20 test rows to rung 3. The remaining nine partial rows and eight untouched rows have no file credit yet.

## Reorder

[observed] A new layout is staged with space for its rows and the active strings, including partly known neighbors. K orders list and row traversal, filters duplicates, handles hit testing and hysteresis, retains samples, computes autoscroll and decides keyboard and accessibility moves. It issues the requests for sibling seeds, frame boundaries, snapping, settling, removal and publication. The adapter passes callback results and engine snapshots back to K. Row lookup is a sorted vector. Reverse-order insertions and duplicate-key checking can take quadratic time. Storage is linear in the mounted data. The host still provides the backing allocations and field codecs. The private derived Debug shape changes.

[observed] The recorder first [lost three arguments after a callback](oracle/reorder-probe.log). The [first replay](oracle/reorder-first.log) failed at operation 328. A test cloned a live drag, cancelled one copy and released the other. Recording the fork and replaying the common prefix separately resolved the discrepancy without changing either branch. A [wasm build](oracle/reorder-wasm-gate.log) and [verification log](oracle/reorder-lean.log.gz) showed loop cutpoint failures in the replay on 378c10b8. Explicit cursors worked. The adapter [lacked the module doc](oracle/reorder-adapter.log.gz). With the doc restored the integrated preflight passed 273 + 13 on 2f0700f0. 438 records including resets passed three arms in preflight. The recorder checks commands, event order, viewport probes, sibling state, active keys, deadlines and lifted geometry after each external operation.

[observed] The compiler changed at 03:19 during the [arena run](oracle/arena-pin.log). That run stopped without credit. The next compiler supports checked u64 multiplication in wasm32. The C ABI shim was removed. The 1,024 wide-product checks remain as regression probes. The scratch reorder replay verified and returned zero differences in Node on 2f0700f0. The last committed integrated evidence still describes 378c10b8 until the joined rerun finishes.

## Gesture runtime

[observed] 379 rows with 27 resets cover registration, observed arena events, takeover failure, stale tokens and unregister. A scratch Rust observer groups by session and records the program before and after applying platform defaults, the requested spec, engine call order, return events and active state. Hold serials in these traces are normalized to the primary, scale and rotate identities. The hold suite separately exercises the full serial space. Recognizer-only output is compared separately in the gesture commit trace. Runtime replay checks the delegation and the token it retains.

[observed] The first [Lean attempt](oracle/runtime-lean.log) failed on repeated registration loops. Explicit cursors verified. At [row 120](oracle/runtime-photo.log), a clipped photo registration disabled its spring but kept three discarded parameters in the row. The adapter did not read them. Clearing all four words made the full representation match Rust. The isolated replay and private publication test passed on optimized, sanitizer and Pilot builds. The integrated preflight passed 273 + 13. Runtime mutations are still in progress.

[observed] The private DSL rollback in the oracle removes all program records but unregisters only explicit recognizers. The matching K cleanup preserves a tombstone for an arena ID that can still reference a removed program. Dispatch to that missing program fails in both implementations. Relation insertion failures keep the bindings. A private test checks the asymmetry. The host translates the Rust types and holds arena, runtime and reorder backing stores. K owns the table, Schmitt tracker, per-contact transforms, spring choices, request order and partial hold release. No parent binding is published on a failed arena insertion.

## Root and integration

[observed] The Rust root has module declarations and re-exports only. The ordered [join](join) file originally brought 64 K sources into one library. The checker compares each top-level module and all 48 alias rows with the Rust root and resolves each mapped symbol in the join. The Rust adapter exposes those same names under the original paths. The root integration fixture remains in Rust. It splits the rules and calls both parsers and resolution through the K adapters.

## Independent checks on the adapter

[observed] One of the 51 [runtime mutations](oracle/runtime-mutants.log) survived its first isolated run. Every valid registration in the trace already had a spring. Clearing the authored spring on the synthetic inputs exercises platform fallback and rejects the same mutation. The oracle still obtains both answers from stock Rust.

[observed] The first attempt to link the stock and integrated crates together [collided on crate identity](oracle/grammar-crate-id.log). Giving the integrated build a separate name lets one seeded [generator](oracle/grammar.rs) compare the two results directly. The development run found no differences in 21,000,000 comparisons. The separate malformed UTF-8 test passed on three arms. The [omission check](oracle/negative.py) intercepted 423 binding functions in 37 modules. With no fault, 273 tests passed. Each of the 37 module faults caused at least one test to fail with the injected error. Private arena steps and reorder helpers are reached through the public modules and mutated separately.

## Adoption of shared base snapshot 005

[observed] The starting checkout contained only snapshot 001. The published local Laser archive at 9a723f22 contained 005. The [inventory](vendor/base/INDEX.md) records the text file, twelve libm files and license copied unchanged. The 76-source join now routes deterministic exp, expm1, ln, sin, cos, sqrt, gesture scale powers, angles, distance and pan tangent through base. Spring evaluation calls the profile for both components. The separate color dependency retains the implementation from its source tree.

[observed] The [first scratch tangent check](oracle/platform-probe.log) omitted a magnitude dependency. Including easing fixed the link, and the previous cone code matched three million targeted libm cases. The first four-function differential also agreed on 5,272 input triples before adoption. The same [vectors](oracle/platform.bin.gz) drive the new implementations. Rust platform sin_cos, hypot and tan are measured separately. Only libm 0.2.16 supplies the expectations. The report separates unequal nonfinite results from finite distances in units of the last place. It compares NaNs by class. No platform-wide equivalence follows from testing those samples.

[observed] The [superseded check](oracle/reorder-superseded.log) stopped before switching the math implementation. The first benchmark with base caught [stale mutation anchors](oracle/base-stale.log). Adapted those changes to target the shared calls and added separate distance and tangent faults. Every negative build selects the static calls of its own replay in source order and preserves declarations. Each selected replay also runs without any fault. This keeps mutation checks independent of unrelated exported kernels. The complete library, both Lean targets and the combined replay use all sources.

[observed] On 2f0700f0 with rustc 1.100.1 the [nine paired samples before the clock correction](oracle/baseline-before-clock.json) agreed on the checksum and output bits. Median time per drag was 110.12 ns stock, 107.66 ns control and 206.15 ns via K. Paired median change was +88.22%, with ranks 3 and 7 at +79.58% and +98.72%. The control changed by −1.94%, with ranks at −2.86% and +1.28%. Median peak RSS was 2,113,536 bytes for stock and control and 1,998,848 bytes for K. The tracker uses 392 inline bytes in K. The 24-byte Rust Vec header excludes its allocation. This small, shared-host timing covers the public tracker only.

## Reorder mutation follow-up

[observed] Five mutations initially survived the [focused check](oracle/reorder-mutants.log). The old rows never combined a measured inset with a return to the source list, crossed the hysteresis band closely enough, removed a held key within the mounted span, queried the lifted source after crossing slop or stepped beyond a keyboard boundary. The [additional Rust cases](oracle/reorder_edges.rs) supplied 70 more records. The 508-row control passed, and the five mutations were refused on replay. The [first snapshot run](oracle/snapshot-superseded.log) used the old 438-row set, so it stopped after combined replay and restarted from stock with the larger set.

## Signed zero at an animation clock boundary

[observed] A new probe [failed](oracle/clock-negative-zero.log) for an exact negative multiple of the period. For example, with a duration of 1, a clock of −0.0 and origin 2, the Euclidean remainder is −0.0. Subtracting it from −0.0 gives +0.0. The shift-and-subtract implementation first took the magnitude and lost the sign. The clock now calls base_rem_euclid, also used when wrapping angles in the gesture arena. Added 128 cases for four directions, both signs of zero and four periods, including the smallest positive subnormal. All 1,185 playback rows passed and both a switch to a truncating remainder and a forced positive zero were refused. The [earlier run](oracle/clock-superseded.log) was stopped to include the new cases. A [file-name compilation failure](oracle/clock-filename.log.gz) in the probe was fixed by replacing a hyphen with an underscore.

[observed] Running the adapter omission check in the timing workspace also selected the timing example. Its [panic](oracle/omission-example.log) contained the injected error but lacked a test result. Selecting library and integration test binaries with Cargo excluded the example. All 273 controls passed and the faults in all 37 modules were detected in that same workspace.

[observed] The [tracker baseline before sibling imports](oracle/baseline-before-imports.json) matched in all nine rounds. Median ns per drag were 126.90 stock, 127.65 duplicate control and 204.77 K. Paired median change was +65.22%, with ranks 3 and 7 at +51.95% and +69.71%. The control changed by −2.93% with those ranks at −11.66% and +4.75%. Peak process RSS medians remained 2,113,536 bytes stock and control, 1,998,848 bytes K. K held 392 inline bytes and the stock Vec header held 24 bytes plus a separate allocation.

## Motion group publication and imports

[observed] [The manifest](GROUPS.tsv) consolidates the original eighteen assignments into twelve groups of 1,272 to 4,505 lines. All 66 paths had already reached rung 3 before publication. The first merge incorporated compiler 2f0700f0 and the shared porting guidance. It brought no separate motion group directory or request.

[observed] The [sibling experiment](oracle/schemas.py) tests all 188 records and 58 sums separately on native64 and wasm32. A provider accepts a value and returns it unchanged to another consumer. The same 43 integer records qualify on both targets. All 43 round trips passed optimized, sanitizer and Pilot tests. Of the 145 other records, 94 have a nested member, 43 of the remaining records have an f64 and eight have a Boolean. The first [sum trial](oracle/imports-sum.log) reported an unknown type in a function signature. Importing a sum directly isolates the unsupported export diagnostic.

[observed] Importing all 43 names in motion.lsrk [failed with 33 unused imports](oracle/imports-unused.log). The checker generates one sibling with the original field order and imports the ten used names. It leaves the other record and sum declarations joined with their uses. A comparison of the generated bindings before and after separation found the same 38 Rust structures with identical member declarations and the same 425 motion function names. The WebAssembly replay and all three K arms passed all 51 tests in the two-module preflight.

## Additional mutation audit

[observed] Ran kmutate with seed 1 and a budget of two faults per implementation file. The [focused command](oracle/quick.py) reads committed answers and compiles the functions used by the matching replay. It tests the wasm runtime with Node and the wide multiplication checks. Math had no candidate under this generator. Its permanent semantic mutations still run. Of the 80 faults seeded across the other 40 files, 70 were refused and [ten survived](oracle/kmutate-first.tsv). A refusal here may include a compiler error. The permanent suite counts a mutation only when the clean replay passes and an actual test fails on the changed code.

[observed] Added 69 Rust records across four captures. The engine now covers pending transitions before and after the first frame. Playback observes wakes during a delay and compares the sampled time by bits for every pair of signed zeros. Arena inputs span the pinch threshold and multi-tap radius. A saved clamp interval narrower than the replacement bounds exercises the upper endpoint update. The K misuse tests now check retirement of an unobserved play, the private alias at the first invalid property slot and the ABI status codes for invalid and stale requests.

[observed] The new clock rows [failed three unchanged controls](oracle/clock-controls.log). With now −0.0 and shown +0.0, Rust sampled +0.0 and the K maximum returned −0.0. K now preserves −0.0 for two negative zeros and returns +0.0 on a mixed tie. All ten initially surviving faults and a separate fault for the sign fix were added to [the permanent suite](oracle/mutations.tsv). This makes them independent of changes to the tool's sampled positions.

[observed] The [first combined run](oracle/imports-superseded.log) was stopped during the older negative suite to pick up these changes. A symbol scan also showed that the integration check would miss MotionHoldToken by reading only motion.lsrk. Scanning both generated files resolved all 48 aliases against 1,618 declarations. No original Rust module, interface or group ownership changed.

[observed] The [nine-round tracker run before moving the groups](oracle/baseline-before-groups.json) matched both output words on every iteration of the paired measurement. Median time per drag was 155.90 ns for stock Rust, 131.87 ns for the duplicate Rust control and 249.43 ns through K. The median paired change was +86.19% for K and +8.29% for the control. Ranks three and seven ranged from +59.39% to +113.46% for K and from −7.09% to +38.22% for the control. Process peak RSS medians were 2,113,536 bytes for both Rust builds and 1,998,848 bytes for K. The Rust tracker header occupied 24 bytes before its allocation. K stored the ring inline in 392 bytes.

[inferred] Shared machine load makes these timings noisy. This is a baseline for the seven-sample drag including adapter calls. It does not isolate the cost of imports or predict the rest of the engine.

[observed] The [second sample](oracle/kmutate.tsv) used the same command, seed and two-fault budget across all 41 files. All unchanged copies passed. All 80 seeded changes were refused, with no timeouts. The edit to engine_first_frame.lsrk changed its two sampled positions. The permanent suite includes the original mixed-zero comparison explicitly. No surviving fault was set aside as equivalent.

## Group audit follow-up

[observed] The stale-base survey named the original snapshot 001 copy of motion text. The copy in this branch already matched 005. Recopying every vendored base file from snapshot 006 changed no implementation bytes. The [base check](oracle/base.py) prints every matching version, requires the newest one and also checks the digest inventory. A first edit to the index accidentally replaced the digits 005 inside a digest. The new guard reported `AssertionError: libm/remainder.lsrk`. Restricting the edit to the version and commit fields restored the published digest.

[observed] The [first binding control](oracle/omission-control.log) failed because an existing Cargo executable did not contain the new trace. It linked a previous external library from the same path. The build now includes a hash of the archive and generated bindings in its Cargo flags. The clean motion suite reached 311 of 423 bindings checked, and returning early at each reached binding broke the suite. The original suite alone left 112 bindings unexercised. The [required names](oracle/required-bindings.txt) keep a bypass from reducing the set unnoticed. This measurement concerns the motion suite and does not assign calls from private K tests to the Rust suite.

[observed] No adapter derives a serializer or deserializer. The grammar comparison checks public errors along with successful results. The run now takes the number of grammar operations from the generator, the velocity test inventory from the compiled harness and the wide product count from the Node loop. Rust vectors and the integrated suites still have to match in full.

[observed] [Additional comparisons](oracle/adapter_probes.py) routed 14 public observers through the adapter, reproducing 42,542 records and exercising 39 more bindings. The [edge probe](oracle/adapter_edges.rs) added 299 matched observations and reached another 55 bindings. It drives all 256 step discriminants, private parser calls, signed transitions, timeline binding and gesture failure paths. With 255 recognizers registered, adding two returned the original limit error and rolled back the first insertion. The next single registration succeeded with the same identifier in both runs. The first combined probe [failed to resolve Path](oracle/omission-path.log). Moving Cargo artifact resolution to [one module](oracle/cargo_reports.py) with its imports fixed the failure.

[observed] The two added probes account for all 94 remaining adapter references. Each of the 405 bindings with a call site failed when disabled individually. The other 18 generated bindings have no call in the assembled Rust source. Evidence lists the names in each category. The probes are separate from the counts for the unmodified suites.

[observed] All twelve groups had already reached rung 3 when the follow-up arrived. No group changed state or exchanged paths. The sources moved to their published directories in dependency order. Every move retained the same hash of the joined K library. The root ledger now has only its header. [Each group](README.md#group-ledgers) owns its rows and a check script. Running the root check validates all groups and builds the dependency closure once. In an isolated copy, duplicate ownership, a missing row, a forward dependency, a missing group script and an altered base file each failed. A simulated failed build invalidated all twelve group reports.

[observed] The first move of the animation group stopped with `FileNotFoundError: [Errno 2] No such file or directory: 'animation_tests.lsrk' -> 'animation/animation_tests.lsrk'`. Its Rust test module lives in src. Using the ledger kind instead of its directory kept it a Rust test. Repeating the sampled mutation audit from the new paths selected the same 80 faults. All were refused.

## Final evidence on the pinned compiler

[observed] [Machine evidence](evidence.json) supports all 39 source rows and 27 Rust test rows through rung 3. Residual Lean sites retain runtime checks. All combined build tests use the complete join. The [negative builds](oracle/isolated.py) retain each replay's statically reachable functions, with unmodified controls.

The run used `./check.sh` on macOS-27.0.1-arm64-arm-64bit with rustc 1.100.1 (20ddd0171 2026-11-25). The compiler pin is `2f0700f0c59dbe568fb89bcc0548a577065dcede`. The Rust pin is `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The SHA-256 digest of the 76 input files joined in order is `2c39fc720538fcc84e1898ec6d3f1791f9775ae6e81548ea87d88bb8a9e3c7a8`. The two generated modules have separate digests in evidence.json.

| Check | Observed |
| --- | --- |
| Group coverage | 12 groups and 66 paths, all done at rung 3 |
| Library | 76 input files, 48 root aliases, two generated modules |
| Declaration probes | 492 checks across two targets, 43 round trips on each native arm |
| Native library Lean | 5,716 approved and 4,039 residual sites |
| Wasm32 library Lean | 5,716 approved and 4,039 residual sites |
| Wasm32 replay Lean | 7,193 approved and 5,617 residual sites |
| Differential | 89,453 records across 29 captures |
| Combined replay | 51 tests on each of optimized native, ASan/UBSan, Pilot and Node wasm32 |
| Wasm32 product probes | 1,024 |
| Focused negative tests | 29 clean controls and 626 refused mutations, 0 reused receipts |
| Additional sampled audit | 41 clean controls and 80 refused mutations, 0 survivors or timeouts |
| Original suites | 273 motion and 13 web-motion tests in each of stock and integrated builds |
| Generated text | 21,000,000 comparisons on 1,000,000 inputs per entry |
| Adapter comparisons | 42,542 records through public observers and 299 additional observations |
| Adapter omissions | 37 modules and 405 referenced functions rejected individually, 273 clean controls |
| Other bindings | 18 of the 423 generated functions inspected have no call site in the Rust adapter |

[observed] A second run used `./foundation/check.sh resume` from a clean archive of 2e1538c81 including the published snapshots. It used RUST_TREE and the regular compiler environment. The only previous test results supplied to the checker were content-addressed mutation receipts. It reused all 626 after checking the input and tool digests. The 12 group reports, generated module hashes, declaration checks, Lean counts, reference records, failed mutations, wasm results, stock and integrated suites and adapter checks agree with the fresh run. Both runs used the same macOS arm64 host.

[observed] The [nine-round drag benchmark](oracle/baseline-2f0700f0.json) matched every checksum. Median time per drag was 122.74 ns in stock Rust, 126.74 ns for its duplicate control and 213.33 ns through K. The paired median increases were 73.81% for K and 4.32% for the control. Ranks three and seven were +55.85% and +91.30% for K and +2.50% and +9.38% for the control. Median process peak RSS was 2,097,152 bytes for stock, 2,113,536 for the duplicate and 1,982,464 for K. The K tracker occupied 392 inline bytes. The Rust header occupied 24 bytes plus a separate allocation. The workload includes the adapter and the host was shared.

[observed] The 5,272 gesture math triples matched pinned libm. Platform calls on this host differed as follows. The last column is included in the difference count.

| Operation | Differing results | Largest finite gap in ULP | Differences involving nonfinite results |
| --- | ---: | ---: | ---: |
| sin | 167 | 1 | 0 |
| cos | 214 | 1 | 0 |
| hypot | 291 | 1 | 4 |
| tan | 1,689 | 2 | 0 |

[observed] The assignment uses newline-delimited fields including the terminal empty field for its source line convention. The ledger matches all 66 supplied counts. A separate scan resolved the K names, variant payloads and grouped fields for the 996 public interface rows. The 27 Rust test files compare byte for byte with the oracle in the integrated workspace. The full stock workspace requires a Git dependency outside this package closure. The four-package test workspace preserves the original packages, tests, profile and libm version.

[inferred] The strongest evidence is for this host and this test surface. The clean suite reaches all 37 modules in the fault inventory. The supplemental probes extend it to all referenced binding functions. This cannot certify every possible adapter path or replace a review of storage and failure ownership. The nine compile-time Rust methods require runtime calls in the adapter. Consumers that need const evaluation remain outside the integration result. Extremely close gesture thresholds can depend on the platform-level differences above. Allocation failure in host backing storage can abort the process. The K tracker was slower in the measured workload. No independent review or shipping change is claimed.

## Shared timeline storage on 335a4d45

[observed] The merge at b6a8643bd preserved the motion tree. All twelve
groups had reached rung 3. No partial rows were recorded. An audit under
the new storage rule identified two private collections, listed in
[SEAMS.tsv](SEAMS.tsv). The 283 and 280 line counts cover whole original
files. The earlier tests exercised K decisions on both paths. Rust still
stored the resulting timeline payloads and clock origins. I reopened the
timeline row first in 09d40ea12.

[observed] The first nested import failed with a missing MotionPointer.
The first storage test tried to edit a read-only slice returned by take.
The first joined module had an unused timeline_row import.
[Diagnostic output](oracle/timeline-preflight.log) records all three.
The corrected probe imports the transitive closure from schema.lsrk, the
test uses a separate undersized array, and the timeline reader uses the
constructor for the missing binding outside the live prefix.

[observed] The 492 checks accepted all 188 frozen records on native64 and
wasm32. All 58 sums still require the joined entry module. The provider
and consumer round-tripped all 188 records through three native arms.
The library imports 34 records from the frozen file. The new
[timeline sibling](shared/timeline_rows.lsrk) is compiled as a separate
module. Its two standalone tests passed on all three native arms and
in Node after a release wasm32 build with Lean.

[observed] The [sample on 335a4d45](oracle/kmutate-335a4d45.tsv) uses
seed 1, two faults per changed implementation and the committed vectors.
The timeline wrapper and its sibling each refused both faults. The
[other results](oracle/kmutate.tsv) retain their 2f0700f0 pin. The
[old baseline](oracle/baseline-2f0700f0.json) is preserved. In an isolated
run, replacing the result of each of the five timeline calls after K ran
caused five to seven original tests to fail per substitution. This
experiment keeps side effects intact. The combined checker records the
failed test names alongside the existing call omission results.

[observed] The timeline adoption passed `./check.sh` and `./check.sh layout`
on compiler 335a4d45. All 77 inputs and three generated modules matched
the benchmark digests. One scratch assertion compared the timeline
library with the subsequent clock benchmark directory and raised
`AssertionError` at the motion.lsrk digest comparison. Regenerating
the timeline modules from the manifest gave byte-identical files.
The library had 5,723 approved and 4,016 residual sites on both targets.
All 53 tests passed on each native arm and Node wasm32. The run compared
89,453 records, refused 638 fresh mutations with 29 controls and tested
1,024 wide products. Stock and integrated passed 273 motion and 13
web-motion tests each. All 408 binding omissions, 37 module omissions
and five wrong answers were detected. No mutation receipts were reused.

## Shared clock origins on 335a4d45

[observed] The [clock sibling](shared/clock_rows.lsrk) maintains sorted
byte names and the associated origins and pending times across calls.
No Rust origin tuples or rebuilt offset vectors survive. K checks the
full capacity of both buffers before moving suffixes for insertion. The
standalone clock tests passed optimized native, ASan/UBSan, Pilot and
Node wasm32. The [initial scratch benchmark](oracle/clock-preflight.log)
could not find ../base/snapshot. After copying the published snapshots
into the isolated tree, all 14 vendor comparisons and all nine benchmark
rounds passed.

[observed] Two of four [initial samples](oracle/kmutate-clock-first.tsv)
survived. The empty clock start returned the wrong status. The private
name comparator accepted a span beyond the end if its start was valid.
A zero-length fixed array failed with `[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576`. A mutable prefix
obtained with take_mut(0) allowed a direct empty call. The revised check
also appends three [misuse probes](oracle/clock_contracts.lsrk) to a
scratch copy of the sibling. Both native executables and wasm32 must
report status 4. Pilot must name the failing precondition. I verified
that changing the range guard to a disjunction made the past-end probe
succeed, which the checker rejects. Both survivors were refused on
repeating the same seed and budget.

[observed] The [current sample](oracle/kmutate-335a4d45.tsv) covers
only the four changed implementation files. All eight faults were
refused with zero timeouts. The [previous sample](oracle/kmutate.tsv)
remains the record for unchanged implementations under 2f0700f0.

[observed] The repository gate hit its 60-second limit on 3 attempts. All four components passed individually. The unchanged gate then passed in 46.06s. The [gate log](oracle/repo-check.log) includes
all attempts. The passing run checked 22 budget tests, issue format and
2,169 references across 328 LLP documents.

[observed] The clock adoption passed `./check.sh resume` on
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`. The library and replay use
78 inputs and 4 linked modules. The joined SHA-256 digest is
`19c9c023f1670ef1696065dfb57a7528386a81de968a320272e8aafbe91e99ff`. All 12 groups passed.

| Check | Result |
| --- | --- |
| Lean library on native64 | 5,715 approved and 4,016 residual |
| Lean library on wasm32 | 5,715 approved and 4,016 residual |
| Lean replay on wasm32 | 7,218 approved and 5,603 residual |
| Reference data | 89,453 records from 29 captures |
| Joined tests | 55 each on optimized native, ASan/UBSan, Pilot and Node wasm32 |
| Contract refusals | 3 on each of the same four modes |
| Wide products on wasm32 | 1,024 |
| Permanent mutations | 29 controls and 656 refused, including 609 identical receipts from the timeline run |
| Mutations rebuilt for the clock replay | 47 |
| Stock and integrated | 273 motion and 13 web-motion tests each |
| Generated comparisons | 21,000,000 |
| Adapter observers | 42,542 public records and 299 additional observations |
| Omitted calls | 37 modules and 410 individual bindings rejected |
| Replaced answers | 10 substitutions rejected by the original motion suite |

[observed] Nine rounds of the [drag benchmark](oracle/baseline-335a4d45.json) in an isolated copy agreed
on checksums. The median per operation and median process peak RSS were
173.65 ns and 2,113,536 bytes peak RSS for stock Rust,
172.88 ns and 2,146,304 bytes peak RSS for a duplicate stock control
and 302.34 ns and 1,982,464 bytes peak RSS for the integrated adapter.
The median paired time increase for K was 69.32%. Work ran on a shared
machine. All 78 inputs, generated module hashes and adapter sources were
compared with the benchmark copy. This workload measures velocity
tracking. It does not measure the cost of a timeline edit or clock join.

## Contract parser publication on 3214567e

[observed] The merge at 03cc742837 brought the two consumer requests
and compiler update 7. All 14 base dependencies match snapshot 007
byte for byte. [SEAMS.tsv](SEAMS.tsv) records the 761-line dataset.rs
request and the 156-line scope/motion.rs request. These belong to the
consumers. Motion has no remaining partial row of its own.

[observed] I published the style API in c92d2e78ca and the typed slot
edits in 0c79edf329. The [vendor instructions](EXPORTS.md) give the
import paths. Both examples compiled on native64 and wasm32 with just
the listed dependencies. The style graph used four modules including
its consumer. The syntax graph used two. The animation parser emits a
name span. Property IDs come from matching that span against the
caller's named keyframe property rows. Lower retains its own checks on
control characters and other unsafe characters in literals.

[observed] The [first extraction](oracle/parser-preflight.log) cut off
num_inverse at a blank line. The generator now retains interior blank
lines. The first style tests assumed spring() was an accepted timing
value. The Rust grammar recognizes the bare prefix during slot analysis
and accepts -exact-spring() as the transition timing. The tests now
check both forms and their different diagnostic codes in an animation.
An unparenthesized shift failed with LSR0010. The first capture link
used a single library path and failed with E0463. I now read all library
directories from Cargo's locked offline artifact report. A scratch
attempt to decode the compressed captures as lines raised UnicodeDecodeError.
The [projection](oracle/parser_vectors.py) reads their length-prefixed
binary format and preserves the original floating-point bits.

[observed] The [first sample](oracle/kmutate-3214567e-first.tsv) used
seed 1 and two faults per new K implementation. Four survived. I added
checks for a malformed linear stop suffix and a third stop position,
the Unicode maximum and the first scalar above it, and binary64 inputs
that leave the decimal fast path. A [private spring test](oracle/parser_private.lsrk)
uses an extreme displacement and zero initial velocity. The validation
calls use equal magnitudes and cannot distinguish which magnitude wins.
The new test compares the result with a unit displacement on the same
overdamped curve. It failed for the substituted scale and passed on
the original.

[observed] The [repeat sample](oracle/kmutate-3214567e.tsv) rejected
all eight substitutions under the same seed. The sample ran the K
consumer tests without comparing the implementation text. A separate
standalone check verified the generated files, reproduced the 2,467
slot and number observations with the stock Rust library, and replayed
them with 365 projections from the motion captures. All ten tests
passed under native optimization, ASan and UBSan, Pilot and Node wasm32.
The two published consumer examples covered seven of those tests.
The other three checked the vectors and the private spring calculation.

[observed] On 3214567e the [nine paired rounds](baseline.json) of
drag_60hz agreed on both output words. Each sample measured 100,000
seven-sample drags. The table gives medians. Relative times compare
each run with the stock run in its round. The middle half spans the
third through seventh values after sorting the nine paired changes.

| Build | ns per drag | Peak RSS in bytes | Tracker bytes | Paired change | Middle half |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stock Rust | 461.30 | 2,129,920 | 24 | — | — |
| Duplicate stock control | 236.75 | 2,129,920 | 24 | −45.25% | −65.45% to −37.18% |
| Integrated K | 518.06 | 1,998,848 | 392 | +13.50% | −30.74% to +35.65% |

[inferred] The control varied more than the median difference between
implementations. The shared machine measurements do not establish
timing parity. The workload uses velocity tracking and gives no parser
timing estimate.

## Combined check on 3214567e

[observed] A fresh `./check.sh` passed all twelve groups on
`3214567e49a7c269f30b969994aa3e2fde1541a2`. Stock and integrated runs used
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` and rustc 1.100.1 (20ddd0171 2026-11-25).
The four generated library modules matched the benchmark build.
The digest of the 78 joined sources was unchanged at
`19c9c023f1670ef1696065dfb57a7528386a81de968a320272e8aafbe91e99ff`.

| Check | Result |
| --- | --- |
| Native64 library Lean sites | 5,717 approved and 4,014 residual |
| Wasm32 library Lean sites | 5,717 approved and 4,014 residual |
| Wasm32 replay Lean sites | 7,220 approved and 5,601 residual |
| Rust data | 89,453 records from 29 captures |
| Joined tests on each of optimized native, ASan/UBSan, Pilot and Node wasm32 | 55 passed and 3 preconditions rejected as expected |
| Separate contract imports on each of the same four modes | 10 passed with 2,832 comparisons |
| Wasm32 wide products | 1,024 passed |
| Permanent mutations | 29 clean controls, 656 rejected and no reused receipts |
| Sample of new parser implementations | 8 of 8 rejected after adding tests for 4 misses |
| Unmodified tests in both stock and integrated builds | 273 motion and 13 web-motion passed in each |
| Generated grammar comparisons | 21,000,000 |
| Adapter observations | 42,542 public records and 299 other observations |
| Rejected adapter omissions | 37 modules and 410 individual bindings |
| Rejected answer substitutions | 10 |

The first two runs of `npm run check` timed out during reference
validation at the repository's 60-second limit. All four components
passed individually. The unchanged command then passed in 38.72 seconds
with all 22 budget tests, issue validation and 2,305 references across
337 LLP documents. The [gate output](oracle/repo-check-3214567e.log)
includes both timeouts.

I ran `./check.sh layout` before the combined check wrote its reports.
The [pin assertion](oracle/parser-layout-preflight.log) rejected the previous
335a4d45 evidence. The same command passed once all twelve reports
were regenerated on 3214567e.

## Joined build without a Rust workspace

[observed] A clean checkout of aa4e82d684f rejected `./check.sh build`
at the argument assertion in oracle/check.py. All twelve groups already
had fixed ownership, complete coverage and no pending requests. No K
source, test or vector changed in this follow-up.

[observed] The [build trace](oracle/joined-build.log) records the failure
and a 20.62 second run after applying 45883f8aca to that checkout. The
working tree was clean before and after. The run used an empty compiler
cache, a new output directory and no lane or Rust workspace variables.
A command recorder allowed only Laser builds with Lean and rejected
Cargo, rustc, rustup, rustdoc and Node. It recorded two Laser invocations.
In separate negative controls, forcing the native compiler command to
exit 42 stopped the build immediately. Forcing the wasm32 command to
exit 42 also made the script fail.

[observed] The [shared assembly code](oracle/library.py) reproduced the
78 inputs, 34 imported record names and four module hashes from the
combined check. The native archive and wasm32 module were produced in
a temporary directory. Each release build reported Lean approval for
5,789 of 9,903 sites. These numbers come from `laser build`. The combined
check records the counts from `laser verify` separately.

[observed] The full run on 3214567e before this change had no reused
mutation results. For each of its 656 negative reports I checked the
original command key, source digest, a single specified change from
the corresponding unmodified control, the test count and complete
per-test statuses. I replaced the scratch path with its filename in the
[portable reports](oracle/refusals.json.gz). The [new keys](oracle/refusals.py)
also cover the clean input and shared dependencies. Changing the input,
tool identity, command, Rust pin or dependency list prevented reuse.
An invalidated entry was rejected. The separate sampled mutation
measurements remain historical results for their recorded compiler pins.

[observed] The combined check passed all twelve groups. The 188 records passed
sibling probes on both targets. The 58 sums still require the existing
join. All 89,453 records matched, 55 joined tests and ten import tests
passed in each of four modes, and the import tests included 2,832
comparisons. All 29 clean controls ran again and the 656 saved
negative reports matched. No K file or vector changed, so the checker
launched no new mutation runs. Stock and integrated builds each passed
273 motion and 13 web-motion tests. The adapter passed 21 million
generated comparisons. The check rejected omissions in 37 modules,
410 individual missing bindings and ten answer substitutions.
