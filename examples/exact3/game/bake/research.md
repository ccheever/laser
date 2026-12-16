The Rust module under test is the oracle for target errors, metadata, declaration outcomes and hashes. Additional set vectors use BTreeSet as the reference. K uses gpu/device schema constants, gpu/manifest byte and SHA operations and base snapshot 007 text verbatim. It indexes source texts in insertion order, replaces handle bindings and finds missing shader and layout rows with linear scans. These scans trade speed for simple ownership and can take quadratic time.

The unmodified Rust and adapter runs include the gpu-census dependent. Both stop four Vulkan cases at validator discovery. Keep the failing results in evidence.json. The partial gpu/bake port still uses Rust Naga for shader parsing, validation and target code generation. The adapter retains reflection, table construction, frame production, backend and manifest decoding, parts of layout tracking, temporary storage and most error formatting. No Apple backend ran. The hex benchmark measures one million small owned encodings on each side.

The K capture controller preserves the order of multiple probes within a frame. Private tests check terminal errors, empty requests and the first missing key. The Rust harness runs write_bundle, write_meta and write_none_meta on scratch paths, including create, write and rename failures. The same harness runs under the adapter. The shared render-core/keys codec and game/data helpers are vendored unchanged. A generated case compares numeric word ordering, Unicode names and every truncation of one key table. Host-side allocations for flattened tables and layouts are a cost left out of the benchmark.

## Measurements

One million lowercase encodings of 32-byte digests. The table gives medians of seven alternating optimized pairs with matching checksums. See baseline.json for raw samples. Linux process peak RSS includes startup and can reflect the parent high-water mark. It does not isolate heap allocation.

| Arm | Wall time in ms | Peak RSS in KiB |
|---|---:|---:|
| Rust | 2235.245 | 19048 |
| K | 234.830 | 19048 |

## Fault injection

The full check runs the fixed edits in oracle/mutations.json. The separate kmutate runs in oracle/sweeps.tsv sampled each implementation file. No sample timed out. For a changed implementation or test, use `kmutate FILE.lsrk --root . --fast "python3 oracle/sweep.py FILE.lsrk" --run 'CARGO_TARGET_DIR=$(mktemp -d "$CARGO_TARGET_DIR/replay.XXXXXX") ./check.sh replay' --max 40 --jobs 2`. The sweep selects tests that reach that file and retains their transitive calls.

| Source | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| capture.lsrk | 40 | 40 | 0 |
| catalog.lsrk | 40 | 38 | 2 |
| chunks.lsrk | 21 | 21 | 0 |
| growth.lsrk | 10 | 9 | 1 |
| pipeline.lsrk | 40 | 40 | 0 |
| report.lsrk | 40 | 40 | 0 |
| storage.lsrk | 40 | 40 | 0 |
| verify.lsrk | 40 | 40 | 0 |

## Capture storage

The two GbStore instances use the same insertion code. K locates duplicates, asks for reflection on a source miss, requests additional storage, copies bytes and keys and publishes each row. Grouping by module preserves the first appearance of each distinct layout, including an empty compute layout. Rust supplies initialized loans, projects vertex fields without padding and reconstructs the public output only after finalization. A missing trailer and an out-of-range record are checked independently. The repeated lookup is linear and a large catalog can still take quadratic time.

The unmodified accumulator agreed on 1024 generated insertions. The native oracle also ran a million name parses and a million EXGSKEY1 framing comparisons. The latter covers truncation, invalid UTF-8, numeric order and impossible lengths. An instrumented native build records successful K returns in the candidate run, separately from the oracle. The check requires the catalog calls to have occurred. There is still no validator here. The four stock and candidate failures are preserved in evidence.json.

## Independent audit rerun

Linux with Laser `3214567e49a7c269f30b969994aa3e2fde1541a2` passed 44 K tests per arm including wasm32. Lean approved 566 sites and retained 250. The full check refused 8 fixed edits. [The audit response](AUDIT-RESPONSE.md) describes the additional comparisons and the work that remains. The paired measurements above are the earlier baseline.

A successful ABI call alone missed a discarded result in the Android review. The harness therefore checks installed function bodies and compares behavior separately. A restored body may reference storage that K has replaced. For that case the harness compiles an immediate stop in the method and reports the distinction in evidence.json.
