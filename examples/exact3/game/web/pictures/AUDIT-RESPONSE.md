# Web Pictures audit response

The reviewer found no differing result and no surviving Pictures mutation. The existing coverage remains one complete 94-line file at rung 3. The reviewer could not repeat the dependent run on Linux because the offline registry lacked ab_glyph 0.2.32.

## Reproduction and host prerequisites

The driver uses wasm-ld from PATH or discovers the frontend bundled with rustc. A clean-cache run with the external linker removed from PATH passed the standalone Wasm test and all 26 three-arm cases. The command is `./check.sh k-only`. It requires no Exact3 tree. The independent Linux host was unavailable for this rerun. The full run still requires the pinned offline registry, including Easel’s dependencies.

## Checks

- `./check.sh` reproduced the committed vectors, passed the adapter catalogue harvest, compared release Wasm calls, rejected all 20 targeted mutations and passed the same 71 tests with Easel in each build.
- After the positive controls the driver replaces wp_start with a stop command in the disposable adapter. The catalogue test fails because input was never consumed. The driver requires an actual failing test and records its name under skip_k.
- The six-file sweep’s Pictures sample rejected all 40 changes. See oracle/kmutate-pictures.tsv.

K directs the session and serializes digests. The web dependency owns the catalogue parser and opaque session state. There is no Pictures decoder or serde implementation in the adapter.

This rerun used compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64.

## Second audit (VERIFIED WITH GAPS, 2026-12-15)

### Finding 2 — the bypass check guarded one location

The auditor replaced the digest serialisation at `oracle/adapter/lib.rs:58–61` (`wp_fits`, `wp_size`, `wp_write`) with Rust's little-endian bytes. The full check passed because `skip_k` disabled only `wp_start`.

The full check now runs `oracle/sites.py` after `skip_k`. It lists every K call in the installed adapter. That list must equal `oracle/sites.tsv`, which has 9 sites and 10 rows. A call rewritten in Rust drops out of the list and the check stops. Each row then routes that single occurrence through a generated wrapper that still calls K. The wrapper corrupts the result: `ret` flips one bit of the return value, and `out` inverts every bit of every slice K may write. The row's runner must then report a failing test. `oracle/hooks.py` makes the runner rebuild the dependent (`exact-game-easel`) and the catalogue harvest. It counts a site as refused when a test fails or when the adapter's harvested vectors differ from `oracle/vectors.lsrk`. The harvest only writes vectors, so serialised bytes can show up only as a vector difference.

The first poisoned run accepted two sites, so the harvest gained coverage:

- **`wp_seed`:** each `test_wp_wanted*` vector now checks `wp_seed(unchecked:, rebuild:)` against the seed that unmodified Rust leaves on the session after shelving.
- **`wp_live`:** a new `test_wp_upload*` vector per catalogue records the 32 bytes `upload` encodes in the selected form, and the adapter's harvest must reproduce them.

`test_wp_identity` and the per-catalogue `wp_arrived` lines now compare against the crate's own `export!` functions (`exported::pictures_facts`, `exported::arrived`), instead of a value the harvest computed itself.

All 10 poisoned rows now fail. See `k_sites` in `evidence.json`. Moving the serialisation of `lib.rs:58–61` back to Rust either removes the `wp_write` site (set mismatch) or keeps a call whose result is ignored, and poisoning that call is accepted. Both stop the check.

### Mutation sweep

`kmutate pictures.lsrk --root . --run 'python3 -B oracle/replay.py' --max 2000 --seed 1` seeded 106 faults, and 1 survived (`oracle/kmutate-pictures.tsv`). After the new vectors the survivor still passes (`oracle/kmutate-pictures-recheck.tsv`). It is equivalent and recorded in `mutation-survivors.tsv`: `op>=3` → `op>=2` on line 19, where `op==2` has already returned.

### Rerun on compiler update 6

After merging `origin/port/exact3` (335a4d45), the vendored `2d` and `asset` copies were refreshed to upstream. None is joined. The full check passed on `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`:

- 30/30 three-arm vectors;
- 20/20 targeted mutations refused;
- 71/71 tests with Easel in each build;
- `skip_k` failing `port_oracle::harvest`;
- 10/10 poisoned sites refused;
- the release Wasm shell calls.

The coverage row is unchanged: `src/lib.rs`, complete, rung 3.
