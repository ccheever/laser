# Port study

## Development history


K owns a flat JSON tree (json.lsrk, writer.lsrk, shared locally across this lane) and wire normalization (schema.lsrk). There is no numbered base snapshot of the JSON store in the merged tree. Oracle inputs include all eight Rust tests. The first run failed on the empty privacy XML with returned size 402 versus expected 376 including the status byte. The Rust multiline string strips leading spaces, and a scratch abbreviation had corrupted DOCTYPE. The corrected writer matched all 286 native and Wasm cases, then 287 three-arm cases including private codec misuse.

## Final differential and integration checks

The expanded corpus has 336 cases. It includes the three cohort and five release-matrix test groups, target and distribution tables, exact refusal text, Unicode escapes, non-UTF-8 Unix paths, SDK ordering, nullable and omitted fields, version boundaries and seeded edits. All matched on native64 and wasm32. The three-arm run passed 338 tests including codec misuse and the SDK request sequence. Each of 23 seeded changes produced a mismatch. Lean approved 1,143 of 1,687 sites per target with 544 residual checks.

In the first integration run the archive test expected a Git index in the source export and failed with the following output.

```text
subprocess.CalledProcessError: Command '['git', 'ls-files']' returned non-zero exit status 128.
FAILED (errors=1, skipped=4)
error: test failed, to rerun pass `-p exact-toolchain --test archive`
```

The adapter now creates a local index of the disposable export in scratch before replacing any bodies. The adapter keeps the public Rust types for clients, obtains static data from K at build time and uses the generated bindings for queries. All 8 unmodified API and 97 exact-toolchain tests passed. There is no missing workspace dependency. The adapter uses serde for transport. The K library owns the concrete operations and wire schema. The Unicode Debug classification transitions in unicode.lsrk were generated from the local Rust character tables by oracle/escape.rs. Repeat the generation if the reference Unicode version changes.

## Host limits and authoring

The stock oracle performs real Unix environment reads in child processes and creates temporary SDK layouts. It covers missing directories, absent jars, pinned precedence and competing dotted versions. The synchronous original has no cancel operation. The K test drops an outstanding request and verifies a fresh lookup has no inherited result. An unreadable directory is represented by an empty listing, matching the reference's missing-platform outcome. The adapter skips unreadable entries and names without a Unicode representation, as the reference does. Windows and macOS path behavior has no live OS evidence here. The harness and the timing reader expect Linux.

K uses byte comparisons and explicit UTF-8 escaping instead of a generic character formatter. Ordered map serialization scans keys repeatedly, a potential cost for large manifests. Source joining still applies at compiler update 1. The writer has a private boolean and the version parser returns a record across module boundaries. The integer-only declaration import cannot express those function signatures.

## One workload

Shop release candidate update with manifest, import and manual storage step. One invocation of `./check.sh bench` on Linux measured the first vector. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 5614470 2916 5035843 2972
k 5614050 2860 5164116 2956
rust 5668131 2916 5014731 2952
K/Rust median, min, max 0.897 0.885 0.92
```

The input has a single source file. Large file or cohort scans and filesystem interactions are unmeasured. The three pairs on a shared host describe this fixture only.
