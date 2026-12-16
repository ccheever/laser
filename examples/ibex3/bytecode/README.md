# Ibex3 bytecode in Laser K

This experiment ports the shared IBC v2 decoder for 64-bit hosts. It
leaves the engine checkout untouched. See [LLP 0045](../../../llp/0045-ibex3-port.research.md)
for the two tested revisions, limitations, panel review and results.

Build Laser in release mode with its Lean checker available. In a
separate Ibex3 checkout build the matching compiler with
`cargo build --release --locked -p ibex-compiler-cli`. From Laser's root
run the following with Python 3, rustup toolchain 1.99.1 and the engine's
dependencies cached. Set `LASER_LEAN_CHECK` if needed.

```sh
python3 examples/ibex3/bytecode/compare.py ../ibex3
python3 examples/ibex3/bytecode/compare.py ../ibex3 --forced
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench
```

The driver creates a temporary Cargo package, uses the engine's real
typed decoder as the reference and wires its unchanged disassembler
to the generated K bindings. Rows and typed values are compared separately.
The optional benchmark prints one line per pair (app, case, process,
sample, Rust ns, K ns), then allocator events and peak live bytes.
The `table` control shares K's format data. It is a speed comparison only.

[Raw paired measurements](timings.csv) use the pinned 59ad00ab engine.
Original means the source at 60c1b2018. Revised uses the grouped tests
and byte rows from [the language trial](../../../llp/0045.000-reading-port-code.research.md).
Left is Rust and right is K except in the control, where both columns
repeat a Rust walk. Every time is in nanoseconds for the entire app.
Use `RUSTFLAGS="-C overflow-checks=on"` for the checked Rust sensitivity run.
Both implementations are experimental in the matched table comparison.

## Direct control experiments

On Darwin Arm64 with LLVM objdump, run the checked control and named
builds, then repeat both without `--forced` to use Lean's approved mask.

```sh
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench --inline control --forced
python3 examples/ibex3/bytecode/compare.py ../ibex3 --bench --inline named --forced
```

The control uses the standalone experimental path with no selected
record hint. The named build requests `--inline-record decode_inst`.
Compare normalized generated C digests and the linked call edge.
`table` uses the matching Rust table with an inline reader. `separate`
uses a deliberately non-inlined reader as a diagnostic.

`count`, `pcs` and `sized` compare instruction counts, writing PCs
to reusable buffers, and re-counting before each fill respectively.
`Boundary.written` reports the modified prefix even on failure.
`Boundary.count` is zero on failure. Use the complete decoder to
recover operands. [LLP 0046](../../../llp/0046-direct-control.research.md)
records controls, trust boundaries and measurements.
