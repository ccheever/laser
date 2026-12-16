# Audit response for game/native/pictures

## F2 · What the picture tests actually ran

The former two isolated path tests never called K. The default check now builds only the dependency-free Rust library with Cargo, then uses the same portable rustc harness on both supported systems. It has no Metal branch and needs no graphics dev-dependencies. This run was on macOS. No Linux rerun is claimed.

oracle/portable.py verifies that the four test bodies in its generated both.rs equal the pinned originals. It keeps the scratch guard, pixel comparison loop, error formatting and failure aggregation. The two default tests now use gnp_directory and compare every resulting path to the Rust original. Empty, one- and two-digit process boundaries, u32::MAX, exact capacity and one byte short are covered in oracle/directory.lsrk. The two ignored test bodies also run explicitly with synthetic pairs of 8×2 RGBA frames for each name and tick. K supplies the differences. Discarding K's name or suppressing its mismatches makes the corresponding Rust run fail.

The four passes are portable test bodies, separate from unmodified integration suites. Device setup and frame acquisition are replaced in that harness. Neither the native versus wgpu rendering nor the eight ignored headless Vulkan cases ran. The check inventories those cases from both window_loss source files and fails if a new nonignored case is missed. The trace, law, attachment and renewal probes compare original methods with controlled inputs. They cannot establish real driver behavior. All three test rows remain partial at rung 2.

## F3 · Mutation inputs and totals

The previous seven mutations.tsv files contained 89 trials. Separate trace.tsv, window.tsv and registry.tsv contained eight each. The previous 113 included those 24. The current check verifies the digest of oracle/mutation-inputs.json, compiler and Rust pins, K files, vendored sources, vectors, harnesses and result tables. It checks the recorded source lines and recomputes the counts. The sweep section of evidence.json identifies every counted table. Historical initial.tsv is excluded. The same-pin samples are retained for unchanged implementations and vectors. Changes to adapter controls outside the mutation stage are covered by the current manifest.

| Table | Refused | Tried |
|---|---:|---:|
| oracle/directory.tsv | 8 | 8 |
| oracle/mutations.tsv | 7 | 8 |
| oracle/trace.tsv | 8 | 8 |
| oracle/window.tsv | 8 | 8 |

## F5 · Execution counts

55 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (22 vectors and 3 trace and 26 window and 4 directory). Lean approved 42 of 93 sites, leaving 51 residual checks. The check rejected 7 directed Wasm edits. The Wasm run here used Node. The reviewer could rerun the three native modes only.

| Rust suite | Group | Passed |
|---|---|---:|
| portable/both.rs default | portable | 2 |
| portable/both.rs synthetic readbacks | portable | 2 |
