# Sign-in audit response

## Update 7 follow-up

K folds grant decisions and manages the trie pages, long IDs and provider failure text. Rust retains the provider and its client names. The Swift gate is unchanged. See coverage.csv, evidence.json and research.md for current scope and counts. The original audit below records the earlier implementation and its evidence.

## Audit at 45ebd54e11

### F1 · Original tests depend on K results

The driver keeps the native-only and all-K skip tests. It compares the successful package trace to an independent inventory and reruns the original suite once per entry. The control changes the returned command, output word or output byte after a successful K call. Each changed result must appear in an actual failed original test. A missing entry, a passing suite, a build failure or a process crash cannot satisfy this gate.

All 13 of 13 controls were refused. See rung3.wrong_answer_controls in evidence.json for the original test names and ../media/oracle/controls.py for the individual edits.

### Boundary tests and audit reproductions

A1s, substitution of the whole Rust native module, is still caught by the native bypass check. In the A2s reproduction the adapter called si_assertion and then returned JSON assembled in Rust. All five ordinary tests passed with every expected entry observed. Changing si_assertion alone then failed to affect those tests. The new control rejects this missing failure. The unbound provider now takes its refusal text from K.

S1, S3 and S4 remain covered by root, prefix and sheet tests. The new revoked_siblings case inserts a and b, clears b on a successful sign-in and checks that a is still revoked. The named S2 edit drops the sibling link. The generated comparison still exercises one million mixed operations against BTreeSet.

### F3 · Ownership

Rust retains public generic serde implementations, typed provider and Door calls, storage page iteration and provider Debug text. The ignored Swift 6 case requires macOS and remains outside the Linux result.

### F4 · Input and storage limits

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

The host iterates over bounded grant frames. A long client uses exact K byte comparisons before the host supplies a matching representative. K stores revocation trie links and terminal bits in independently growing pages. The host searches pages and lends a new page when the current ones cannot reserve a suffix. Keys longer than 65,536 bytes use K comparisons on every matching chunk and a separate terminal. Rust holds their bytes and iterates over candidate keys. The number of words across pages has no u32 counter. The generated comparison forces 40-word pages, reinserts and removes IDs, distinguishes long keys differing in the last byte and clears the set. The comparison forced 26 small pages. Both implementations refused a real 4,294,967,296-byte nonce under EXACT_WIDE_NONCE=1. The test did not allocate a 2³²-word revocation set.

### F5 · Discovery evidence

The fresh sweep used 3214567e49a7c269f30b969994aa3e2fde1541a2, seed 1, at most 40 edits per file and two jobs. It tested 167 edits across 5 files. The fast stage selects reachable tests. Remaining candidates face the entire committed discovery corpus. The tool recorded 165 refusals and 0 timeouts. Of 2 survivors, 2 are explained by equivalence and 0 map to named tests in oracle/resolutions.tsv. The full check refused all 43 named edits.

The ordinary check verifies oracle/mutation-pins.tsv against the compiler pin, local K and order, vendored K, test and vector bytes, scripts used for discovery and each file's result rows. It compares vendored Base files by content with the newest snapshot. The clean run matched 007.

### Reproduction

Run ./check.sh k without the Rust source variables. Run ./check.sh with the Rust tree and the pinned tools for replay, generated comparisons and integration. See README.md for environment variables. The package matched 5 original Linux tests and passed 41 registry tests with 23 ignored. The combined run is in ../media/oracle/combined.json.
