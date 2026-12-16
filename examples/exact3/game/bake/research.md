The Rust module under test is the oracle for target errors, metadata, declaration outcomes and hashes. Additional set vectors use BTreeSet as the reference. K uses gpu/device schema constants, gpu/manifest byte and SHA operations and base snapshot 007 text verbatim. It indexes source texts in insertion order, replaces handle bindings and finds missing shader and layout rows with linear scans. These scans trade speed for simple ownership and can take quadratic time.

The unmodified Rust and adapter runs include the gpu-census dependent. Both stop four Vulkan cases at validator discovery. Keep the failing results in evidence.json. There is no K gpu/bake backend in this checkout. The adapter retains reflection, table construction, frame production, backend and manifest decoding, parts of layout tracking, temporary storage and most error formatting. No Apple backend ran. The hex benchmark measures one million small owned encodings on each side.

The K capture controller preserves the order of multiple probes within a frame. Private tests check terminal errors, empty requests and the first missing key. The Rust harness runs write_bundle, write_meta and write_none_meta on scratch paths, including create, write and rename failures. The same harness runs under the adapter. The shared render-core/keys codec and game/data helpers from math/vendor/game-data are vendored unchanged. A generated case compares numeric word ordering, Unicode names and every truncation of one key table. Host-side allocations for flattened tables and layouts are a cost left out of the benchmark.

## Measurements

One million lowercase encodings of 32-byte digests. The table gives medians of seven alternating optimized pairs with matching checksums. See baseline.json for raw samples. Linux process peak RSS includes startup and can reflect the parent high-water mark. It does not isolate heap allocation.

| Arm | Wall time in ms | Peak RSS in KiB |
|---|---:|---:|
| Rust | 2235.245 | 19048 |
| K | 234.830 | 19048 |

## Fault injection

The full check runs the fixed edits in oracle/mutations.json. The separate kmutate runs in oracle/sweeps.tsv sampled each implementation file. No sample timed out. Use `kmutate FILE.lsrk --root . --run "python3 oracle/sweep.py FILE.lsrk"` to replay the relevant tests for one file. The sweep selects tests that reach that file and retains their transitive calls.

| Source | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| storage.lsrk | 40 | 40 | 0 |
| pipeline.lsrk | 40 | 40 | 0 |
| report.lsrk | 40 | 40 | 0 |
| capture.lsrk | 40 | 40 | 0 |
| verify.lsrk | 40 | 40 | 0 |
The original mutation observations used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2.
