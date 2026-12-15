# Port study

## Development history

K checks the certificate's wire shape before validating its header. A two-limb two's-complement value implements checked i128 and unsigned weights. The parent links in json.lsrk replace recursion for validation and encoding. An active branch points to its enclosing assumption. Sibling traversal restores that pointer, including after nested splits. The equality queue and coefficient table reuse exclusive space after the tree. The first 150 vectors matched stock on native64 and wasm32. The three-arm run also passed one codec misuse test. Pin dc92ac9 adds record declaration imports but private boolean fields and cross-file record arguments still require joining.

The decimal limbs and the flat JSON tree (json.lsrk and writer.lsrk) are local K helpers. The original tree and writer were shared locally across all three ports. No Exact3 dependency was missing. The roster in base did not include a numbered snapshot of this document store or a 128-bit codec.

Mutation checks initially reported `AssertionError: survived: division` and then `AssertionError: survived: negate`. The original random coefficients rarely exercised a division with a nonzero high limb or a negate carrying out of the low limb. Added bounds at 2^65, cancellation at ±2^64 and extra large decimal and overflow results. All 24 mutations, including the original two, now fail on mismatched results. Native and Wasm matched 155 oracle cases. The three-arm suite passed 156 tests including malformed UTF-8 and Unicode escapes. Lean approved 639 of 1,188 sites at each width with 549 residual checks. The pin contains no validator tests of its own. All three tests in contract-certify passed through the replacement validate body.

The comparison uses release-width wrapping for intermediate negations in bound refinement, matching the release oracle. Explicit arithmetic checks in the reference keep their distinct error strings. Debug Rust may panic on extreme implicit overflow. No general proof of the linear validator or its resource bounds follows from the checks.

## Audit rerun

The first audit regressions exposed 15 wrong decoder answers. Further raw inputs exposed four differences in the outer map used by the harness. The K reader now uses Base 004 UTF-8, string escape and number helpers. The flat tree retains integer lexemes, duplicates and order for the typed visitors. Unknown fields can contain deeper values than the 127 open collections allowed to the typed reader. A separate typed entry point preserves validation on deep values already constructed by Rust. See the [audit response](AUDIT-RESPONSE.md) for the specific cases.

All 288 text cases matched on native64 and wasm32. One additional native comparison passed with a 70-level typed proof. The three-arm suite passed 303 tests including 15 private tests. Lean approved 710 of 1,338 sites on each target, leaving 628 checked at run time. All 40 named mutations were refused. The first Base 004 run reported `AssertionError: survived: leading zero`. A document parser could still reject an extra digit after the mutated number scanner stopped early. Testing the scanner's own return catches that change. The validator has no Rust tests of its own. All three dependent tests passed.

The second audit exposed gaps in the tests for sequence field order, unit payloads and envelope depth. New vectors 284–287 cover each boundary. The typed driver now checks the output length before reading the buffer, and exports the serialized certificate and the Rust result for mutation testing. Applying the text limit to `cv_value` alone changes a successful 71-step proof into a rejection. The mutation runner reports `typed depth refused at cv_value status 0`.

## One workload

Two-premise Farkas contradiction with a Unicode obligation. The audit rerun of `./check.sh bench` on Linux measured the first vector with the pinned Rust toolchain. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 8013900 2820 16783053 2724
k 9382964 2900 17125337 2756
rust 11839502 2940 12701646 2828
K/Rust median, min, max 1.825 1.073 2.094
```

The K path checks a wire schema then traverses it, including decimal limb arithmetic. The measured ratio includes both the transport and the arithmetic. No profile separates those costs, and deep proofs remain unmeasured. The three pairs on a shared host describe this fixture only.
