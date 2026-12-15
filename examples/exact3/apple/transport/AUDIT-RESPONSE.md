# Apple transport audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` needs only the committed K and tools.

1. **Shared comparator risk.** The replay compares lengths and bytes in `at_same`. See `test_at_different_bytes` for equal, changed and shorter buffers.
4. **Oversized prefixes.** Reducing the generated loan limit to 65,536 bytes reproduced the old `OverflowTrap`. Above 8,192 bytes, `at_piece` requests either a literal run or a copy of the borrowed prefix. The host appends each part to the destination string. Neither the large prefix nor the growing result crosses the ABI. `test_at_parts` checks the commands. The reduced-limit binary compares both generated strings with Rust in 22 cases through 1 MiB plus a suffix, including NUL, @ and multibyte text. This exercises the limit without allocating a 4 GiB string.
5. **Argument ownership.** `at_span` chooses the argument ranges and `at_base` chooses the root, output directory or plain argument. See `test_at_argument_roots`, the 144 full build traces and the individual omission controls.
6. **Empty suite.** The package's zero cases are inventory only. The check requires nonempty equal carrier observations, a nonempty matching inputs suite and matching live session output. See `package_inventory`, `carrier_comparisons`, `inputs_stock`, `inputs_integrated`, `live_stock` and `live`.
7. **Carrier controls.** Scratch bindings record completed K calls in the carrier, inputs and live binaries. Skipping `at_ceiling` must change the carrier output. Skipping `at_location` must fail the live probe.

The new samples refused all 169 mutations across five files. The vendored base matches 006. The next part of carrier.rs now uses `at_open_error` for the kept-open diagnostic. `test_at_open_error` checks capacity and the live fixture compares the actual failed open for a missing Unicode location. Rust still supplies the engine's Debug text, owns C loans, request and reply objects and invokes callbacks. Only build.rs reaches rung 2.
