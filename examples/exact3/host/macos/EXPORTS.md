# macOS release interface for K

Vendor **[shared/release.lsrk](shared/release.lsrk)** unchanged. It has no
imports. The names, field order, field types and completion codes below
are stable. [The example client](oracle/release_client.lsrk) imports the
records it uses, including nested types, from that single file. Run
`./check.sh shared` to test the separately compiled client without Rust.

| Rust item | Public K record or operation | File to vendor |
| --- | --- | --- |
| exact_macos::MacosBuildOptions | MacosBuildOptions, macos_build_options | shared/release.lsrk |
| exact_macos::package::ReleaseOptions | ReleaseOptions, macos_release_options | shared/release.lsrk |
| exact_macos::build::build_artifacts | MacosBuildRequest, macos_build_artifacts, macos_build_preflight | shared/release.lsrk |
| exact_macos::build::BuildError | BuildError, macos_admission_error, macos_presentation_error, macos_tool_error | shared/release.lsrk |
| exact_macos::build::PresentationFailure | PresentationFailure, MacosAdmissionRefusal | shared/release.lsrk |
| Result of build_artifacts | MacosBuildCompletion, macos_build_success, macos_build_failed, macos_build_phase | shared/release.lsrk |

## Requests

All handles are one-based u64 slots in the caller's tables, never raw
pointers. Zero represents absence. An explicitly supplied empty string
or path still occupies a slot. Keep the slots and their backing storage
alive until the consumer finishes reading the result. A path slot names
a native path and preserves its original encoding.

* MacosBuildOptions holds release and unsigned as bool, then out_dir
  (path), bundle_id_override, version_override, build_number_override
  and signing_identity (strings). All five handles are optional.
* ReleaseOptions holds dmg (bool), notary_profile (optional string),
  host_pack (optional path) and export_host_pack (bool).
* macos_build_artifacts takes a nonzero app_dir path handle and both
  option records by value. It creates a MacosBuildRequest for the build
  provider. This operation requests work without launching tools.
* macos_build_preflight takes the request, profile_blank (trimmed profile
  is empty), developer_id (trimmed identity is neither empty nor a single
  hyphen) and macos (the build host). It returns 0 to continue, 1 for a
  release-only artifact in development, 2 for invalid notarization inputs
  or 3 for an unsupported host, in that priority order.

## Completions

Construct a successful result with macos_build_success(product, package).
The product slot names the complete MacosProduct and package names a
MacosPackage or zero. On failure pass a BuildError to macos_build_failed.
Use macos_build_phase before reading a payload. Its return values match
the existing xcli_macos phases in cli/release/macos.lsrk.

| Phase | BuildError.tag | Payload |
| --- | --- | --- |
| 2 | 0 | Product and optional package slots |
| 3 | 3 | Admission message string slot |
| 4 | 4 | PresentationFailure with plan, source_map, refusals and count |
| 5 | 5 | Tool message string slot |

A zero phase rejects a malformed or mixed completion. No table is
dereferenced by the phase check. The owner resolves handles in the
corresponding table and checks bounds. The presentation payload retains
the actual Plan and Contract SourceMap together. Its refusals handle
names an ordered list of count rows and may be zero for an empty list.
Each MacosAdmissionRefusal has four u64 slots for optional key, ordered
site set, message and optional guidance. Preserve the original site set
and row order until the CLI's source-mapped diagnostic has been built.
