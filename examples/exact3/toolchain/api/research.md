# Port study

Baseline plan before measurement. Compare repeated complete calls including JSON input and output on the same fixtures, alternating order with warmup. Keep paired elapsed times and process memory. Use the paired median ratio and range as descriptive evidence only. Shipping Rust remains in place.

K owns a flat JSON tree (json.lsrk, writer.lsrk, shared locally across this lane) and wire normalization (schema.lsrk). There is no numbered base snapshot of the JSON store in the merged tree. Oracle inputs include all eight Rust tests. The first run failed on the empty privacy XML with returned size 402 versus expected 376 including the status byte. The Rust multiline string strips leading spaces, and a scratch abbreviation had corrupted DOCTYPE. The corrected writer matched all 286 native and Wasm cases, then 287 three-arm cases including private codec misuse.
