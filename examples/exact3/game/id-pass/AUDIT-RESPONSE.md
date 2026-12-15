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
