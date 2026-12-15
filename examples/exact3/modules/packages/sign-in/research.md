# Sign-in port study

## State, evidence and misses

The authorization matrix crosses both providers, every declared target and granted, denied and empty names. Grant membership uses length-prefixed frames because an embedded zero is part of a valid Rust String. Seed 11 expands nonce lengths around 16, 256 and SHA-256 padding boundaries. UTF-8 byte length controls the policy. Base 006 digest supplies SHA-256. The comparison checks the returned assertion before clearing a revocation. Presentation failure stops the command sequence before publication. Config vectors check the required Google key and both parts of the optional iOS pair.

The host retains the provider and client strings, executes Door and credential callbacks, and formats typed errors with Rust Debug. K decides which sheet is permitted, what the Door receives, the busy result, the revocation transitions and the visible token and user fields. An early mutation of a generic return hit a vendored helper. A later config mutation changed the declaration documentation first. Both survived until the probes were scoped to their intended expressions. The macOS-only ignored Swift compilation case is outside the Linux run.

## Reproduction results

si_host keeps the current operation and consumes Door and credential completions. It decides cancellation, error notification and destruction order. si_assertion takes raw UTF-8 and quotes it with base_quote. A replay follows each canonical step and tests failure at every sheet transition. The ignored macOS bridge case requires Swift 6 on macOS.

Rust still implements generic serde for SignInProvider, AppleCredentialState, SignInAssertion. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

The native library verified with 843 Lean-approved sites and 457 residual checks. The 80 Rust-derived vectors and 13 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 22 named faults failed their selected cases. A separate seed-1 kmutate sample refused all 20 faults on wasm32. That tool treats compilation failure as a refusal. The named gate requires a failing test for every mutation. The supplemental equivalences, where present, refer to larger exploratory sweeps.

Seed 16742451095059 generated 1,000,000 reducer comparisons and 1,000,000 wire probes. Of the latter, 994,940 were invalid and K rejected each without publishing output. The remaining probes were valid JSON. The same loop exercises assertion, authorize, nonce, verify. The seed, per-entry counts, commands and source hashes are in evidence.json. The corpus mixes nested values, Unicode and escape characters with control bytes, malformed UTF-8, truncation, unknown operations and policy boundaries. This samples the input space. It cannot establish equivalence for every possible serialized value.

The original and adapter runs matched 5 package tests by name. Bypassing K made the unmodified tests fail. With the adapter linked the registry passed 41 and ignored 23. The driver runs against the pinned Rust checkout, preserving the test source bytes.

## Dependencies and friction

Base snapshot 006 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is 20,000 SHA-256 nonce digests including lower-case hex String construction. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 31,465,812 ns in optimized Rust and 7,526,879 ns in optimized K (0.24× Rust). Median process peak RSS was 2,340 and 2,368 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
