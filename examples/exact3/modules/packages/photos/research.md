# Photos port study

## State, evidence and misses

The URI grammar accepts only the allowed authorities, literal segments and decimal IDs. Seed 101 varies IDs alongside the literals in tests.rs. MIME comparison trims Unicode whitespace, folds ASCII and applies picker policy before size checks. The staged-file sequence is reserved after directory creation. A failed write still consumes a name and cancels the originating load. Only success raises the published attachment count. Results compare actual staged directory and file names. The original tests cover file contents, cancellation and isolation between hosts.

K controls the sorted load set, grant FIFO, selection budget, result count and staging commands. Rust executes I/O and Door calls, retains PathBuf and PickedAttachment values for borrowed methods and runs the final file removal loop. The first mutation sweep accepted a missing OutOfBeta projection. A short-buffer case now checks that code and the ASCII Z boundary. The Kotlin and Swift source checks exercise their own text fixtures. The nested macOS typecheck did not run on Linux.

## Reproduction results

The library verified with 386 Lean-approved sites and 197 residual checks. Each of 113 Rust-derived cases and 6 private checks passed in native O3, native ASan/UBSan, Pilot and a Node wasm32 instance. The checked-in targeted mutations caused 15 failed test runs as expected. The supplemental kmutate sweep sampled four faults per local implementation file with seed 1. It refused 23 of 24 on the wasm32 replay. The only equivalent fault toggles upper-case digits while formatting base ten. See `mutation-survivors.tsv`. That sweep counts a build failure as refusal. The named mutation gate requires a test failure.

The package passed 8 cases with matching names on the original and adapter builds. The registry passed 41 and ignored 23 with this package substituted. This is one package per disposable workspace. Native callback traces are exercised by the real tests. The portable vectors cover deterministic operations. Coverage of real platform interactions is limited to those reached by the original tests. The samples do not exhaust the mutation space.

## Dependencies and friction

The build uses unchanged Base snapshot 004 text, radix and pull helpers and the shared Schema wire writer. Package `wire.lsrk` specializes compact JSON field traversal and reply emission for the typed boundary. The host converts the Rust public types and provides normalized JSON. K validates the documents and decides state and effects. Door and Doubles snapshots are vendored for the interface. The integration harness uses the real Rust Door and L1Reducer traits. See `order` for exactly which files enter the binary. There is no build-time extraction of Rust declarations.

The compiler's native record import only supports plain fixed-width fields. It does not express a borrowed Rust object graph or an imported callback trait. A fixed source order avoids separate native and wasm implementations. Scratch files need C-safe names. A per-run wasm linker alias compensates for clang requesting a versioned linker name. Short outputs are unpublished scratch and the caller may grow the loan and retry. Native ownership remains partial. The adapters and harness are excluded from the ported line totals.

## Baseline

The workload is 600,000 MediaStore classifications, comprising two valid paths and one invalid path per iteration. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 81,790,671 ns in optimized Rust and 11,632,672 ns in optimized K (0.14× Rust). Median process peak RSS was 2,316 and 2,332 KiB respectively. The checksums agreed. The raw pairs are in `oracle/baseline.json`. Shared-host load, startup, allocation and boundary costs limit comparisons. Peak RSS includes the entire process. These figures do not estimate independent kernel allocation or application throughput.
