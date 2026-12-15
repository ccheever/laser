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

The adapter retains Rust public type declarations, serde derives, the constant mirror and conversion into public collections. The BTreeMap constructor materializes the ordered status map from K insertions. K owns the verification decisions, sorted package differences, ordering of failures, duplicate suppression and error bytes. Oracle Rust is 270 lines including the benchmark. Adapter Rust is 457 lines including shared packing. Neither counts as K.

## Reproduction details

Use the lane environment or supply the tool paths above, RUSTUP_TOOLCHAIN from the reference and KPORT pointing to the pin files. Outside that environment provide K_PIN and EXACT3_PIN. The harness records the actual Rust version and hashes the compiler executable. It builds a workspace in the parent of CARGO_TARGET_DIR, checks the resolved packages against the pinned lock and uses Cargo offline with the lock enforced. The setup requires Node for Wasm. On macOS a scratch clang launcher selects the Apple linker for the local SDK.

The harness also includes 299 Python lines, 11 JavaScript lines and a six-line shell launcher. The committed vector text and private K tests are test data. The file oracle/kmutate.tsv records the extra mutation sample separately from the directed edits in evidence.json. To repeat it after the default check, run the following in the sourced environment. Give TMPDIR and PATH the same scratch location and clang launcher as the runner.

\`\`\`sh
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PATH="$TMPDIR/bin:$PATH"
for file in *.lsrk
do
  kmutate "$file" --max 4 --seed 1 --root . --run 'python3 -B oracle/replay.py' --out "$TMPDIR/$file.tsv"
done
\`\`\`
