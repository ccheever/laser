# Heightfields audit response

## Finding 4 — saved topology

The earlier replay exercised the limit during construction. It missed the independent limit in hf_read. The new test_hf_saved_capacity builds one-row meshes with 65,536 and 65,537 cells directly. It writes every vertex and both triangles of every cell in the original winding. The first call must return a stride of 65,537. The second must reject the 65,538 by 2 vertices with a zero result, even though the triangle count is correct.

## Finding 5 — cluster windows

The new test_hf_window_capacity supplies two cluster IDs per cell and a query from 0 through 2 on X and 0 through 1 on Z. At 65,536 cells the call publishes six ordered IDs. At 65,537 cells it returns u32::MAX and leaves all eight destination words intact.

The new entries in oracle/mutations.json independently remove each guard and replace each strict comparison with an inclusive one. The large buffers are local to the native three-arm replay. The production Wasm code continues to receive borrowed buffers.

## Other checks

- The reviewer’s equivalent change hf_m2 is documented in mutation-survivors.tsv. The fresh kmutate sample rejected 40 of 40 changes.
- The scratch adapter bypass replaces hf_read with zero. The driver requires the unmodified library tests to fail after a passing integration run. See skip_k in evidence.json.
- The original three rows retain rung 3. Physics owns sealing and the visitor. K validates typed grid data. The adapter has no text decoder or serde implementation.

The full command is `./check.sh`. The standalone command is `./check.sh k-only`. Both use the active toolchain and can discover its bundled wasm-ld. The reviewer previously confirmed the native Linux integration with Lantern Isle. This revision was run with compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64.

## Second audit (VERIFIED WITH GAPS, 2026-12-15)

### Finding 2 — the bypass check guarded one location

The auditor replaced the `hf_window` call at `oracle/adapter/field.rs:88–106` with the original partition points and visits. The full check passed because `skip_k` disabled only `hf_read`.

The full check now runs `oracle/sites.py` after `skip_k`. It lists every K call in the installed adapter. That list must equal `oracle/sites.tsv` (6 sites, 9 rows). A call rewritten in Rust drops out of the list and the check stops. Each row then routes that single occurrence through a generated wrapper that still calls K. The wrapper corrupts the result: `ret` flips one bit of the return value, and `out` inverts every bit of every slice K may write. The crate's tests and Lantern Isle's must then fail. All 9 rows fail. For example:

- poisoning `hf_window`'s return fails the missing-cells and largest-grid tests;
- poisoning its visit list fails `seeded_rewriting_a_rock_is_visible_in_the_idle_work_bound`.

See `k_sites` in `evidence.json`.

### Mutation sweep and new vectors

`kmutate field.lsrk --root . --run 'python3 -B oracle/replay.py' --max 2000 --seed 1` seeded 412 faults, and 26 survived (`oracle/kmutate-field.tsv`). The new vectors refuse most of them:

- **`oracle/harvest.rs`** now builds five shapes from `TriMesh3D::heightfield`: a single cell, a flat single cell, a column, a row and a 2×2 square. For each shape it records:
  - `hf_read`'s stride, and the refusals of one or two extra floats;
  - `hf_axes`' kind and every axis bit;
  - every window over five X and four Z positions per axis, including positions before, inside and beyond the grid. Each window is checked with full, exact and one-short destinations against `Grid::clusters` from unmodified Rust, with untouched destination words checked.
- **`oracle/boundaries.lsrk`** adds a stride-1 column refusal to `hf_read` and a one-row Z window to `test_hf_index_loans`.

Rechecking every survivor against the new vectors (`oracle/kmutate-field-recheck.tsv`) refused 27 of 34 mutant programs. The 7 survivors are equivalent and recorded in `mutation-survivors.tsv` with their reasons (lines 24, 38, 83, 85, 102, 123 and the reviewer's hf_m2 at 130).

### Rerun on compiler update 6

The full check passed on `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` after merging `origin/port/exact3`:

- 48/48 three-arm vectors;
- 34/34 targeted mutations refused;
- 13/13 tests with Lantern Isle in each build;
- `skip_k` failing two library tests;
- 9/9 poisoned sites refused.

The three coverage rows are unchanged at rung 3.
