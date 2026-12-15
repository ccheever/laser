# Port study

## Development history


K checks the certificate's wire shape before validating its header. A two-limb two's-complement value implements checked i128 and unsigned weights. The parent links in json.lsrk replace recursion for validation and encoding. An active branch points to its enclosing assumption. Sibling traversal restores that pointer, including after nested splits. The equality queue and coefficient table reuse exclusive space after the tree. The first 150 vectors matched stock on native64 and wasm32. The three-arm run also passed one codec misuse test. Pin dc92ac9 adds record declaration imports but private boolean fields and cross-file record arguments still require joining.

The decimal limbs and the flat JSON tree (json.lsrk and writer.lsrk) are local K helpers. The latter two are shared by all three lane ports. No Exact3 dependency was missing. The roster in base did not include a numbered snapshot of this document store or a 128-bit codec.

Mutation checks initially reported `AssertionError: survived: division` and then `AssertionError: survived: negate`. The original random coefficients rarely exercised a division with a nonzero high limb or a negate carrying out of the low limb. Added bounds at 2^65, cancellation at ±2^64 and extra large decimal and overflow results. All 24 mutations, including the original two, now fail on mismatched results. Native and Wasm matched 155 oracle cases. The three-arm suite passed 156 tests including malformed UTF-8 and Unicode escapes. Lean approved 639 of 1,188 sites at each width with 549 residual checks. The pin contains no validator tests of its own. All three tests in contract-certify passed through the replacement validate body.

The comparison uses release-width wrapping for intermediate negations in bound refinement, matching the release oracle. Explicit arithmetic checks in the reference keep their distinct error strings. Debug Rust may panic on extreme implicit overflow. No general proof of the linear validator or its resource bounds follows from the checks.

## One workload

Two-premise Farkas contradiction with a Unicode obligation. One invocation of `./check.sh bench` on Linux measured the first vector. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 3404096 2736 6783473 2720
k 3347270 2756 6880439 2724
rust 3366919 2736 6879337 2784
K/Rust median, min, max 2.043 1.993 2.056
```

The K path checks a wire schema then traverses it, including decimal limb arithmetic. On this small certificate it took about twice as long. No profile separates those costs, and deep proofs remain unmeasured. The three pairs on a shared host describe this fixture only.
