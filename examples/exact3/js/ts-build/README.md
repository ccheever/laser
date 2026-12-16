# exact-js-ts-build in Laser K

Experimental interface for Exact3 fa6a2bcc. The table specifies the target ownership. See coverage.csv for implementation and evidence. Shipping Rust stays in place.

| Public Rust surface | K counterpart | Owner and publication |
|---|---|---|
| TOOLS_DIR_ENV, TOOLS_CACHE_SUBDIR, TARGET_ECMASCRIPT_EDITION, BUNDLE_FILENAME, MANIFEST_FILENAME, BYTECODE_FILENAME | ts_constant | K stores the UTF-8 literals in ROM |
| Tools, Tools::resolve, resolve_in, bundler | ts_tools | K selects cache and candidate order. Host resolves paths and lends executable handles. |
| BuildMode (Release, Development with skip_typecheck), BuildRequest (app_dir, entry_file, contract_dts, expected_sources, dep_root, grants, mode) | ts_mode, ts_build | Caller lends paths, text, source list and grant bits for one job. K owns the mode and stage cursor. |
| PublicEnv, Default, new, insert, try_from_pairs, keys | ts_insert, ts_key | K owns the sorted packed map in exclusive backing. A refused edit keeps its previous prefix. A failed construction drops private work. |
| define_args | ts_define | K emits NODE_ENV followed by sorted JSON literals. Caller retains completed argument bytes. |
| ToolDigest (name, version, sha256), ToolDigests (bundler, checker) | ts_digest, ts_version | K selects version probes and digests each binary, retaining checker absence. |
| ModuleRecord (path, origin, bytes_in_output) | ts_package | K classifies the innermost package and preserves u64 contributions. |
| ExportClause (range, bindings), BundleSource, export, Deref to str | ts_export | K verifies one half-open byte range and ordered aliases before exposing text. |
| AdmitCounts (sourcemap_lines, admit_segments, admit_bytes, prelude_bytes, intl_bytes), Default, admit_bundle_with_origins | ts_origins, ts_segment | K owns source map deltas, locations, strict origin grouping, rewrite and accounting. Caller receives the final UTF-8 prefix and Intl flag. |
| BundleManifest (format_version, ecmascript_edition, exports, export_range, modules, uses_intl, defined_env, bundle_sha256, tools), BuiltBundle (bundle_mjs, manifest, manifest_json, counts) | ts_manifest | K assembles ordered metadata and publishes a built value only after agreement with parsed exports. |
| Location (file, line, col), BuildError (code, message, location), new, code, From io::Error, Display, Error | ts_error, ts_column | K selects the first error and one-based coordinates. Host supplies OS messages and path display. |
| ToolOutput, build, build_with_output, build_public_env, build_with_public_env, build_with_default_tools, build_with_hoisted_packages | ts_build | K requests snapshot, optional type check, bundle, validation and cleanup. Host runs one supplied command and returns status and bytes. |
| watch_hoisted_inputs | ts_stage | K retains consulted files and missing candidates per job, including after refusal. |
| check_collected | ts_collected | K stages the supplied graph in key order, accounts bytes, checks once and releases the directory. |
| bundle_local_esm | ts_local | K stages bindings, links admitted browser modules and emits a root-local factory. |
| compile_to_ibc | ts_compile | K dispatches verified clause or plain module to ibex-compile and maps failure. |

Public data projections, cloning, equality and debug rendering follow the fields. Serialization of public records includes the legacy missing defined_env default. UTF-8 text uses byte slices, indices use u32, byte charges use u64. The host retains OS resources until K requests release. Discard unpublished buffers after a trap and treat the interrupted charge as unknown.

## Reproduction

With LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN and RUST_TREE set, run `./check.sh` or `./check.sh bench`. The oracle and adapter are scaffolding, excluded from coverage.
