# Media audit response

## Update 7 follow-up

K stores the typed PCM rows, manages ring growth and drain budgets and writes both the index panic and MediaError text. The former host step that checked Debug text with base_validate is gone. The current direct call is med_edge_error. The panic probe changes med_index_error separately. See coverage.csv, evidence.json and research.md for current scope and counts. The original audit below records the earlier implementation and its evidence.

## Audit at 45ebd54e11

### F1 · Original tests depend on K results

The driver keeps the native-only and all-K skip tests. It compares the successful package trace to an independent inventory and reruns the original suite once per entry. The control changes the returned command, output word or output byte after a successful K call. Each changed result must appear in an actual failed original test. A missing entry, a passing suite, a build failure or a process crash cannot satisfy this gate.

All 18 of 18 controls were refused. See rung3.wrong_answer_controls in evidence.json for the original test names and ../media/oracle/controls.py for the individual edits.

### Boundary tests and audit reproductions

The expected native set now includes med_recording_json. In a scratch A2m reproduction, the stock file creation body followed calls to med_file and med_filename. All eight ordinary tests passed and every expected call appeared. Only the two discarded answers failed to change the suite, so the new required set rejects A2m.

X1 and X2 remain covered. X3 changes a shift inside the filename nonce. nonce_high fixes the hasher inputs and checks timestamps 2,147,483,647, 2,147,483,648 and 4,294,967,296. This distinguishes the shift even though the real filesystem path uses fresh entropy.

### F3 · Ownership

For F3, lib.rs names the serde_json index panic text reconstructed by Rust. The native.rs row names Rust Debug for MediaError. Rust also supplies the typed serde traits, files, clock, entropy and Door operations. The profile probe checks caller state and panic text with overflow checks and debug assertions set independently.

### F4 · Input and storage limits

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

The host lends short prefix and extension markers to med_filename and expands the returned bytes with the original UTF-8 pieces. The shared test compares a long filename failure. PCM drains use at most 4,096 output rows per loan. The test checks one gap and all 8,200 retained chunks.

### F5 · Discovery evidence

The fresh sweep used 3214567e49a7c269f30b969994aa3e2fde1541a2, seed 1, at most 40 edits per file and two jobs. It tested 207 edits across 6 files. The fast stage selects reachable tests. Remaining candidates face the entire committed discovery corpus. The tool recorded 206 refusals and 0 timeouts. Of 1 survivors, 1 are explained by equivalence and 0 map to named tests in oracle/resolutions.tsv. The full check refused all 55 named edits.

The ordinary check verifies oracle/mutation-pins.tsv against the compiler pin, local K and order, vendored K, test and vector bytes, scripts used for discovery and each file's result rows. It compares vendored Base files by content with the newest snapshot. The clean run matched 007.

### Reproduction

Run ./check.sh k without the Rust source variables. Run ./check.sh with the Rust tree and the pinned tools for replay, generated comparisons and integration. See README.md for environment variables. The package matched 8 original Linux tests and passed 41 registry tests with 23 ignored. The combined run is in ../media/oracle/combined.json.
