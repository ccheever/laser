# GPU measurements

## Retained text and byte ranges

The outstanding capability is random access to one logical range across
multiple ABI windows. The generated Rust binding converts each slice
length to u32 before calling K. This affects admission.rs (765 lines),
frame_bar.rs (853 lines) and quads.rs (17 lines). A wire record,
a retained diagnostic or a frame evidence field can exceed one window.
The same element-count limit applies to a spread of more than u32::MAX
samples in frame_blocks.rs (103 lines) and a command iterator of that
size in readback.rs (31 lines). The totals refer to file sizes, not to
missing functions. All public functions have K implementations.

Run `"$LASER" check repro/offset.lsrk` on this minimal file.

```text
@export_abi
pub fn gm_offset(bytes: Slice[u8], at: u64) -> u8:
	return bytes[at]
```

```text
[LSR0105] Error line 3:2 (64..80): storage index or extent: expected `u32`, found `u64`
```

A narrowing cast aliases byte 4294967296 to byte zero. A range over a
list of pages with u64 logical offsets would let the existing parser
keep spans when a token or an error crosses a loan. A continuation that
requests another page can also solve this with a streaming parser. The
current gm_page carries comment state and lookahead across windows. An
independent native probe sent 4294967317 bytes through it in bounded
space, retained 19 bytes and recovered one launch. The following
random-access pass still consumes a single loan. A launch time with
2^32 leading zeros and a final 1 illustrates the unresolved case.
The device decoder and sort also require contiguous loans.

On the host, growth now saturates at u32::MAX. Arbitrary compiler and
library byte fields move intact into K-selected descriptor slots. Work
labels and unread reasons stay borrowed for output assembly. Threshold
batches use at most 4096 pairs at a time. No Rust parser fallback was
added. See oracle/page_limit.rs for the streaming probe.

## Reference blocker

Both stock and adapted bake_measurements exit 101 at
painter/examples/bake_measurements.rs:56:5. The error is
"assertion `left == right` failed: painter fixture registration must match the bake".
The pinned painter/manifest.rs:34 declares BindingKind::Texture, whereas
the freshly baked fragment binding is TextureUnfilterable. The earlier
quad assertion passes and the quad files run in matched_metal and
matched_wgpu. Painter outputs needed by matched_painter are never
published. Changing the fixture would violate equality with the pin.
Reproduce with the stock bake command and directory in evidence.json,
or run the full check. Both stderr captures are in device-workspace
under the build directory. The mismatch originates in the pinned Rust fixture.

## Friction

These are standalone probes from the pinned compiler. Run
`"$LASER" check NAME.lsrk` in a scratch directory.

### Panic and assertion text

```text
pub fn gm_probe() -> unit:
	panic(b"queue did not drain")
	return
```

```text
check panic.lsrk: FAILED (0.19 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 2:2 (28..57): unknown K function `panic`
    hint: Declare the function or import it from its defining module.
```

Rust admission.rs rows uses parse().unwrap(), bounds checks and assert!,
and frame_blocks.rs and readback.rs panic on failed device invariants.
K now writes the admission payload into the caller's byte loan, including
standard-library diagnostics. The adapter raises it. The GPU sessions
return actions. The check compares arithmetic unwind messages and state,
and other device errors by outcome, submissions and polls. The exact
Debug representation of every foreign device error remains host-specific.
A typed panic bridge would simplify this boundary.

### Double-width cycle counts

```text
pub fn gm_probe(x: u128) -> u128:
	return x
```

```text
check wide.lsrk: FAILED (0.20 ms, 3 diags, 0/0 checks deleted)
  [LSR0101] Error line 1:1 (0..33): unknown type `u128`
  [LSR0101] Error line 1:1 (0..33): unknown type `u128`
  [LSR0101] Error line 1:1 (0..33): unknown type `u128`
```

Rust frame_bar.rs Work::Counted takes [u128; 2]. A native checked u128
product and an explicit wrapping form would simplify the port. Four
u32 limbs, a carry and a once-rounded conversion in wide.lsrk cover
this without handing arithmetic back to Rust. The initial parameter
name out was rejected with "expected parameter name; found `out`".
The implementation calls the slice limbs.

### Device callbacks

```text
record Device:
	poll: fn(u32) -> u32
```

```text
host.lsrk: K line 2: expected one typed field per line
```

Rust frame_blocks.rs takes a mutable Device and reads a thread clock.
A typed host effect or callback field would permit a single driver.
Instead GmSession publishes a submit, poll, sleep or yield request and
consumes completions. K owns order, serials and deadlines. The host
performs the I/O and owns the actual clock and device handles.

### Toolchain and storage

The default Wasm stack rejected the pixel array with "stack frame size
(262208) exceeds limit (65536) in 'laser_test_pixels'". The full-size
test passes with `--wasm-ld-arg=-zstack-size=4194304`. An inferred stack
requirement would save retries. Native links initially failed on an SDK
stub with "unknown target arm64e.x1-macos". The runner places an Xcode
ld symlink in its own temporary PATH. Selecting the platform linker
directly would avoid the shim. No compiler or global SDK files changed.

### Lean site changes on Update 7

A fresh verification of the unchanged baseline gave 622 approved sites
of 972 for the fixture. With explicit checked and wrapping policies,
619 of 971 are approved. The judge went from 910 of 1414 to 1065 of
1640. Both libraries certify. The following delta is in sessions.lsrk.

- gm_block and gm_drain now forward to the policy calls on lines 33 and
  44. Two call_requires sites remain.
- gm_clock line 131 and gm_polled line 145 have two arithmetic residuals
  each on u64::MAX minus the accumulated CPU and wall values.
- The old increment in gm_next, one subtraction guard and one wall
  addition in gm_polled, and the denominator multiply in gm_average
  no longer appear as residuals. Explicit wrapping operations removed
  checked arithmetic sites. All runtime checks remain enabled.

## Repository check timeout

Three npm run check attempts exceeded the shared 60-second limit.
The final run reported "caps tests: spawnSync … ETIMEDOUT",
"issues: spawnSync … ETIMEDOUT", "LLP references and metadata: spawnSync
python3 ETIMEDOUT", "Gate exceeded its 60-second budget." and
"4 check(s) failed in 60.09s." Each of the four constituent commands
passed independently, including 22 of 22 budget regression tests and
2307 references with no errors or unchecked references.
