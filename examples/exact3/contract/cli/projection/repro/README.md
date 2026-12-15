# Small-stack control

Run `python3 repro/check.py` from the projection directory. The K file
makes the 254- and 255-branch inputs for the Rust debug-stack test.
It checks the size before publishing. The driver compares both outputs
with the original Rust fixture function (68,376 and 68,900 bytes).

Run the failing consumer in the original Rust workspace with the
lane environment and `CARGO_PROFILE_DEV_DEBUG=0`.

```
cargo test --offline --locked -p contract --test it -- --exact stack_depth::deep_whens_fit_a_small_stack
```

The original test gives the compiler a 2 MiB thread. It expects success
and then a syntax-view-depth refusal. The full control aborts in that
test, before any K adapter is installed. Only the Rust consumer exhibits
the failure. The input generator has no projection coverage.
