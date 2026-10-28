# Lane tc-attn — TC4 item 3

## What was built

[observed] Added `Op::AttendDecode` and its text form, batch-one 32-query/8-KV
heads with dimension 64, fp32 activations/output and fp16 KV. The interpreter
uses the fixed full-context stable-softmax order in `decode_reference.h`.
Contexts 1..=4096 and split counts 1..=64 are supported, including empty and
ragged splits. The primitive is deliberately isolated from ordinary matmul
and arbitrary fusion. See [SEMANTICS.md](SEMANTICS.md#tc4-named-decode-attention).

[observed] New attention modules provide typed ordered online carries, split
and combine lowering, direct MSL printing, collective footprints, exact
resident record allocation, and a two-dispatch command-buffer host plan.
Both stages pass TC3; the plan verifies complete record production and the
combine's declared read range. Record overlap, missing barriers, bad
participants, and invalid dependencies are rejected. Shared lowerer/checker/
printer/envelope files received hooks rather than restructuring. `laser tile
check|emit|run` supports the primitive, with an explicit attention envelope.
TC5's existing exporter explicitly rejects the new primitive instead of
claiming Lean coverage. No dependency, network operation, commit, or push was
introduced.

[inferred] The numerical envelope is an attention-specific argument covering
QK reassociation, exp approximation, online rescaling, split merging and signed
weighted sums. Its precise-exp bound is a stated trusted assumption. It is
not the automatic matmul tolerance and is not a formal numerical proof.

## What was verified and how

[observed] Device evidence on Apple M5 Ultra, macOS 27.0.1 (26A434), MSL 4.0:

- 288 required-corpus schedules: uniform, sharply peaked and signed large
  logits; contexts 1/7/1024/4096; splits 1/4/8/16/32/64; threads 32/64/128/256.
  All 589,824 outputs passed; largest absolute error 4.70877e-6.
- 18 additional ragged-split schedules passed. A corrupted device output
  (`+0.125` at coordinate 107) was rejected with `E_AGREEMENT`.
- Rust versus `decode_reference.h`: bit equality on all 6,144 outputs of the
  three 1024-token corpora. Generated and hand-written device outputs also
  passed the independently declared attention envelope before/after timing.
- The existing device numeric, conversion, q4, reduction, matmul and carry
  regression suite passed with `LASER_TILE_DEVICE=1`.
- CPU tests cover parse/print, exact reference order, shape/type/domain checks,
  TC3 and plan rejection cases, exact host byte bindings, numerical corruption,
  and exclusion from the automatic matmul envelope. CLI check/emit/reference
  and an actual two-dispatch CLI device run passed.

[observed] **Unofficial (Studio B, shared)** locked timing at L=1024,
8 splits/256 threads, five counterbalanced epochs and 125 samples per arm:
checked emitted pair **22.750 µs** median (p10–p90 22.625–22.958), unchanged
hand-written pair **31.083 µs** (30.750–31.375), **1.366×** by median. The timing
lock was held for every reported epoch, well within ten minutes; before/after
loads and other GPU-related processes were recorded. No isolated-machine or
whole-model speed claim is made. See [TILE-ATTN.md](../../bench/tile/TILE-ATTN.md)
and its raw evidence links.

[observed] Final required checks passed:

- `cargo build --workspace`: success.
- `cargo test --workspace`: **850 passed, 0 failed, 3 ignored**, including
  **66 laser-tile tests**. Device work is separately opted in above.
- `npm run check`: all checks passed, including 22/22 caps
  regression tests and reference/metadata validation (0 errors, 0 unchecked).

[observed] Logs are retained under
[`results/tc-attn/final`](../../bench/tile/results/tc-attn/final/).
During development, the first token-by-token schedule
hit TC3's existing work cap at L=4096/S=1; declaring the complete strided
ordered-run footprint removed that redundant checker work without raising
limits. A benchmark Objective-C type error and a CLI test argument-slice error
were corrected before successful runs. `cargo fmt --all -- --check` also found
pre-existing formatting differences in `laser-cli/why/mod.rs` and
`laser-tile/src/tests.rs`; only this lane's changed Rust files were formatted,
and the targeted rustfmt check passed.

## What is open

[inferred] No requested functional item is deferred. The guarantees stop at
TC3's structural checks plus device differential evidence. Primitive arithmetic,
MSL printing, the vendor compiler/hardware, and the host remain trusted; there
is no Lean attention semantics/refinement proof or proved exp error bound.
Batch/head/dtype variants, contexts above 4096, automatic tuning, model graph
fusion, and whole-model/token-agreement work remain outside this lane. The
observed timing benefit does not establish LLP 0010 §5.7.5's end-to-end bar.
