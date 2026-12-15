# Apple transport audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` needs only the committed K and tools.

## Round two

**Finding 2, path selection.** `at_window` takes the complete u64 prefix length and selects a single binding call or bounded prefix transfers. K still compares the worker spelling. The long path now passes every prefix byte to `at_fragment`. `at_piece` writes the surrounding literals into the same allocation. Rust lends the storage and validates the resulting UTF-8. `test_at_window` covers 13, 8,192, 8,193 and 2^32 bytes and the fragment capacity boundaries. The omission controls exercise both new functions with a prefix larger than the control ceiling.

**Callback boundary.** The poll driver now consumes the loader vectors directly. K picks each abort and start operation. The caller's runtime C function pointers and opaque context remain in Rust. The updated compiler accepts a statically selected private operation and rejects an exported function parameter. This leaves carrier.rs partial.

## Round one

1. **Shared comparator risk.** The replay compares lengths and bytes in `at_same`. See `test_at_different_bytes` for equal, changed and shorter buffers.
4. **Oversized prefixes.** Reducing the generated loan limit to 65,536 bytes reproduced the old `OverflowTrap`. Above 8,192 bytes, `at_piece` requests either a literal run or a copy of the borrowed prefix. The host lends bounded pieces of the destination. No complete large string crosses the ABI. `test_at_parts` checks the commands. The reduced-limit binary compares both generated strings with Rust in 22 cases through 1 MiB plus a suffix, including NUL, @ and multibyte text. This exercises the limit without allocating a 4 GiB string.
5. **Argument ownership.** `at_span` chooses the argument ranges and `at_base` chooses the root, output directory or plain argument. See `test_at_argument_roots`, the 144 full build traces and the individual omission controls.
6. **Empty suite.** The package's zero cases are inventory only. The check requires nonempty equal carrier observations, a nonempty matching inputs suite and matching live session output. See `package_inventory`, `carrier_comparisons`, `inputs_stock`, `inputs_integrated`, `live_stock` and `live`.
7. **Carrier controls.** Scratch bindings record completed K calls in the carrier, inputs and live binaries. Skipping `at_ceiling` must change the carrier output. Skipping `at_location` must fail the live probe.

The new samples refused all 169 mutations across five files. The vendored base matches 006. The next part of carrier.rs now uses `at_open_error` for the kept-open diagnostic. `test_at_open_error` checks capacity and the live fixture compares the actual failed open for a missing Unicode location. Rust still supplies the engine's Debug text, owns C loans, request and reply objects and invokes callbacks. Only build.rs reaches rung 2.
