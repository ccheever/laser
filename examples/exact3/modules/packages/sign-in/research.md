# Sign-in port study

## State, evidence and misses

The authorization matrix crosses both providers, every declared target and granted, denied and empty names. Grant membership uses length-prefixed frames because an embedded zero is part of a valid Rust String. Seed 11 expands nonce lengths around 16, 256 and SHA-256 padding boundaries. UTF-8 byte length controls the policy. Base 007 digest supplies SHA-256. The comparison checks the returned assertion before clearing a revocation. Presentation failure stops the command sequence before publication. Config vectors check the required Google key and both parts of the optional iOS pair.

The host retains the provider and client strings, executes Door and credential callbacks, and formats typed errors with Rust Debug. K decides which sheet is permitted, what the Door receives, the busy result, the revocation transitions and the visible token and user fields. An early mutation of a generic return hit a vendored helper. A later config mutation changed the declaration documentation first. Both survived until the probes were scoped to their intended expressions. The macOS-only ignored Swift compilation case is outside the Linux run.

## Reproduction results

si_host keeps the current operation and consumes Door and credential completions. It decides cancellation, error notification and destruction order. si_assertion takes raw UTF-8 and quotes it with base_quote. A replay follows each canonical step and tests failure at every sheet transition. The ignored macOS bridge case requires Swift 6 on macOS.

Rust still implements generic serde for SignInProvider, AppleCredentialState, SignInAssertion. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

S2 now unlinks b after revoking a and b and verifies that a stays revoked. The named revoked_siblings edit loses the sibling. S1, S3 and S4 still meet the original boundary tests. The host iterates over bounded grant frames. A long client uses exact K byte comparisons before the host supplies a matching representative. K stores revocation trie links and terminal bits in independently growing pages. The host searches pages and lends a new page when the current ones cannot reserve a suffix. Keys longer than 65,536 bytes use K comparisons on every matching chunk and a separate terminal. Rust holds their bytes and iterates over candidate keys. The number of words across pages has no u32 counter. The generated comparison forces 40-word pages, reinserts and removes IDs, distinguishes long keys differing in the last byte and clears the set.

The native library verified with 876 Lean-approved sites and 486 residual checks. The 80 Rust-derived vectors and 23 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 43 named faults failed their selected cases. The seed-1 kmutate discovery run tried 167 faults. It reported 165 refusals. Of 2 survivors, 2 have equivalent results and 0 prompted regression tests. The oracle/mutation-pins.tsv manifest binds this run to compiler 3214567e49a7 and to the discovery inputs. The tool counts compilation and execution failures as refusals. Removing the successful JSON decoder exit can leave a test looping. A 60-second V8 deadline now bounds that case. The separate named gate requires an actual failed test for each edit.

Seed 16742451095059 generated 1,000,000 typed reducer comparisons and 1,000,000 wire probes. K refused all 994,940 invalid probes without publishing output. The other probes were valid JSON. The same loop exercises assertion, authorize, nonce, verify. The corpus includes Unicode, escape characters, controls, malformed UTF-8, truncation, nested values, unknown operations and policy boundaries.

The original and adapter runs matched 5 package tests by name. The native-only and all-K controls each failed the unmodified tests. All 13 individual wrong answers failed an original test after a successful K return. The original crate and adapter also agreed on the 131,080-byte text probe. All 8 required native entries ran in the passing package suite. With K enabled the registry passed 41 and ignored 23. The successful package and registry runs called 13 distinct K entries directly. See evidence.json for per-run counts. Functions outside the static graph from those entries have rung 2 evidence (si_config). A static path to a function does not prove that every branch ran.

The revocation comparison made 1,000,000 operations against BTreeSet. It also exercised 26 small pages and keys with a long common prefix. With EXACT_WIDE_NONCE=1 both implementations refused a 4,294,967,296-byte nonce. The Door separately refused the long incoming user ID and the oversized identity token returned by the test edge.

## Dependencies and friction

Base snapshot 007 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is 20,000 SHA-256 nonce digests including lower-case hex String construction. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 20,708,125 ns in optimized Rust and 6,930,948 ns in optimized K (0.33× Rust). Median process peak RSS was 2,488 and 2,324 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
