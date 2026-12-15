# GPU manifest study

[observed] The first predicate from tests.rs passed in three arms and
matched all 169 valid device tag pairs. Changing tag 11 to 12 returned
false in all three arms. The K version uses two scalars with no heap.
The device tag subset in device.lsrk is local pending consolidation.
The code uses the record and mutation patterns from directory and telemetry.

[inferred] Benchmark the complete file round trip on the two-entry Metal
fixture. Alternate optimized K and Rust batches after warm-up, compare
all bytes, record elapsed ns and peak resident KiB in separate processes.
Use repeated Rust batches for noise. Keep shipping Rust in place.

[observed] SHA-256 on lengths 0 through 259 matched optimized Rust.
The four MD5 compression vectors passed. The first FIPS run returned
`FAIL test_gm_fips_vectors: pilot=Err("Trap(FuelExhausted)") arm1=\`test_gm_fips_vectors 0 1\` arm2=\`test_gm_fips_vectors 0 1\``.
The CLI hardcodes 5 million units. A separate public K entry keeps the
million-byte test intact. oracle/pilot.sh runs the same interpreter with
2 billion units. Its first harness compared Bool(true) with Int(1),
then passed after checking the boolean type. No compiler edits.

[observed] After the lane rule change, oracle/record.sh linked the
pinned Rust library in a separate executable. A scratch test harness
forwards the unchanged test functions to it, preserving test names in
the binary stream. Three private probes use source extracted from the
same pin (MD5, Metal library functions and the Metal digest). The initial
capture had 1,640 calls from 23 tests and extra cases across 30 operations.
The GPU workspace needed a single locked Cargo fetch for missing dependencies.

[observed] The 1,640-vector native and Wasm passes matched. The first
195 vector groups and one misuse test passed under laser test. Adding
123 compression checkpoints from the reference brought this to 319,
including every byte of the long FIPS input. The final segment pads
the full stream. A separate full-size comparison guards the seams.
K owns the checked packed representation. The adapter uses the original
field declarations as trusted value transport. Structural and semantic
file checks run inside K before any returned bytes are unpacked.

[observed] The first 54 source edits all built with Lean and failed
the vector comparison. They include off-by-one limits, changed tags,
changed framing, omitted refusals, swapped stage logic and
incorrect ordering, hashing and callback behavior. Scratch overlays
replacing the Rust bodies passed the 23 crate tests and 16 bake tests.

[observed] Compiler update dc92ac9b arrived during the first combined
run. Discard that run for pin accounting. The import extension covers
plain integer declarations. We already declare each record once.
gm_entry and gm_record both take an editable cursor and return a
record across source files. This still needs a fixed-order join.

[observed] The update also brought in the first base snapshot and
gpu/device's shader declarations. base_validate, base_scalar and
base_compare replaced local UTF-8 and comparison loops. The device
entry type replaced a local record. Its end offset was redundant with
the cursor. The local subset still reads packed layout and reflection
fields. The Metal diagnostic formatter uses a local range table for
Rust Debug Unicode escapes, reproduced with oracle/printable.rs. SHA-256
and MD5 are local K implementations of the reference algorithms.

[observed] The first evidence collector failed on
`assert len(src.read_text().splitlines())==int(row['rust_lines'])`.
The inventory counts the final empty line in all 13 files. Splitting on
the newline byte reproduces 2,632 lines, including 1,818 in the nine
source rows and 814 in four test rows. The two DXIL tests stay in the
source row. The CLI also rejected an exploratory Wasm build with
`wasm32 builds produce a Wasm module, not native artifacts`.
Debian clang expected wasm-ld-21. The scoped symlink uses the installed
rust-lld driver, and the exported symbol is laser_gm_call.
