# Device audit response

## Update 7 follow-up

K packs and reads DevReading, stores the network log in DevEvent pages, removes detached IDs and formats a pending HostReply pair. Rust retains the borrowed JSON projection and opaque replies. See coverage.csv, evidence.json and research.md for current scope and counts. The original audit below records the earlier implementation and its evidence.

## Audit at 45ebd54e11

### F1 · Original tests depend on K results

The driver keeps the native-only and all-K skip tests. It compares the successful package trace to an independent inventory and reruns the original suite once per entry. The control changes the returned command, output word or output byte after a successful K call. Each changed result must appear in an actual failed original test. A missing entry, a passing suite, a build failure or a process crash cannot satisfy this gate.

All 15 of 15 controls were refused. See rung3.wrong_answer_controls in evidence.json for the original test names and ../media/oracle/controls.py for the individual edits.

### Boundary tests and audit reproductions

D1 and D2 still fail the original replay. D3 removes the two-word spare-capacity guard. The new one_spare case publishes eight live replies into 18 words. The ninth must report SHORT without modifying the last word or losing a reply. The named gate requires the one-word guard to fail. The generated map test also checks insertion, replacement and removal against BTreeMap. It moves the final reply into the vacated slot on removal. dev_publish has replay and generated evidence outside the original integration trace.

### F3 · Ownership

Rust retains the public generic serde implementations, typed callbacks and payload moves. It uses Debug for the pending HostReply pair. The lib.rs and native.rs rows remain partial.

### F4 · Input and storage limits

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

OS and architecture are quoted by K across UTF-8 chunks, with quote boundaries removed by the host. The external test checks both returned values, including an emoji split by the nominal chunk size, controls, quotes, backslashes and literal marker bytes.

### F5 · Discovery evidence

The fresh sweep used 3214567e49a7c269f30b969994aa3e2fde1541a2, seed 1, at most 40 edits per file and two jobs. It tested 207 edits across 6 files. The fast stage selects reachable tests. Remaining candidates face the entire committed discovery corpus. The tool recorded 205 refusals and 0 timeouts. Of 2 survivors, 2 are explained by equivalence and 0 map to named tests in oracle/resolutions.tsv. The full check refused all 43 named edits.

The ordinary check verifies oracle/mutation-pins.tsv against the compiler pin, local K and order, vendored K, test and vector bytes, scripts used for discovery and each file's result rows. It compares vendored Base files by content with the newest snapshot. The clean run matched 007.

### Reproduction

Run ./check.sh k without the Rust source variables. Run ./check.sh with the Rust tree and the pinned tools for replay, generated comparisons and integration. See README.md for environment variables. The package matched 11 original Linux tests and passed 41 registry tests with 23 ignored. The combined run is in ../media/oracle/combined.json.
