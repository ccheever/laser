# Field producer

The 80 word row keeps unmodified float payloads as u32 and reserves two words for integer count and seed. The first replay caught the sign bit of a clamped negative zero in both lighting cases. The original encoding used positive zero, so fl_floor selects the low value on equality. Negative zero in the normalized directions is retained. Other cases exercise a NaN clamp, large random seeds, road and extent guards, stationary deadlines, duplicate owners, replacement and skipped views. The GPU test and Storm compare actual rendering and registration through the native adapter. Wasm checks admission and the assembled shader prefix. All three replay arms compare the full FNV-1a digest of each cascade variant with Rust. The embedded WGSL is an immutable K byte constant.

Foliage consumes the original math normalization chain and base snapshot 004 UTF-8 validation. Joining all math functions also brought unrelated lerp certification failures. The join names complete declarations without changing vendor sources or shared types. Native record imports cannot carry GMV3. Imported core, render and device snapshots lack a complete renderer. K now uses the terrain port’s TrRoad, tr_validate, tr_pack and TR_ROAD shader bytes. The local fl_road converts the field words into the shared road record. fl_register and fl_draw describe registrar and pass commands. The 3D dependency supplies cloud uniforms, cloud WGSL and shadow receiver WGSL. The Rust adapter maps public fields, opaque owner and payload handles, pipeline descriptors and diagnostics. K chooses every registration and publication and stores presence, motion, seed and payload lifetime in a five-word loan. It issues retirement first, keeps the payload for reuse and rejects a second owner before changing state.

Each bench pair validates one default field at all 160,000 admitted counts. Conversion to a full row at the Rust boundary costs extra work. This does not measure GPU performance. Keep the production Rust path.

## Recorded checks

The archived source at `93248e5dd` passed 38 three-arm tests both with the committed vectors alone and after a byte comparison with a fresh Rust harvest. The replay caught 51 targeted mutations. Lean approved 94 sites and left 48 residual. The original and adapted builds passed the same 7 Rust tests including exact-game-storm. The driver compares test names as well as counts and refreshes the library timestamp after restoring the workspace to prevent reuse of a harvest binary.

The normal shader configuration ran against the renderer. Node checks Wasm cascade admission and the embedded shader prefix. The three-arm tests include short output loans, unchanged producer state after refused updates, and unsupported pass and sampling requests.

Across seven alternating release pairs, Rust took a median 662,000 ns and K through the adapter took 1,650,084 ns. Median peak RSS was 1,998,848 bytes for Rust and 2,031,616 bytes for K. Every paired digest matched. See bench.json for individual measurements.

## Compiler update 2 and mutation audit

Tests now challenge the private direction helper at, beyond and just inside both slice limits. A row with dirty padding verifies that no stale bytes enter the payload. Each of the four shader inputs also has its own invalid UTF-8 check. In the final samples the field suite refused 38 faults, the producer 40 and the shader 40. The two surviving comparisons of a start offset against a length both return false at equality via the next check for three available words. See mutation-survivors.tsv.

The replay now checks conflicting failures in field validation, clamp neighbors and adjacent motion thresholds. The adapter checks cloud, shadow and combined shader lengths before allocation. The renderer ran the ordinary shader path. Baked shaders remain untested.

The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` on macOS arm64. Linux x86-64 remains unverified. The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full check in evidence.json.
