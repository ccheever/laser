# receipts in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for digest pin success. Compare alternating paired elapsed times after warmup and record peak process RSS. No replacement claim follows from these samples.

## Interface and ownership plan

The table maps public items including their fields and variants by enclosing type. Names are intended entry points or data layouts. See coverage.csv for implementation status. Callers lend UTF-8 bytes and storage. K chooses output lengths and publication order. A capacity refusal discards scratch output and permits retry. The caller releases the backing storage.

### beta_roster.rs

Roster verifier owns set differences and ordered failures. Pin verification has no persistent state.

| Rust | K |
|---|---|
| `WebPolicy` | `rc_web_policy` |
| `BetaPackageSpec` | `rc_beta_package_spec` |
| `BETA_ROSTER` | `rc_beta_roster` |
| `BetaRosterVerdict` | `rc_beta_roster_verdict` |
| `verify_beta_roster` | `rc_verify_beta_roster` |
| `ExternalPackagePin` | `rc_external_package_pin` |
| `verify_decentralized_digest_pin` | `rc_verify_decentralized_digest_pin` |

### lib.rs

Verifier borrows support, evidence and required cells. K owns the first-match search, sorted statuses, failure text, leak deduplication and verdict. The roster and forbidden patterns are immutable K data.

| Rust | K |
|---|---|
| `beta_roster` | `rc_beta_roster` |
| `QualificationKey` | `rc_qualification_key` |
| `SliceReceipt` | `rc_slice_receipt` |
| `SliceReceipt::satisfies_bar` | `rc_slice_receipt_satisfies_bar` |
| `HourlyModuleEvidence` | `rc_hourly_module_evidence` |
| `RequiredSliceCell` | `rc_required_slice_cell` |
| `SliceQualificationStatus` | `rc_slice_qualification_status` |
| `PromotionVerdict` | `rc_promotion_verdict` |
| `verify_b1_promotion` | `rc_verify_b1_promotion` |
| `ReleaseLeak` | `rc_release_leak` |
| `scan_release_artifacts` | `rc_scan_release_artifacts` |
