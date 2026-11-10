# Real weight formats and the proved boundary

[observed] `validator-tile/Tile/Q4.lean` defines an 18-byte little-endian block:
a binary16 scale `d`, followed by 16 bytes. Elements 0–15 use the low nibbles,
elements 16–31 the high nibbles. A value is exactly
`float32(d) * float32(unsigned_nibble - 8)` for finite d. Negative scales and
subnormal scales are admitted. The unpacking and fp32 representability theorem
cover that block, not arbitrary GGUF or MLX loading. See
[Q4.lean](../../../validator-tile/Tile/Q4.lean) and
[SEMANTICS.md](../../../crates/laser-tile/SEMANTICS.md).

[observed] This is the pinned GGML **Q4_0** layout and value formula:
`ggml/src/ggml-common.h`'s `block_q4_0`, and
`ggml/src/ggml-quants.c:307`'s `dequantize_row_q4_0`, at b7999.
The loader copies row-major projection bytes unchanged and only concatenates
Q/K/V rows and gate/up rows. No quantization or scale recomputation occurs.
The bridge from GGUF tensor metadata/offsets to tile buffers remains trusted
Python I/O with exact-shape assertions; it has not acquired a Lean proof.

[observed] The actual downloaded GGUF is **mixed format**, despite its Q4_0
filename: 110 Q4_0 tensors, two Q4_1 tensors (down projections in layers 0/1),
34 F32 tensors (norms plus RoPE factors), and one Q6_K embedding tensor.
The output embedding is tied. [Inventory](results/gguf-inventory.json).
Layer 2 is the first layer with seven entirely-Q4_0 projection matrices.
Its shapes match the fixed tile graph exactly: hidden 2048, FFN 8192,
32 query / 8 KV heads, head dimension 64.

[observed] Q4_1 is 20 bytes per 32 elements: binary16 scale d, binary16
minimum m, and 16 packed bytes; its value is `d*q+m`, without centering.
Q6_K has its own 256-element blocks and hierarchical scales. Neither is
q4b32, and neither is in the existing Q4.lean theorem. Layers 0/1 run through
MLX during capture with exact affine Q4_1 repacking; only the selected embedding
rows are dequantized with the pinned GGUF reader. The tile runtime executes
layer 2, not these unsupported formats.

[observed] The published MLX conversion is **affine Q4, group size 64**:
U32 words packing eight consecutive nibbles, separate F16 scale and bias
arrays, with values `d*q+b`. Its config and tensor dimensions establish g64;
[header](results/mlx-tensor-header.json),
[pinned config](https://huggingface.co/mlx-community/Llama-3.2-1B-Instruct-4bit/blob/08231374eeacb049a0eade7922910865b8fce912/config.json).
It is not q4b32. A general independent bias is not representable by the
q4b32 requirement `b=-8*d`; splitting a g64 group into two g32 groups does
not remove that mismatch. Requantizing it to q4b32 generally changes weights.
That would need a declared conversion/quality error budget and token testing;
it cannot claim the incumbents use bit-identical dequantized weights.

[observed] To isolate compiler arithmetic from quantizer differences, the
**timed MLX arm here uses a lossless g32 repacking of GGUF layer 2**,
not the independently quantized, downloaded g64 safetensors. For each Q4_0
block, reorder the nibbles into four U32 words, set scale=d and bias=-8*d.
The added bias costs two bytes: MLX g32 is 20 rather than 18 bytes/block.
All selected scales and biases are finite and representable in binary16.
The mathematical dequantized values are unchanged; fp16 arithmetic/output
rounding and different reductions can still change inference results.

[observed] `format_check.py` exhaustively compares every one of the layer's
**60,817,408 weights** across the pinned GGUF CPU dequantizer, the q4b32
formula, and MLX dequantization with fp32 scales/biases. All values agree
exactly, including negative-scale blocks; maximum difference zero.
[Result](results/format-check.json). This establishes observed fp32 value
identity for these inputs. It does not make the loader or MLX implementation
part of the existing proof, or claim fp16 layer outputs are bit identical.

[inferred] A sixteen-layer implementation preserving this GGUF must add
specified/proved Q4_1 and Q6_K unpacking and checked lowerings, or explicitly
name trusted dequantization bindings. Converting them to q4b32 is a different
numerical model unless exact representability is established per block.
Supporting MLX's native g64 affine format likewise needs its own semantics
and a proof for scale/bias unpacking, layout, and rounding; the Q4_0 theorem
cannot be transferred by renaming a type. These format extensions are open.

[observed] The real model also changes non-weight constants: RoPE base 500000
with the GGUF's stored 32 frequency factors (Llama 3 scaling), rather than
synthetic base 10000. `load_layer.py` supplies the real precomputed trig table
and the GGML graph receives the same factors. Epsilon stays 1e-5.
No tolerance or envelope was changed to accommodate the model.

## Correction — 2026-11-09 Pacific, b1-tile-fix

[observed] Copying Q/K projection rows unchanged preserved their dequantized
values, but mismatched this harness's split-half RoPE. The b0 layer was not the
Llama function, and the original MLX captures of layers 0/1 were also wrong.
`load_layer2.py` now converts whole Q/K quantized rows from adjacent to split-half
order, with an exact inverse-byte assertion for every converted tensor. This
changes coordinate layout, without changing weight precision or values.
`ROPE.md` gives the dot-product equivalence and the external model-path check.

[observed] New fixtures use actual pinned llama.cpp fp32 hidden states and its
fp16-represented K/V prefix. Only K's coordinates are permuted. The corrected
MLX prefix is checked separately; its fp16 arithmetic is not treated as an exact
activation oracle. Layers 2–15 are entirely Q4_0 and all have distinct resident
weights in the rotating benchmark (`results/b1/inputs.json`). The existing
Q4_0 theorem remains the same; the loader has acquired no proof.

[observed] The corrected all-layer repack is checked exhaustively over
851,443,712 weights, after Q/K row conversion, with zero difference against
both the pinned upstream dequantizer and MLX fp32 dequantization
(`format_check2.py`, `results/b1/format-check.json`).
