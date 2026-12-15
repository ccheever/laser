# Vulkan lead findings

## Texture usage baseline

The unmodified crate on macOS ran 59 tests, including the in-memory
presentation driver, but zero tests from the library target. The extra
Cargo test target extends that driver in scratch with path imports of the
unmodified private modules. The reference stays unedited. Replaying all
16 formats, 3 sample counts, 64 texture usage masks and both presentation
modes covers the device frame inputs as a superset. Each of 96 K tests
checks 64 answers. Removing the copy-source flag from presentation was
detected twice. There were no arithmetic or bounds sites in this first
production function.

[Raw samples](oracle/texture-baseline.csv) are from check.sh bench on
Darwin arm64. Seven pairs followed one warmup pair. Both paths read the
same texture descriptors with an opaque input and included a non-inlined
call. Each process returned 323158016 across 6,291,456 calls. Median elapsed
time was 10.28 ms in Rust and 14.37 ms through K. Peak RSS ranged from
2,277,376 to 2,293,760 bytes in Rust and was 2,277,376 in K. Both paths
allocate the input vector once. Neither conversion allocates. Process RSS
includes the executable and harness. The K call includes conversion to wire
tags and the generated ABI status check. This shared-host microbenchmark
cannot measure frame time, allocation per frame or production parity.

## Boundary and dependencies

The pinned compiler can import the integer exchange rows. The SDK 27 linker
failure and SDK 26.5 workaround are recorded in the lane blocker report.
No local Exact3 replacement was needed. The two vendored K snapshots are
unchanged. The oracle calls ash for the Rust representation of Vulkan
constants. K uses fixed-width wire values and selects the masks itself.

## Conversions

A second replay adds 90 declared enum inputs and 128 buffer masks. The
generated Rust enum representation for sample counts has ordinals 0, 1, 2
but the wire tags are 1, 2, 4. The harness sends those tags explicitly.
K rejects extra discriminants with UINT32_MAX. Texture and buffer usage
always include transfer destination except for transient attachments.
A damaged format table and an incorrect indirect flag both failed.
