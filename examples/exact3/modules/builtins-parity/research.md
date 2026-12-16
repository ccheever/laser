# Port study

[observed] The first 7 share vectors grew to 40 tests covering the two source cases, host calls, seeded schemes and token traces. See evidence.json. A real directory was required for three registry declaration tests. A symlink yielded 7 passes and 3 failures with “must be the registry's real declarations directory”. Copying declarations fixed the setup. The registry lists all three link units as dev dependencies.

[observed] The 100,000-call baseline (oracle/baseline.json) includes identical Rust payload construction on both sides. Median time 5.49 ms Rust and 11.44 ms K, median whole-process peak RSS 2,146,304 bytes each. K revalidates UTF-8. This is a shared-host smoke measurement. It neither isolates allocator costs nor establishes replacement parity.

[inferred] Keep the dense token set for this experiment. Removal is linear. The adapter grows a loan on request and owns its physical lifetime. Rust still supplies generic Serde trait projection and callback invocation. The empty URL scheme and the distinction between a missing and an empty PNG both affect behavior. The exact output checks catch these distinctions where bounds evidence alone cannot.

[observed] The final 52 cases add backend decoding, reordered or omitted fields, null versus empty fields, surrogate pairs, duplicate and invalid fields, byte arrays and a short-loan retry. K handles the JSON format using local helpers adapted from the documents port and base snapshot 001. Rust provides trait projection at the adapter. Other Serde formats are outside the K wire comparison. Repeating the 100,000-call baseline after adding the codec measured 5.142 ms Rust and 12.250 ms K with whole-process median peak RSS 2,179,072 and 2,146,304 bytes. The final samples replace the initial smoke run in oracle/baseline.json.

[observed] The final build also validates the JSON syntax of unknown fields before decoding the public payload. The reused scanner and quoting helpers are local prefixed copies. The published base snapshot only includes text and vector. The integer record import update does not change these standalone test and Wasm builds.

## Clean checkout audit

[observed] Compiler 378c10b8 with Rust 1.100.1 passed 52 reference vectors and six supplemental tests on optimized native, ASan/UBSan, Pilot and Wasm. The previously silent acquisition failure at u64 exhaustion now has a K discriminator. The adapter checks it before growing the loan and restores the debug overflow panic. A separate runtime suite checks this and both directions of the payload codec. Generic Serde projections remain at the Rust boundary.

[observed] The first kmutate sample tried 80 faults in the two implementation files and ten in base text. Thirty-one survived. Tests now probe the first surrogate pair, malformed escapes and separators, whitespace, nested unknown fields, end-of-input exponents, invalid grants and capacity boundaries. Rechecks include private helper calls where an earlier validator would mask the change. See mutation-survivors.tsv for the three equivalent edits. The separate 16 seeded mutations in check.sh remain required.

[observed] The archived release baseline for 100,000 validations measured 10.535 ms Rust and 14.568 ms K, with median peak RSS 2,129,920 and 2,097,152 bytes. These samples replace the prior compiler run. Process timing is noisy on this shared machine.

## Independent audit response

[observed] The earlier generic trait description overstated coverage. Rust still derives SharePayload serialization and deserialization. The WakeLockBackend visitor takes its variant list and tag mapping from K and delegates Serde representation and diagnostics to Rust. A string-only visitor refused a one-key map containing null. The new wake comparison reproduces both encodings for all five variants and checks complete error text on refused inputs. All 30 transcripts agree after the change.

[observed] Compiler update 3 passed 56 reference and seven supplemental K tests on both native builds, Pilot and Wasm. The archived run rejected 19 fixed edits, including PNG length eight, digit 9 and an exact backend buffer. The 100,000-call baseline medians were 14.860 ms for Rust and 27.615 ms for K. Median process RSS was 2,146,304 and 2,129,920 bytes respectively. These are separate process measurements on a shared machine.

## Rounds 2 and 3

[observed] After the release scan became a K hash lookup, a standalone release probe timed nine runs of acquire followed by FIFO release with assertions on every token. At 25,000, 50,000 and 100,000 tokens, median release times in milliseconds were 0.393, 0.815 and 1.668 for K and 0.357, 0.731 and 1.552 for Rust. Combined acquire and release at 50,000 took 2.105 ms for K and 3.375 ms for Rust. The shared machine and the measurement interval differ from the audit. The near doubling of the release cost is the useful signal. The checked generator repeats the 50,000-token FIFO workload for correctness.

[observed] Generated case 663 placed a lone high surrogate in an ignored value. Serde accepted it. The K syntax pass used to decode every string and rejected it. K now validates the four hex digits when skipping a value, reserving paired-surrogate checks for the decoder. Automatic mutations also exposed missing boundaries for output loans, JSON number fractions, EOF in literals, scheme characters and hash collisions. Of 90 seeded edits, 24 initially survived. After replay with the new cases only the redundant EOF iteration in bi_unquote survived.

[observed] On compiler 91ed8193 the clean archive passed 63 reference and 11 supplemental cases on each native arm, Pilot and Wasm. Lean approved 350 sites and retained checks at 170 per target. The full run refused 21 fixed edits, matched 5,000,000 generated comparisons and rejected all 8 Rust bypasses. The adapter passed 2 crate, 10 registry and 2 supplemental tests.

[observed] Seven release pairs for 100,000 share validations gave median Rust and K times of 8.205 and 24.832 ms. Median peak RSS was 2,129,920 and 2,113,536 bytes respectively. These measurements replace the earlier baseline on a shared macOS arm64 host.

## Round 4 on compiler 3214567e (Update 7)

[observed] The two label functions take tag and editable destination arguments. Giving bi_lookup a named function parameter allows it to call either one while preserving the edit in the type. A runtime FnOnce can capture a caller's resources and cannot be passed as such a target. K evaluates the grant and the completion. The host invokes the closure. The SharePayload map visitor shares K field selection and duplicate detection with the codec. The first public comparison found the three-element sequence diagnostic at input 4. The fixed visitor includes the four-element expectation. Every generated payload checks the public result and the auxiliary codec separately. Generic visitors and diagnostic construction stay in Rust.

[observed] The clean archive of 743cf4f7d2 passed 63 reference and 13 supplemental cases on each native arm, Pilot and Wasm. Lean approved 366 sites with 165 residual checks per target. The full run rejected 22 fixed edits and matched 5,000,000 generated inputs. The adapter passed 2 original, 10 registry and 2 supplemental tests. All 11 probes detected a missing K call on Rust and observed a changed answer or effect on the instrumented adapter. The ignored-result control failed as required in calls::share.

[observed] The per-file sweep totals were 90 seeded, 72 refused immediately, 16 after added tests and 2 equivalent. Each file retains the compiler recorded in mutation-sweep.tsv. Base snapshot 007 matched. The driver in 4a4282029b adds a completion and path check on the single joined file in every laser test call. The K-only run and the fixed fault loop were checked again with this validation.

[observed] Seven alternating release pairs for 100,000 share validations gave median Rust and K times of 11.712 and 37.855 ms. Median peak RSS was 2,162,688 and 2,146,304 bytes respectively. The host was shared.

## Updated ownership checks

[observed] The last partial row concerned Rust handling field order, expectation strings, variant indices and storage. bi_transfer now uses the map visitor's K seen-mask operation to choose fields for both directions of ordered transfer. The static Serde field tokens are checked against K. A test serializer observes the tokens when one K choice changes. The host still calls the concrete typed Serde methods and the user-supplied FnOnce. The adapter has no derives for Serde, no label cache and no algorithm for ordering keys.

[observed] A native slice may have a length above 2^32. The K ABI takes u32 lengths. K now inspects only a UTF-8-safe prefix for share validation and selects grants with 64-bit remaining lengths and bounded byte windows. The caller supplies the original URL on success. Tests include 4,095, 4,096, 4,097 and 8,192 byte schemes, an empty rest, and a split UTF-8 scalar. The one-loan bi_open and the auxiliary JSON codec retain their original contracts.

[observed] K chooses when to grow, rehash, seal and reclaim wake tables. The physical host allocations are opaque loans. A directory of upper token bounds controls binary search and supplies the slot to lend. For each generated wake input the comparison checks ordinary and 2,048-word pages against the same Rust operation. A separate eight-word test crosses the u32 token boundary, deletes a middle page, probes stale tokens, releases all tokens and destroys a session with outstanding pages. The production full-page allocation was not exercised at its maximum size.

[observed] The first visitor sweep accepted three weakened preconditions. Explicit short-loan status checks now cover those cases. The final visitor and window sweeps each refused all 40 faults. The page sweep refused 38 immediately. An exact four-word test caught the short-header mutation, and one threshold change yields identical arithmetic. Each unchanged file retains its previous sweep pin.

[observed] Archive 5bcbdb2670 on 3214567e passed 63 reference and 20 supplemental K cases per arm. Lean approved 411 sites and kept checks at 204 per target. The full check rejected 34 fixed changes, matched 5,000,000 generated cases and passed 2 original, 10 registry and 4 supplemental tests. All 20 operation probes rejected the original Rust bypass and detected an altered K result. The ignored-result control failed as required.

[observed] Seven alternating release pairs for 100,000 share validations had median times of Rust 5.708 ms and K 14.758 ms. Median peak RSS was 2,129,920 and 2,146,304 bytes. The host was shared.

## Round 4 replay

[observed] Export 81a3c761ff on 3214567e passed 63 Rust-derived and 20 supplemental K tests on each native arm and Wasm. Lean approved 411 sites and retained 204 checks per target. All 34 fixed edits produced named test failures. The release differential compared 5,000,000 generated cases and observed 15,159 changed public answers on sampled repeats. Its partial Rust fallback failed with `missing K call bi_scheme in open`. The ordinary overlay passed 2 crate, 10 registry and 4 supplemental tests. All 20 fixed probes detected bypasses and changed answers. The separate discard control failed as required.

[observed] The generated bindings differed only in the command comment across two scratch directories on this Mac. Replacing the source path made the watched digests equal. The Linux reviewer ran the preceding revision’s native stages. This comparison did not test the revised probes on Linux.

[observed] For 100,000 share validations, the seven-pair release medians were Rust 5.964 ms and K 14.092 ms. Median peak RSS was 2,162,688 and 2,129,920 bytes respectively on the shared host.

[observed] In an additional scratch trial the selective fallback called K first with the generated arguments, discarded that result and returned the original Rust answer. The comparison failed with `ignored K result bi_scheme in open at 0`. This trial is separate from the automatic selective bypass and fixed discard controls.
