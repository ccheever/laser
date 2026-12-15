# oauth audit response

## O1–O6 and JSON verdicts

The auditor caught O2 only in the release comparison. test_oa_invalid_port_before_scheme now distinguishes file URLs with -1 and 65536 from 65535 before scheme checking. The check changes the upper bound to 65536. URL, encoding, escaped claims and compact-token vectors cover O1 and O4–O6. O3 is equivalent. At exp equal to i64::MAX minus positive leeway, the sum is i64::MAX and no now can be greater. test_oa_expiry_limits checks either side and equality at both signed limits.

The adapter branches on oa_claims before materializing JSON. oa_claim_detail projects an escaped mismatched issuer or a signed expiry directly from the payload. test_oa_details and claim_error_details check absent and non-string fields, duplicate escaped keys, Unicode and negative time. The generated comparison includes one million claim payloads. Rust still constructs a successful serde_json::Value and reports syntax errors with serde’s text. These paths remain partial.

K constructs OaFlight and publishes the ticket and live record together in oa_issue_refresh. Rust carries five opaque words and passes them back to oa_finish_refresh. test_oa_issue checks short storage and the authority round trip. test_oa_short_images checks failed publication and malformed fields. Rust retains the entropy read, live OAuthEdge and door calls, Debug formatting and public type conversion. Both source rows remain partial.

## F3. Compiler identity and clean replay

oracle/run.py checks the git revision printed by the actual Laser executable against the selected pin, records its full version and SHA-256 and rechecks identity before publishing results. Setting K_PIN to 91ed8193ec878057442a32463ff2c33e4a7b57be with the new binary made ./check.sh k exit 1 with “compiler pin mismatch”.

The read-only archive at 596f6c0a4 built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 335a4d45, snapshot 006 and Rust 1.100.1 on macOS arm64. The reviewer ran the previous revision on Linux x86-64. The current run checks 152 Rust vectors and 37 private tests on optimized native, native ASan and UBSan, Pilot and Wasm. It refused 35 directed faults and 30 bypasses. All 9 enabled crate tests and 10 dependent tests passed. The release comparison checked 9,000,000 cases.

kmutate sampled 280 changes across 8 implementation files with seed 1 and up to 40 per file. The copied tree ran the committed vectors and private tests in Wasm. New private witnesses ran against isolated copies of surviving functions and their callers with an unchanged control. oracle/kmutate.tsv records 273 refusals, 0 timeouts and 7 equivalents. mutation-survivors.tsv gives each equivalence argument.

The ABI uses u32 slice lengths on both targets. Length conversions are checked. A field or packed image above that limit cannot cross this interface. The audit inferred that limit and this pass did not allocate a 4 GiB case.
