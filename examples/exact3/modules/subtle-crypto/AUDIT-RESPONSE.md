# Independent audit response

## Round 4 on 3214567e

### X-R4-1

Every 257th iteration is eligible for a repeat after comparison with the unmodified Rust answer. The comparison example arms a thread-local watch for one named binding, consumes it only after a successful K call and requires the changed result to reach the caller. The scratch negative control must fail with `missing K call sc_p_verify in p_verify`. A build failure, different assertion or silent fallback fails the check.

The scratch fault uses the original P-256 verifier for messages longer than eight bytes. The generated comparison must miss sc_p_verify. For each of the ten groups the repeat changes a K status or verification bit, including on invalid inputs. The two derivation paths share sc_derive but count their observations separately.

The run recorded 38,920 changed answers across decrypt 3,892, ed_verify 3,892, encrypt 3,892, hkdf 3,892, p_sign 3,892, p_verify 3,892, pbkdf 3,892, rsa 3,892, sign 3,892, verify 3,892. These are sampled dependencies, separate from the fixed operation probes and the ordinary one-million-input comparisons.

### C-R2-1a and C-R2-1b

The SHA-512 padding and RSA-PSS zero-padding mutations remain in the fixed replay. The auditor separately refused both. The comparison includes the 139,264-case SEC1 transcript. The original PBKDF2 request for usize::MAX bytes panicked on the audit host during allocation. No successful oracle answer or multi-gigabyte allocation is claimed for that case.

### Evidence and reproducibility

The full run refused 35 fixed edits. In rung2 the entries of refused_sha256 and failed_tests have the same order as refused. Each digest covers the exact mutant.lsrk submitted to laser test, including its selected tests. Compilation failures and incomplete entries do not qualify.

The generated command comment names the absolute source file. A second macOS build in a different directory changed only that comment. The raw watched hash is instrumented_raw_sha256. The instrumented_sha256 and differential.bindings_sha256 fields normalize the source path to $SOURCE. This does not establish cross-platform byte equality. The independent Linux run covered the earlier native checks and skipped Wasm and the fixed edit list. This macOS arm64 replay ran both.

## X-1 — returning Rust's answer after calling K

The old call counter accepted a discarded return. Each of the 16 operation probes now runs once normally and once with a single changed result in a test copy of the generated bindings. The watch is local to the thread and starts after setup. It changes a value, output or state only after ABI success. The public result or effect must change. Each probe also runs against plain Rust and must report a missing K call.

For the discard control, oracle/run.py inserts a real call to sc_verify in the original Rust hmac_verify body and discards its answer. The check requires calls::verify to report `ignored K result sc_verify`. A missed call, compile failure or unrelated panic fails the control. The evidence records the seeded source digest and the probe results. The ordinary crate and registry tests run without the watch. These probes establish dependence for the tested operations and inputs.

## E-1 — native link on the audit host

The auditor's linker rejected an SDK target in a macOS 27 text stub. Both native arms linked and passed here on macOS arm64 with Homebrew LLD 22.1.8. The driver still requires both native arms. We could not verify the auditor's toolchain here.

## Ownership and replay on compiler 3214567e (Update 7)

The auditor found no mismatches on 138 additional inputs. The arithmetic and vectors are unchanged. The full comparison still includes error text and refusals, the SEC1 transcript and the separate fixed fault list. K owns the cryptographic arithmetic. Unix entropy and borrowed memory are host inputs. The implementation remains variable-time with no guaranteed erasure.

All vendored base files match snapshot 007. The per-file sweep records in mutation-sweep.tsv account for 397 seeded edits, 387 refused immediately, 6 refused by additional tests and 4 equivalent edits. See mutation-survivors.tsv for the reasons. Unchanged files retain their previous compiler pins.

## Earlier findings and results at the time

### C1 — compact SEC1 keys

The exact tag 05 point, message and signature from the report failed on the previous K implementation. The new test also checks a tampered message. The decoder now selects the smaller of y and p−y for compact keys, after converting from Montgomery form. Tags 02 and 03 select parity. Tag 04 supplies both coordinates. All forms retain field and curve checks.

The full check runs `oracle/sec1.rs` against Rust and then the native adapter. Four signing keys × 256 tags × lengths 0 through 67 × two messages give 139,264 comparisons. The transcript lists every accepted tuple and the count per signing key. Any accepted tampered message fails the run. The committed K suite includes a compact success, malformed coordinates, invalid tags, both compressed parities and short and long signatures. The length guard rejects lengths other than 33 and 65 before decoding.

### C2 — padding, counter and decimal mutations

The Rust oracle covers SHA-384 and SHA-512 HMAC messages of 112, 113 and 240 bytes, AES-GCM across the counter carry, and formatting a 20-digit public error field. The fixed mutation list changes the padding expression for each digest, shortens the counter and decimal loops and reverses compact point selection. Each must produce a failed K test.

### C3 — large outputs

A single portable K slice cannot hold 2^32 bytes. The adapter now lends successive aligned windows for large GCM and PBKDF2 results. K carries the GHASH accumulator, authenticated byte count, CTR position and PBKDF2 block index. The host keeps the whole output private until success. An invalid final tag discards all earlier plaintext.

The split-loan Rust comparison covers seal and open. The native supplemental test tampers with an earlier chunk and compares a multi-window derivation with one continuous derivation. Private counter tests use independent AES block answers from OpenSSL and Rust HMAC answers at offsets immediately before and at 2^32 and at the last legal block. Refusals cover misalignment, empty intermediate chunks and exhausted counters. No multi-gigabyte allocation was attempted. Other individual input slices, including AAD and passwords, must fit u32. This experimental code remains variable-time and unsuitable for production secrets.

### C-R2-1a, C-R2-1b and C-R2-2

The HMAC vectors alone exercised the segmented SHA-512 implementation. The new Ed25519 signing vector includes an 80-byte message following the 32-byte prefix. This takes the vendored hash to the 112-byte padding boundary. The check changes its padding offset from 144 to 143 in the declarations reachable from that signing test.

The PSS test starts with a valid masked encoding. Flipping one bit immediately before the delimiter changes a zero padding byte while leaving the delimiter, salt and hash intact. Removing the padding byte check now lets that invalid encoding through and fails the test.

The native check also substitutes the complete Rust implementation and requires a missing-call failure from each operation test, including encryption. The same tests then require successful calls to the named K bindings in the scratch adapter. The ordinary crate, registry and SEC1 comparisons run separately without instrumentation.

Arithmetic and cryptographic decoding run in K. The host supplies entropy and memory. The implementation is variable-time, gives no secret-erasure guarantee and requires single input loans other than the windowed GCM message to fit u32. It is unsuitable for production keys.
