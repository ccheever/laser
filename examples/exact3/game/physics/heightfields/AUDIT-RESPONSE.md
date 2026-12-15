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
