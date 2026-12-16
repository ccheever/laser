# Update 9 compiler trial

[observed] The trial is `5c29b7f1bc7648521f20e47ea259720b8582a46b`,
branch `compiler-trial2`, built with `cargo build --release --bin laser`
in a separate clone. The fleet pin is `3214567e49a7`. The port checkout
is `31a620780c`. Clang is 21.1.8. This machine has no LLVM linker on
the shared path. Wasm32 builds here link with the Rust toolchain's
`rust-lld` named `wasm-ld`, which reports `LLD 22.1.6`. The host has
24 cores and a load average between 107 and 120 during every run below,
so wall times are long and noisy.

## 1. The lowering break (request 87)

[observed] **Request 87 still breaks all four ports.** The trial keeps
rejecting a K file that calls a standard function before lowering. The
port scripts run unchanged with `LASER` set to the trial stop at that
step. The trial adds `--join-beam=FILE.lsr` to `lower-k` and `build`.
It builds every port join on native64 and wasm32. It runs no test arm
on a port join, and it takes no `--symbol-prefix`.

| Port and join | Unchanged script on the trial | `build --join-beam=std.lsr` native64, wasm32 | Three-arm replay |
|---|---|---|---|
| [data/crypto replay](../data/crypto/oracle/kreplay.sh) | ``crypto.lsrk: [LSR0102] unknown K function `validate_utf8_range` `` | pass, pass (`LEAN 689/751`) | no route |
| [trust replay](../trust/oracle/kreplay.sh) | ``trust.lsrk: [LSR0102] unknown K function `sha256_digest` `` | pass, wasm32 not finished | no route |
| [web/output trust](../web/output/oracle/adapter/bootstrap.py) | ``web_output.lsrk: [LSR0102] unknown K function `sha256_digest` `` | pass, pass (`LEAN 973/1371`) | no route; the script also needs `--symbol-prefix` |
| [delivery transfer](../delivery/oracle/check.py) | ``del_transfer.lsrk: [LSR0102] unknown K function `sha256_compress` `` | pass, pass (`LEAN 206/255`) | no route |
| [delivery trust](../delivery/oracle/check.py) | ``del_trust.lsrk: [LSR0102] unknown K function `sha256_compress` `` | pass, pass (`LEAN 1008/1426`) | no route |

[observed] The two `kreplay.sh` scripts ran whole, with `STD` set to
this checkout's `std`. For web/output and delivery the row runs the
script's own `lower-k` step on the same staged K, because each script
needs a Rust tree before that step. Each staged input joins the files
the script names in its order. Its `std.lsr` is `std/sha256.lsr`,
followed by `std/utf8.lsr` where the script adds it.

[observed] The paths to a three-arm replay are closed on the ports:

- `laser test FILE.lsrk --join-beam=std.lsr` gives
  `--join-beam: expected lower-k or build FILE.lsrk --join-beam=FILE.lsr`.
- `laser lower-k FILE.lsrk --join-beam=std.lsr` prints the joined Beam
  for the three reductions, after
  `Inspection only. For execution use laser build FILE.lsrk --join-beam=std.lsr with the same target.`
  For all five port inputs it gives
  `formatted Beam differs from checked K. Use laser build with --join-beam directly`.
- With `--symbol-prefix web_output_del_` the joined build gives
  `--join-beam: unsupported option --symbol-prefix. expected lower-k or build FILE.lsrk --join-beam=FILE.lsr`.

[observed] On the [UTF-8 reduction](repro/87-late-utf8.lsrk) with two
tests appended, the printed joined Beam passes `laser test joined.lsr --json`
on all three arms: `"ok":true,"passed":3`. A port whose join prints
cleanly could therefore replace `cat std; lower-k` by
`lower-k --join-beam` and keep its replay. None of the five port inputs
prints cleanly.

[observed] The four command pairs that started failing at the first
trial are `laser lower-k` on the three reductions and on
[the missing callee](repro/delivery-undefined-call.lsrk). The trial
gives the same messages as before, for example
``87-late-utf8.lsrk: [LSR0102] unknown K function `validate_utf8_range` ``.
The pin accepts all four. With `--join-beam=std.lsr` the three
reductions lower and build on both targets (`LEAN 46/46`, `123/123`,
`122/122` on wasm32). The missing callee is still refused, now with its
line: ``delivery-undefined-call.lsrk:7: [LSR0102] unknown K function `missing_initializer` ``.

[inferred] Each port could build its join on both targets after a
change to one command. Its replay tests, which are the port's check,
cannot run. A fleet move breaks the four test gates, as at the first
trial. The [command table](update9/lowering.tsv) gives every command,
input hash, exit status, first line and wall time.
