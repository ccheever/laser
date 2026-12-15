# Kernel group

Run `./check.sh` to compare against the pinned Rust numeric prelude,
capacity policy and raster completions. Run `./check.sh mutate` for the
seeded sample. The parent check links the joint archive into a private
copy of kernel_override.rs and exercises the original integration tests.

* tui_kernel_numeric implements 21 numeric opcodes. The binding extracts
  VM arguments and formats JS errors. The result is checked by bits,
  including signed zeros. NaN results are compared by class.
* tui_kernel_buffer chooses reuse or growth for pinned backing buffers.
  The VM retains each allocation, root, liveness probe and detachment.
* tui_kernel_finish tracks consecutive slow frames and publishes a
  single pending fault. The host supplies elapsed time, retries the
  atomic update, records metrics and schedules a wake.

VmRasterKernelOverride still uses the Rust actor, VM bytecode loader,
root table and rendering effects. The test file remains a Rust integration
test. No full actor replacement is claimed.
