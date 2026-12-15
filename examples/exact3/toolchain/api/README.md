# toolchain/api in Laser K

## Interface and ownership

K names use the `tc_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| android_sdk::TARGET_SDK, root, resolve_platform_jar | tc_TARGET_SDK, tc_root, tc_jar | K ranks SDK entries and joins paths from OS observations |
| Target, ALL, tag, parse, TARGET | tc_tag, tc_tag_id and native in tc_dispatch | K host table and caller platform selection |
| ArtifactTarget, tag, parse | tc_tag and tc_tag_id with mobile and any | K tag table |
| Component, from_part_name, validate_pack_target, accepts_host_target | tc_Component_id, tc_pack, tc_accepts | K compatibility and refusal logic |
| File, Manifest, Part, ReleaseHead, ReleaseReceipt | same named schemas | K typed fields and ordered file and part maps |
| Use, Pack, Fetch, Packed, Installed | same named schemas | K record values including paths and byte counts |
| Refusal, new, with_remedy, Display, Error, Result | tc_refuse and typed operation results | K code, reason, optional remedy and fallback |
| cohort::CohortReceipt, CohortBuildPlan, CohortRefusal | same named schemas | K receipt list, ordered plans and tagged errors |
| CatalogReleaseStatus, as_str, CatalogPartPin, CatalogReleasePin | same named schemas and status strings | K defaults and pins |
| resolve_cohort_release, plan_per_cohort_ota | tc_resolve, tc_ota | K selection and containment checks |
| CodemodEdit, ManualStep, UpdatePlan, plan_exact_update | same named schemas, tc_update | K edit and line lists |
| release_matrix::DistributionProfile, ALL, as_str, parse, permits_native_code_ota | tc_DistributionProfile, tc_profile | K table and alias matching |
| ReleasePlatform, HostEnvironment, HostBuildMode, plan_host_target, plan_ios_build_mode | same named schemas and tc_host | K flags, modes and setup errors |
| generate_privacy_manifest | tc_privacy | K grant scan and XML |
| StabilityRow, StabilityStatus, STABILITY_INVENTORY, OsSupportPolicy, BETA_OS_SUPPORT_POLICY | same named schemas, tc_inventory, tc_policy | K static rows and platform arrays |

## Calling K

`tc_run(t: Slice[u8], edit s: Slice[u32], edit tmp: Slice[u8], edit d: Slice[u8]) -> u64`

The caller lends UTF-8 JSON bytes in `t` and three disjoint, exclusive buffers. K validates UTF-8, allocates a flat tree in `s`, runs the operation and counts output bytes even after `d` fills. A zero return rejects the input. All one bits mean the workspace ran out. Otherwise subtract one for the required byte count, including for domain errors. Publish that many bytes of `d` only if they fit. On shortage discard the entire attempt and retry with larger buffers. On a trap discard the attempt with unknown charge. The caller accounts for the call and releases all buffers. K retains no references or heap state.

The JSON object selects an `op`. Use `wire` with `type` and `value` for the named records in schema.lsrk. Other operations include `target`, `artifact`, `native`, `component`, `pack`, `accepts`, `profile`, `platform`, `ios`, `privacy`, `inventory`, `policy`, `resolve`, `ota` and `update`. The output follows the selected operation. For example, `{"op":"profile","value":"app-store"}` returns the canonical name and OTA permission as a JSON pair. A Refusal carries code, reason, optional remedy and display text. This crate leaves `tmp` unused.

For `root` and `jar`, K asks for missing observations with a leading question mark. The caller repeats the request with the named environment or home value, the pinned jar's `exact` flag, or directory entries in `value` as name and file-status pairs. A null environment value means absent. A null file status requests a probe. K picks the path or emits a missing-platform error. The host owns environment reads, directory enumeration, file probes and the SDK base path. It can drop an outstanding request to cancel. Native paths can travel as Unix bytes or Windows UTF-16 units. The integration adapter materializes constant tables from the K build and maps selected records back to borrowed Rust references.

## Reproduction

```bash
source /home/ccheever/k-port/lanes/api-small/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/toolchain/api"
./check.sh
./check.sh bench
```

The check joins K modules in the order in `oracle/check.py`, regenerates the Rust vectors offline, compares them with `oracle/vectors.jsonl` and writes `evidence.json`. Each vector stores the input object and the exact answer string or null. Use the generator in `oracle/cases.py` for examples. The native, Wasm, three-arm, mutation and integration runs use the lane scratch tree. The independent bench command times the first vector and leaves evidence unchanged.

The harness has 639 source lines directly in `oracle/`. The integration adapter has 306 in `oracle/adapter/`. These physical counts include Python, JavaScript and Rust, excluding manifests, lockfiles, generated bindings, data and the 7-line shell launcher. None count toward coverage. Rust and serde run in the test scaffolding. K implements the concrete wire formats used here.
