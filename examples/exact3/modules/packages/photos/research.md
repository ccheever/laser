# Photos port study

## State, evidence and misses

The URI grammar accepts only the allowed authorities, literal segments and decimal IDs. Seed 101 varies IDs alongside the literals in tests.rs. MIME comparison trims Unicode whitespace, folds ASCII and applies picker policy before size checks. The staged-file sequence is reserved after directory creation. A failed write still consumes a name and cancels the originating load. Only success raises the published attachment count. Results compare actual staged directory and file names. The original tests cover file contents, cancellation and isolation between hosts.

K controls the sorted load set, grant FIFO, selection budget, result count and staging commands. Rust executes I/O and Door calls, retains PathBuf and PickedAttachment values for borrowed methods and executes the removal requests issued by ph_cleanup. The first mutation sweep accepted a missing OutOfBeta projection. A short-buffer case now checks that code and the ASCII Z boundary. The Kotlin and Swift source checks exercise their own text fixtures. The nested macOS typecheck did not run on Linux.

## Reproduction results

ph_call decides whether to admit, queue, resume, deliver or fail a request. ph_cleanup issues cancellations and removal requests by slot. The binding holds PathBuf and PickedAttachment values while K owns the indices. A one-item test checks a zero count raised to one, publication on write completion and refusal at the limit. The Swift source assertions run on Linux. The additional iOS simulator typecheck under cfg(macos) requires xcrun.

Rust still implements generic serde for MediaKind, PickPolicy, PickedAttachment. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

P1 now exercises the bracket just above ASCII Z, alongside accepted uppercase spellings. P2 and P4 retain their earlier replay coverage. K trims MIME over multiple loans using 64-bit offsets and folds unsupported text in pieces. K compacts each decimal URI run across chunks before applying the MediaStore grammar. Tests cover Unicode whitespace, a long unsupported MIME string, a 262,216-byte URI, a bad suffix, a long asset ID and an offset above 2³².

The native library verified with 563 Lean-approved sites and 277 residual checks. The 113 Rust-derived vectors and 30 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 55 named faults failed their selected cases.

The retained seed-1 discovery runs for this package comprise 285 faults. The checks refused 265 edits. Of the 20 survivors, 8 are equivalent and 12 have regression cases. See oracle/mutation-pins.tsv and oracle/*/mutation-pins.tsv for the exact discovery inputs. The driver checks those digests before the Rust comparison. It reuses unchanged sweeps and includes the shared escape table sweep only in Media. Each additional file has a separate discovery corpus. Regression cases in K or in the comparison follow discovery. A build failure can refuse a discovery mutation. The separate named gate requires an actual failed test for each edit.

PhUri carries decimal runs across arbitrary byte boundaries. K controls load-table capacity, stores ID bytes and kinds in insertion order and emits the complete selection. Successful 64-item arrays, full 256-byte IDs and every Unicode scalar in a DoorError are compared against Rust. Additional comparison counts were assets 1,112,064.

Seed 16742451095059 generated 1,000,000 typed reducer comparisons and 1,000,000 wire probes. K refused all 994,940 invalid probes without publishing output. The other probes were valid JSON. The same loop exercises load, mime, uri. The corpus includes Unicode, escape characters, controls, malformed UTF-8, truncation, nested values, unknown operations and policy boundaries.

The original and adapter runs matched 8 package tests by name. The native-only and all-K controls each failed the unmodified tests. All 19 individual wrong answers failed an original test after a successful K return. The original crate and adapter also agreed on the 131,080-byte text probe. All 14 required native entries ran in the passing package suite. With K enabled the registry passed 41 and ignored 23. The successful package and registry runs called 19 distinct K entries directly. See evidence.json for per-run counts. Functions outside the static graph from those entries have rung 2 evidence (ph_trim_part). A static path to a function does not prove that every branch ran.

After discovery the named gate added 2 tests in oracle/regressions.lsrk. They are included in the replay count and separately hashed in evidence.json. The first checks UTF-8 success and failure. The second uses a buffer of exactly 55 bytes and its neighbors. Both mutations now fail the named gate.

## Dependencies and friction

Base snapshot 007 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The driver links the order file followed by units/*.lsrk and their shared imports. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media share typed rows across targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is 600,000 MediaStore classifications, comprising two valid paths and one invalid path per iteration. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 26,935,249 ns in optimized Rust and 4,360,042 ns in optimized K (0.16× Rust). Median process peak RSS was 2,332 and 2,328 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
