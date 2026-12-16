# exact-loop defects

The contract below covers loop/src/defects.rs. The implementation and evidence
ledgers distinguish landed operations from the intended interface. The eight
census files remain Rust tests. They invoke the exported methods, the binary
and the real process helpers.

| Rust | K counterpart | State and publication |
|---|---|---|
| TABLE, PLATFORM_VARIABLE, PLATFORMS, QUALIFIED | lo_defects_literal, lo_defects_platform | K owns constant bytes and platform order. Caller owns the copied prefix. |
| Table.defect | LoDefectTable.defect | Invocation borrows an ordered list of LoDefect rows. |
| Defect.id, class, platform, unit, seed, expect, awaited | LoDefect.id, class_name, platform, unit, seed, expect, awaited | Text IDs span validated bytes. Missing awaited is 0xffffffff. |
| Defect::active | lo_defects_active | Pure presence check. |
| Defect::witness_prefix | lo_defects_prefix | Caller supplies capacity. K publishes the full prefix. |
| Defect::misshapen | lo_defects_misshapen | Pure check returns a static diagnostic ID. |
| shape | lo_defects_shape | K finds the first matching ID and seed owner and orders diagnostics. |
| Record.id, unit, seed, platform, status, witness, exit, revision, tree, output_sha256 | LoDefectRecord with exit_code for exit | Invocation retains check bytes, identity and result until publication. |
| WRAPPER_OVERHEAD, wrapper_run_allowance | LO_DEFECTS_OVERHEAD, lo_defects_allowance | K deduplicates active candidates and sums charged phases with the startup allowance. Dispatch supplies limits. |
| run | lo_defects_step, lo_defects_options, lo_defects_select, lo_defects_classify, lo_defects_judge, lo_defects_record | Invocation owns decisions, execution reuse by unit and platform, interruption, witness and publication. Host services lend OS results. |

Use `bash check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, LASER_CACHE_DIR and CARGO_TARGET_DIR set. Use `bash check.sh bench`
for paired timings. See NOTES.md for the projection and remaining host work.
