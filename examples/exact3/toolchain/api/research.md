# Port study

## Development history

K owns a flat JSON tree (json.lsrk, writer.lsrk, shared locally across this lane) and wire normalization (schema.lsrk). At the initial checkpoint Base had no numbered snapshot of this document store. Oracle inputs include all eight Rust tests. The first run failed on the empty privacy XML with returned size 402 versus expected 376 including the status byte. The Rust multiline string strips leading spaces, and a scratch abbreviation had corrupted DOCTYPE. The corrected writer matched all 286 native and Wasm cases, then 287 three-arm cases including private codec misuse.

## Pre-audit differential and integration checks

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

## Audit rerun

All 418 primary cases matched on native64 and wasm32. The three-arm suite passed 433 tests, including 15 private tests. All 26 named mutations were refused. The first artifact-only host exposes independent boundary errors in platform planning at vector 336 and in accepts at vector 417. The latter changes the error from an unknown host to a target mismatch. Lean approved 1,157 of 1,701 sites on each target, leaving 544 checked at run time.

The integration adapter now calls K for both tag methods, both string methods, the native OTA decision and both refusal constructors. It interns the spelling after each K call to preserve the static borrow. Four methods lose const qualification in the disposable test build. No shipping API changed. Eight API tests and 97 dependent tests passed. The [audit response](AUDIT-RESPONSE.md) gives mutation results and remaining wire and platform limits.

## One workload

Shop release candidate update with manifest, import and manual storage step. The audit rerun of `./check.sh bench` on Linux measured the first vector with the pinned Rust toolchain. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 5879526 2792 5782280 2840
k 8908394 2852 5708540 2836
rust 9659360 2852 9328634 2840
K/Rust median, min, max 0.966 0.641 0.983
```

The input has a single source file. Large file or cohort scans and filesystem interactions are unmeasured. The three pairs on a shared host describe this fixture only.

## Shared K rows

The shared build uses fixed-width public records on the new compiler and joins the shared sources because the parser and writer still use private state. The signed message matches the format in toolchain/src/release.rs. The toolchain caller supplies verification and key selection. The text store owns decoded bytes and never borrows the input. One u32 cell per byte trades space for straightforward indexing. Ordered maps shift rows on insertion, so reverse-sorted input costs quadratic work. Replacement at capacity does not allocate.

The new manifest oracle passes bytes directly to the Rust derived reader, including repeated field names. It exposed a need for source byte positions independent of decoded lengths. Diagnostic mode records those positions in the document. For numeric type errors, shared/decimal.lsrk adapts the integer conversion and shortest-digit routines from exact3/num/decimal.lsrk and digits.lsrk at 57ddbe47c. The private types are in shared/types.lsrk. The conversion omits special values and fast paths because JSON tokenization precedes it. The shared Debug table now comes from rustc 1.100.1. The check regenerates all transitions with oracle/escape.rs.
