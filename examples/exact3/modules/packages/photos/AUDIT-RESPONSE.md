# Photos audit response

## Update 7 follow-up

K keeps the compact URI state and growth policy, stores attachment IDs and kinds and renders the whole selection and the DoorError message. Rust materializes borrowed attachments and handles paths. See coverage.csv, evidence.json and research.md for current scope and counts. The original audit below records the earlier implementation and its evidence.

## Audit at 45ebd54e11

### F1 · Original tests depend on K results

The driver keeps the native-only and all-K skip tests. It compares the successful package trace to an independent inventory and reruns the original suite once per entry. The control changes the returned command, output word or output byte after a successful K call. Each changed result must appear in an actual failed original test. A missing entry, a passing suite, a build failure or a process crash cannot satisfy this gate.

All 18 of 18 controls were refused. See rung3.wrong_answer_controls in evidence.json for the original test names and ../media/oracle/controls.py for the individual edits.

### Boundary tests and audit reproductions

For F2, the Rust caller in oracle/limits.rs constructs PickPolicy with max_count 100, successfully stages 64 items and requires SelectionLimitExceeded { count: 65, limit: 64 } on the next item. It checks the retained count before teardown. The replay checks the K clamp at and above 64. P3 failed in scratch with “Error: laser_test_upper_clamp”. The named upper_clamp mutation repeats the change from 64 to 65 on every full check.

P1 now fails mime_bracket, which checks that Z folds and [ stays unchanged. P2 and P4 remain covered by URI and MIME cases. Two further sweep survivors now fail the named gate. mime_encoding checks invalid and valid UTF-8. mime_exact checks capacities 54, 55 and 56 for a 55-byte error. These post-discovery tests have a separate regression hash and run on the ordinary native and wasm32 arms.

### F3 · Ownership

F3 is recorded on the native.rs row. Rust Debug renders DoorError inside wire. The public derives for MediaKind, PickPolicy and PickedAttachment, file operations, typed storage and Door calls remain Rust. On macOS the original e7 test requires an iPhoneSimulator SDK. The README gives the Xcode invocation. The Linux test ran its source assertions.

### F4 · Input and storage limits

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

K trims MIME over multiple loans using 64-bit offsets and folds unsupported text in pieces. K compacts each decimal URI run across chunks before applying the MediaStore grammar. Tests cover Unicode whitespace, a long unsupported MIME string, a 262,216-byte URI, a bad suffix, a long asset ID and an offset above 2³².

### F5 · Discovery evidence

The fresh sweep used 3214567e49a7c269f30b969994aa3e2fde1541a2, seed 1, at most 40 edits per file and two jobs. It tested 205 edits across 6 files. The fast stage selects reachable tests. Remaining candidates face the entire committed discovery corpus. The tool recorded 199 refusals and 0 timeouts. Of 6 survivors, 4 are explained by equivalence and 2 map to named tests in oracle/resolutions.tsv. The full check refused all 55 named edits.

The ordinary check verifies oracle/mutation-pins.tsv against the compiler pin, local K and order, vendored K, test and vector bytes, scripts used for discovery and each file's result rows. It compares vendored Base files by content with the newest snapshot. The clean run matched 007.

### Reproduction

Run ./check.sh k without the Rust source variables. Run ./check.sh with the Rust tree and the pinned tools for replay, generated comparisons and integration. See README.md for environment variables. The package matched 8 original Linux tests and passed 41 registry tests with 23 ignored. The combined run is in ../media/oracle/combined.json.
