# TypeScript build in Laser K

This is a partial replacement of exact-js-ts-build at Exact3 fa6a2bcc. The mixed test build substitutes K code for selected bodies in a disposable workspace. Only define.rs has both complete ownership and integrated evidence. Local byte conversion has differential evidence. See coverage.csv for the boundaries and evidence.json for per-test call traces. Shipping Rust stays in place.

## Public interface and ownership

| Rust surface | K counterpart today | Owner and publication |
|---|---|---|
| TOOLS_DIR_ENV, TOOLS_CACHE_SUBDIR, TARGET_ECMASCRIPT_EDITION, BUNDLE_FILENAME, MANIFEST_FILENAME, BYTECODE_FILENAME | ts_tools, ts_argv use the corresponding candidates and command literals | Rust exposes these constants and supplies OS path components. |
| Tools, Tools::resolve, resolve_in, bundler | ts_tools | K orders cache probes and chooses terminal states. Rust resolves environment and filesystem requests and keeps executable paths. |
| BuildMode, Release, Development with skip_typecheck | ts_mode, ts_request, ts_build | K rejects a release skip at CLI admission and decides when to request a check. Rust projects the enum. |
| BuildRequest with app_dir, entry_file, contract_dts, expected_sources, dep_root, grants and mode | ts_request, ts_build, ts_harness | Caller lends paths, bytes, source order and grant bits. K tracks the build cursor and issues stage, read, check, bundle and release requests. Rust still implements snapshot traversal and bundle assembly. |
| PublicEnv, Default, new, insert, try_from_pairs, keys | ts_validate, ts_insert, ts_env_error, ts_key | An empty prefix represents a new owner. The adapter feeds borrowed pairs into K in iterator order and drops private storage on refusal. K owns sorted packed state and atomic replacement. |
| define_args | ts_define | K emits NODE_ENV followed by sorted JSON literals. The adapter splits the completed argument stream. |
| ToolDigest and ToolDigests | ts_digest, ts_argv | K computes SHA-256 and requests the version arguments. Rust still probes and trims the version and records checker absence. The adapter reads the executable into memory. |
| ModuleRecord with path, origin and bytes_in_output | ts_package | K locates the innermost package. Rust reads contributions and constructs the public object. |
| ExportClause with range and bindings, BundleSource, export, Deref | ts_export, ts_range | OXC supplies source spans and aliases. K normalizes whitespace and compares half-open ranges. Rust still reparses the slice and checks binding order. |
| AdmitCounts, Default, admit_bundle_with_origins | ts_map, ts_origins, ts_segment, ts_admission, ts_error, ts_intl_ref | K reads maps, groups strict origins, runs JS admission, rewrites traps and chooses the first finding. Rust lends growable buffers, projects the counts and visits OXC references for Intl. |
| BundleManifest with format_version, ecmascript_edition, exports, export_range, modules, uses_intl, defined_env, bundle_sha256 and tools | ts_exports, ts_manifest, ts_key, ts_digest, ts_package, ts_intl_ref | K compares sorted export sets and writes the pretty builder JSON. Rust still owns the record, metadata validation and legacy deserialization defaults. |
| BuiltBundle with bundle_mjs, manifest, manifest_json and counts | ts_build | K requests publication after stage cleanup. Rust retains the component values. |
| Location, BuildError, new, code, From io::Error, Display, Error | ts_site, ts_column, ts_error, ts_invalid_input, ts_env_error, ts_response | K parses checker positions, converts UTF-16 to byte columns, formats admission errors and emits CLI results. Rust still routes files, computes AST positions, and projects OS and compiler errors. |
| ToolOutput, build, build_with_output, build_public_env, build_with_public_env, build_with_default_tools, build_with_hoisted_packages | ts_build, ts_harness, ts_config, ts_argv, ts_schedule, ts_probe, ts_permit | Rust lends the callback and holds resource handles. K selects command arguments, checker settings and path policy. Rust still runs the checker and bundler and drives the optional second bundle. |
| watch_hoisted_inputs | ts_candidate, ts_spec, ts_normalize, ts_strip, ts_split, ts_types, ts_reserved | K issues ordered names. Rust owns the visited set, probes, package manifests, queue and OXC module scanner. |
| check_collected | ts_collected, ts_normal, ts_invalid_input | K stages supplied modules in map order, accounts bytes and requests cleanup on error. Rust projects a fixed checker request and executes IO. |
| bundle_local_esm | ts_local, ts_stage_local, ts_bridge, ts_generate, ts_bind | K controls linking and cleanup, emits bindings and the byte codec, and writes a root-local factory. Rust still resolves a schema and lends typed fields and subprocess results. |
| compile_to_ibc | No K lowering available | Rust verifies the input and calls exact-js-ibex-compile. |

## Boundaries

Portable offsets are u32 and byte charges are u64. UTF-8 text is lent for a call. The Rust interface already guarantees UTF-8 for strings. CLI input, map input and schema text are decoded or validated in K. A packed map or schema loan is private to its producer. The caller retains storage through a resume and publishes only the returned prefix. Short capacity can request fresh storage. A trap discards unpublished work and leaves charge unknown. The Rust adapters retain the public data types, ownership of OS handles, buffer allocation and conversion of completed byte ranges to Rust values.

The K sources build independently of the Rust checkout. The harness flattens base snapshot 007, joins the published admission sources and selects the schema debug formatter from the unmodified vendor files. No build step transcribes production constants from Rust. The local schema projection contains only fields used by the TypeScript emitter. The frozen lease file is unchanged. Full schema resolution has no active K connection in this adapter.

## Reproduction

Source the lane environment. From here run `./check.sh` for both target builds, Lean counts, Node execution, three-arm replay, fresh Rust vectors, mutations, native differential, both Cargo suites, CLI comparisons and the skipped-call control. Use `./check.sh k` for the K build and replay only, and `./check.sh bench` for the seven paired samples. The shell script prints its scratch directory first. It needs LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and the pinned Rust toolchain. RUST_TREE can name an external checkout. Cargo runs offline and locked. Run one full check at a time per target directory.

The adapter and harness do not count as ported source. There are 1,128 lines in oracle/adapter, 1,953 lines of other Rust, Python and JavaScript scaffolding in oracle, and 4,597 lines of K vectors and probes there. The eight implementation files total 1,544 lines, excluding vendored code. The adapter copies the crate into scratch, patches production bodies there, checks all five test files byte for byte, and logs entry into generated safe K bindings. The per-test trace is a separate run using Rust test output capture. The dependent reached tool selection only.
