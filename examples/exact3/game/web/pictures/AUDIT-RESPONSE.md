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
