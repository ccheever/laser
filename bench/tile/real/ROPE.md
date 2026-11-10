# Correct GGUF RoPE — 2026-11-09 Pacific

[observed] The pinned converter's `LlamaModel.undo_permute=True` and
`LlamaModel.permute` turn HF split-half Q/K rows into adjacent-pair rows
(`_src/b0/llama.cpp/convert_hf_to_gguf.py:2502,2568,2608`). Its real model
selects `LLAMA_ROPE_TYPE_NORM` (`src/llama-model.cpp`) and rotates adjacent
coordinates (`src/models/llama.cpp:68–80`). The b0 bench used those rows
unchanged with split-half RoPE, including its captures of layers 0 and 1.
Agreement between its arms therefore did not establish Llama agreement.

[observed] `load_layer2.py:split_rows` converts Q and K **whole quantized
rows** back to split-half order, independently within each 64-coordinate
head: destination rows `[0..31,32..63]` are source rows
`[0,2,...,62,1,3,...,63]`. It asserts the inverse recovers every byte.
Scales and packed nibbles move together; there is no dequantization or
requantization in this conversion. V, O, gate, up, down, and gains do not move.

[inferred] For this permutation P, `P R_adjacent = R_split P`. Applying P
to both Q and K preserves their dot product. Attention's V-weighted output
therefore retains its original coordinates; O needs no column permutation.
The real model's captured rotated K is converted by the same P before fp16
cache storage. V is unchanged. Both references and all three bench arms
then use split-half coordinates consistently.

[observed] This choice matches the tile runtime's existing RoPE collective,
the ordered Rust/C++ references, and the pinned joined MLX/GGML bench graphs.
`build2.py` preserves `GGML_ROPE_TYPE_NEOX` intentionally. No crate, generated
kernel, check, tolerance, or envelope is changed. Base 500000, the stored
Llama 3 frequency factors, epsilon 1e-5 and position 1023 are retained.

[observed] `capture2.py` builds `model_capture.cpp` against the pinned
llama.cpp library. It calls `llama_model_load_from_file`, `llama_init_from_model`
and `llama_decode`; its evaluation callback observes the model's own graph.
It runs 1023 prefix tokens then one decode token, with fp16 K/V and flash
attention enabled. It captures `l_out-1` entering layer 2, `l_out-2` leaving
it, and post-RoPE `Kcur`/`Vcur`. No bench layer graph participates in capture.
The tokenizer's first 1024 IDs match b0 exactly (`results/b1/inputs.json`).

[observed] `load_layer2.py` exports actual model fp32 hidden states, plus
the model's K/V rounded to the same fp16 cache representation, for layers
2–15. The independent corrected MLX prefix remains a diagnostic, rather
than the source of benchmark inputs. `check2.py` compares every layer-2
output coordinate with the real model and invokes the unchanged tile checker.
Numbers and complete argv/uptime snapshots are in `results/b1/`.

[observed] Both requested reviews were absent at their stated `llp/reviews/`
paths in the initial checkout. They were read in full from the existing local
`~/projects/laser-lanes/_reviews/b0/{opus,grok}.md` artifacts.
