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

## Implemented boundary

Each logical row is a sequence of u32 length-prefixed UTF-8 fields. The projection in oracle/adapter/packing.rs omits fields that the original never examines. It packs the five bar booleans in declaration order. K validates field spans and UTF-8. Use the typed adapter for row arity and enum tags. A negative length signals capacity (-1) or invalid data (-2). Only the returned prefix is public.

| rc_run selector | Implementation | Output |
|---|---|---|
| 0 | rc_pin_message and rc_pin | Empty success or complete error |
| 1 | rc_bar | Qualification bit |
| 2 | rc_promote, rc_support and rc_receipt | Admission bit and ordered map inserts and failures |
| 3 | rc_scan | Ordered kind, item and fix triples |
| 4 | rc_roster | Thirteen constant spec rows |
| 5 | rc_verify_beta_roster | Qualification bit and tagged missing, extra and failure lists |

The adapter retains Rust public type declarations, serde derives, the constant mirror and conversion into public collections. The BTreeMap constructor materializes the ordered status map from K insertions. K owns the verification decisions, sorted package differences, ordering of failures, duplicate suppression and error bytes.

## Reproduction details

The harness needs Rust 1.100.1, the pinned Laser and Lean tools, Node, RUST_TREE, K_PIN and EXACT3_PIN. It also accepts KPORT pointing at the pin files. The parent of CARGO_TARGET_DIR holds the scratch workspace. The reference build resolves the registry closure offline, compares dependency versions and checksums with the pinned lockfile and builds with Cargo offline and locked. The macOS launcher selects the SDK linker. The base refresh check rejects stale or edited shared files.

The release example compares the adapter with a second package containing the unchanged Rust source. The fault probe then runs a separate test binary once as a control and once per skipped entry. Supplemental boundary tests run only in that binary. The default crate and dependent suites retain the original tests. See evidence.json for the test inventories, comparisons, hashes, proof sites and directed mutations.

Scaffolding comprises 402 Rust oracle lines including the benchmark, 457 adapter lines, 394 Python lines, 11 JavaScript lines and 11 shell lines. These counts exclude generated bindings and test data.

The additional mutation sample is in oracle/kmutate.tsv. Run it after the main check with the same environment and scratch linker.

```sh
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PATH="$TMPDIR/bin:$PATH"
for file in *.lsrk
do
  kmutate "$file" --max 40 --seed 1 --timeout 25 --root . --run 'python3 -B oracle/replay.py' --out "$TMPDIR/$file.tsv"
done
```
