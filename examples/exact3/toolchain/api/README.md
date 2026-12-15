# toolchain/api in Laser K

## Interface and ownership

K names use the `tc_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| android_sdk::TARGET_SDK, root, resolve_platform_jar | tc_TARGET_SDK, root, jar | K ranks SDK entries and joins paths from OS observations |
| Target, ALL, tag, parse, TARGET | target, tag, parse, native | K host table and caller platform selection |
| ArtifactTarget, tag, parse | target, tag, parse with mobile and any | K tag table |
| Component, from_part_name, validate_pack_target, accepts_host_target | Component schema, component, pack, accepts | K compatibility and refusal logic |
| File, Manifest, Part, ReleaseHead, ReleaseReceipt | same named schemas | K typed fields and ordered file and part maps |
| Use, Pack, Fetch, Packed, Installed | same named schemas | K record values including paths and byte counts |
| Refusal, new, with_remedy, Display, Error, Result | refuse and display, success or refusal | K code, reason, optional remedy and fallback |
| cohort::CohortReceipt, CohortBuildPlan, CohortRefusal | same named schemas | K receipt list, ordered plans and tagged errors |
| CatalogReleaseStatus, as_str, CatalogPartPin, CatalogReleasePin | same named schemas and status strings | K defaults and pins |
| resolve_cohort_release, plan_per_cohort_ota | resolve, ota | K selection and containment checks |
| CodemodEdit, ManualStep, UpdatePlan, plan_exact_update | same named schemas, update | K edit and line lists |
| release_matrix::DistributionProfile, ALL, as_str, parse, permits_native_code_ota | DistributionProfile, profile, permits_native | K table and alias matching |
| ReleasePlatform, HostEnvironment, HostBuildMode, plan_host_target, plan_ios_build_mode | same named schemas, host, ios | K flags, modes and setup errors |
| generate_privacy_manifest | privacy | K grant scan and XML |
| StabilityRow, StabilityStatus, STABILITY_INVENTORY, OsSupportPolicy, BETA_OS_SUPPORT_POLICY | same named schemas, inventory, policy | K static rows and platform arrays |

K allocates temporary nodes in an exclusive workspace loan and publishes only the returned output prefix. The caller supplies input bytes, workspace capacity and output storage and releases them after the call. A refusal publishes an error or a status. Retry with fresh loans after a capacity failure. Nothing persists across calls. Rust in `oracle/` is test scaffolding only.
