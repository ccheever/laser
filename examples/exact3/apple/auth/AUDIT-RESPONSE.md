# Apple auth audit response

The audit examined 8c68ae2451 at integration revision 549c1a092f.
The source fixes are in eedc31112f. The final checker ran at cf931b50c5. The [ledger](coverage.csv) and
[run evidence](evidence.json) record the current scope.

## F1. The secrets copy stopped the check

I reproduced the vendor assertion, copied secrets/lib.lsrk from
integration unchanged, and kept the equality check. All 12 provider
files match. The shared text file matches base snapshot 007.
`check.sh` checks these bytes before compiling and writes evidence to
the target directory. The [archive inventory](oracle/archive-audit.json)
covers the crate and its providers. `env -u RUST_TREE ./check.sh k`
verifies and builds the K library and wasm module without Rust sources.

## F2. Lengths at and above 2^32

The old capacity calculation returned zero as soon as a formatted
string and its allowance crossed u32::MAX. The new wide test failed on
all three arms before the change. The capacity is now checked in u64.
K returns literal bytes and field-copy requests for lease, flight and
diagnostic strings. The host can copy a whole field without lending
the string to K or interpreting its bytes as instructions.

K chooses UTF-8 boundaries with one byte of lookahead. The adapter loops
over these loans for answers, record reads and app identifiers. This
removes the empty-callback substitution, the nonstandard record error
and the app length guard. The first-byte rule applies only to the first
loan. A service or record name longer than 64 lends its first 65 bytes
to the ordinary K length check. Errors include the original full name.
Cancellation, missing home and service validation keep their order.

The K probes cover capacities on both sides of 2^32 and of the u64
addition limit, the UTF-8 continuation range and invalid tails.
[Adapter comparisons](oracle/limits.rs) run the same Rust inputs against
both implementations across loan boundaries, including marker bytes
in user data. [The stream test](oracle/inputs/stream.rs) checks repeated
loans with bounded memory. It does not test a contiguous 4 GiB allocation.

**Remaining gap.** The sheet parser still needs whole callback and URL
loans for oa_url, gr_origin and decoded redirect comparison. Above
178,956,967 bytes the scratch allocation is capped at u32::MAX. Above
u32::MAX the entry returns Space. Rust can accept longer strings.
src/lib.rs is partial at rung 3. The other two source rows are complete
under the host-request rule. The workspace probes cover both cutoffs.
Update 7 still uses u32 slice lengths. A streaming URL parser would need
to retain validation, query-key and normalization state across loans.

## F3. Skipping the first app byte

The original K loop starts at zero. Rust now supplies vectors key_495
through key_510 for NUL, /x, trailing invalid bytes, ordinary neighbors
and competing service failures. In particular, NUL with z_.a_x0. and
/x with the same service both return 30. Both forms of the M5 regression
are seeded in the named fault suite. The generated comparison also puts
NUL and slash first, without perturbing the original random streams.

## F4. Equal-length OAuth query keys

The provider comparison is guarded by equal decoded lengths. The audit
found no wrong result. The provider stays verbatim. Rust supplies
page_123 through page_126 for distinct one- and two-byte keys, an exact
duplicate and a duplicate after percent decoding.

## Other mutation and host findings

The new exact-fit answer probe catches M9 alongside the short-buffer
probe. The direct comparison now lends exactly the input length.
Pages 118 through 122 pin trailing space, the adjacent control and
exclamation bytes, plus and tab. The named trailing-space mutation
catches M10. The audit already rejected M1–M4, M6–M8 and M11–M12.
The [sample](oracle/mutation-results.tsv) records each compiler pin.
Security's vectors, tests and K were unchanged, so its original sample
is retained. The other four suites were sampled again.

The host check still includes the simulator typecheck on macOS. The
auditor lacked the simulator SDK. It is present on this machine.
Linux excludes the native Apple framework and Swift tests by name.
The recording framework still runs there. No Linux or physical iOS
execution is claimed here.

## Final verification on 3214567e

The full check passed from an archive of the crate and all provider
inputs. All 78 entries matched their original inventory. The K-only
run from eedc31112f and the full run had the same assembled source
hash. Lean approved 915 sites and kept 443 runtime checks.

* All 671 Rust calls regenerated identically. With 19 private cases,
  690 passed on each of optimized native, ASan/UBSan, Pilot and wasm32.
* The 28 framework traces, five million generated comparisons and 80
  groups of adapter boundary cases agreed. The separate streaming run
  checked 4,294,967,305 bytes in 65,537 loans, including the final nine
  bytes beyond 2^32.
* All 54 named mutations and 44 sampled mutations were rejected. Each
  of the 19 skipped bindings failed its selected integration test.
* Auth passed 34/34 and account-origin passed 46/46, including all five
  Swift tests. The first account-origin run failed the gone mutation
  because the mutated host reported a late send instead of the expected
  invalidated-session exception. The unchanged test passed on the full
  rerun. The first failure is preserved in the lane report.
* The combined repository gate timed out. Its four components passed
  separately. Reference checking found zero errors or unchecked entries.
