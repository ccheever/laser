# LLP 0049.015.000, Byte tables — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tablescode139.txt, SHA-256 b5c10b99ef8cc60aa31184ff4f90ea316ce0c1b862bb4752c70349af41274ee9

**Recommendation — retain the typed operation provisionally, withdraw the lookup schedule if isolated results confirm the loss, and keep Rust selected.**

### Findings

1. **High — proof boundary.** `lookupOrder` establishes the four decoded shuffles conditional on `q16 = order`. The emitted mask arithmetic appears correct, but `EditOutcome.step` models `.insert` as a low-half write only. Verify that decoding rejects `ins v16.d[1], x6` or extend the model with the lane selector. Prove mask construction and preservation across iterations before claiming unconditional packet correctness. The current theorem establishes neither row equivalence nor ownership.

2. **High — reproducibility regression.** `diagnose.py` and `tables/run.py` pin different hashes for `four` with identical query inputs. Both cannot reproduce against the same deterministic compiler. Preserve the historical compiler/question pairing and explicitly version the revised evidence. Replay older client proofs.

3. **Medium — linkage.** `check_words` assumes a fixed Mach-O address-to-file mapping. Resolve offsets through executable segments, verify symbol extents and inspect traversal call targets. Matching leaf bytes alone cannot establish which implementation ran.

4. **Medium — coverage.** The successor-chain witness and nested remapping look sound under the 24-formal limit. Add a full-capacity chain crossing v31, overlapping chains after substitution, a multi-node cycle, and conflicting nested predecessors. Exercise hardware TBX with a distinct dirty destination, table and index. Mutate individual claim fields while retaining identical dependency masks. Run the ignored LLVM sweep in dedicated CI.

The encoding mask, wrapped dependencies, snapshot semantics, short-form clearing and rounding arithmetic look consistent. The maximum channel sum is 1,020, so rounded narrowing fits exactly.

### Performance and controls

Lookup improves on `four` by approximately 10–17% and beats the supplied expert control throughout. **No displayed size/order establishes parity with tuned Rust.** At 1920×1088 the first-order tuned interval excludes parity narrowly, and the last-order paired interval excludes it. Concurrent execution limits inference. Repeat isolated, preserving the preregistered bounds, paired sampling and both orders. Report missing split/rsplit comparisons, memory costs and uncertainty methodology.

Add matched Rust `vqtbl1q_u8` plus pairwise widening intrinsics. Inspect generated code, literal loads, expert dispatch and tail costs. Benchmark an old-vocabulary K control using paired loads followed by `uzp1/uzp2` to reproduce LD2 ordering without mask construction. Interleave independent widening chains with loads and shuffles. Preserve identical bounds, initialization and disjointness guarantees throughout.

Static review only. No tools or tests run.
