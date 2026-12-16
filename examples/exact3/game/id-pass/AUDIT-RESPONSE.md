# ID pass audit response

## 1. Overflow of positive clip w

The new Rust case in `oracle/vectors.rs` uses the reviewer's 8×8 scene and ID 7. It asserts 20 visible pixels, then records the whole ID image digest. The uncorrected K replay exited 1 with `vector failure: 6`. The fixture was committed before the fix. `IdpScreen.valid` now distinguishes a rejected vertex from a valid reciprocal of zero. Nonpositive w and nonfinite screen components remain invalid. The replay checks the old zero-reciprocal rejection as an explicit mutation.

## 2. Headless GPU test

Only `wgpu_end_to_end_rgba8_id_readback_roundtrip` can be absent from the K trace. For that case the harness runs a separate device creation probe. A working device without a trace fails the check. An unavailable device goes into `integration.not_run` by name and is excluded from the observed count. All other missing cases fail. The CPU frame control runs even without a GPU. The official run here used macOS arm64 and observed all eight original tests. The second device test, `seeded_invalid_geometry_refused_and_gpu_frame_validates_cleanly`, still needs all CPU validation and frame calls even when it cannot do GPU readback. In a separate scratch workspace I forced device creation to return an error, without editing either test. The harness observed seven cases, recorded the GPU-only case and the second test’s readback section separately, and required the remaining 111 test and entry pairs. Suppressing a CPU case’s trace then failed with that case named. A physical Linux headless run remains unverified.

## 3. Quadratic ID and coverage scans

The sparse radix index in `table.lsrk` follows the high, middle and low bytes of the validated 24-bit ID. Its zero-filled pages are allocated on demand at K's request. Slot zero is represented by leaf value one. No pixel or target draw walks the registration list. A scan updates the slot's six-word bin directly. At the end of all rectangles, `idp_order` compacts bins, heap-sorts by owner, merges counts and exclusive bounds, then optionally heap-sorts by descending count with owner ties. For fixed-size keys the cost for P pixels and N records is O(P + N log N).

`audit_sparse_index` and `audit_merged_bins` exercise page boundaries, absent IDs, duplicate owners, sparse bins and tied counts. `oracle/generated.rs` compares every returned owner and count with Rust on 256×256 images from one to 4,096 IDs, including 1,000 distinct IDs and a second case with 37 owners. See `research.md` for the measured times.

## 4. Packed buffer length

`audit_packed_length` checks seven, eight and nine bytes for a packed eight-byte image and the allowed strided excess. Dropping the upper-bound check is a committed mutation. Additional cases cover projection area, report completion, inactive bins, final producer capacity, rejected name writes and strict owner prefixes. All sampled survivors are explained in `mutation-survivors.tsv`.

## 5. Skipped module and ignored result

The adapter restores the pinned source before patching and records the required entries of each named case. A separate CPU test compares the complete readback frame with bytes from the Rust oracle. The existing ID roundtrip test and the CPU frame control must first pass while calling the intended entry. Then a one-bit error in `idp_encode_id` and a one-byte length error in `idp_build_id_readback_frame` must each fail their own test. The controls run after the original suites and are excluded from their counts.

Separate scratch runs omitted the GPU frame patch and discarded the K encoding result while returning the original Rust answer. Both exited 1 at the intended controls.

The generated check also compares a million ID encodes, a million pixel decodes and a million frame constructions. `coverage.csv` retains partial rows where Rust owns typed storage and size limits or invokes Device encoding and decoding.

## Final review on compiler update 4

### F1. Device-independent coverage

The original tests and the independent device probe are unchanged. Two extra Rust tests reuse the exact fixture setup and final assertions from the device cases on every host. Only the device boundary changes. One applies the frame's texture write to cleared RGBA memory. The second rasterizes the same geometry on the CPU. The unmodified Rust crate runs each fixture first. Its encoded frame and every readback byte must then match the K-backed execution. Each replay requires all entries in the original case's GPU-host trace contract. The check reports these as CPU replays, separately from physical device availability.

### F2. Discarded decode result

The original encoding, picking and coverage case must pass normally and fail when the binding flips one bit returned by `idp_decode_id`. R1 discards that result and therefore fails the control. The existing per-test contract rejects R2, which skips the call entirely.

### F3, I1 and I8. Exact limits and lengths

For a two-by-two mask the vector stage checks three, four and five bytes and retains the empty case. A row of eight bytes is checked with limits seven, eight and nine. Both review mutations are now required failures. A million generated masks exercise exact lengths, both sides of the limit and zero dimensions. The check compares the public Rust validation result and exact error text. A separate clamp test covers negative infinity, NaN, the first texel boundary and the upper endpoint.

### F7. Unobserved exports

The added ABI checks exercise registration failures, sparse lookup, owner predicates, unpacking, viewport decisions and uniform and byte packing. The check rejects any local export absent from original and supplementary traces. The supplemental test count remains separate.

The readback adapter now lends bounded spans of a large image. K computes the clipped span, 64-bit pixel offset and global coverage bounds. The checks use a padded image that crosses a 1 MiB loan boundary and synthetic positions beyond the 32-bit offset range. Large meshes, device wires, key storage and report lists still have the limits named in the partial rows.

## Independent audit, round 2

### F2. Embedded payload length

`audit_embedded_payload` calls `idp_build_id_readback_frame` directly. A 35-byte input with a three-byte payload must produce 173 bytes and preserve the three payload bytes. Flipping any one of the eight length bytes or declaring four bytes must return zero. Deleting the check (I-N2) fails comparison 168. The suite also tests I-N3 and I-N4 by reading all eleven returned handles across u32 wrap. Shortening the loop fails comparison 169. Checked addition fails one case under the three-arm runner. The public adapter does not use that extra handle array.

### Device availability and round 1 finding 5

Separate copies of both device tests replace only the device constructor with an error. The harness checks that the readback case stops before any K calls and that the geometry case still reaches every CPU validation and frame construction entry. It tests the availability diagnostic in both directions. These simulated failures are separate from the unchanged hardware tests and the independent probe on a host without a device. The CPU replays still compare full frame bytes and readback bytes to stock Rust. The negative controls include the readback envelope and decoded ID. On this host the unmodified tests reached both GPU paths. The simulated failures left 13 required geometry calls and no calls from the GPU-only case.

### Return paths

The harness checks the generated consumers against the reviewed sources in `oracle/adapter/consumers.json`. The source checks rejected both restoring the stock body and retaining the K call before returning the stock body in 19 changed methods with matching Rust names and occurrence counts. These variants stop before Rust typechecking. Extra helpers and methods with changed multiplicity have no individual stock substitution. The complete generated modules are still checked.

In a fresh test process for each of 62 local bindings reached by the original and supplemental test binaries, the wrapper calls K, traces success and replaces the returned value with an error. Each run must fail the selected test with that error. The separate value controls alter successful results and check specific Rust assertions. The evidence lists these three checks separately.
