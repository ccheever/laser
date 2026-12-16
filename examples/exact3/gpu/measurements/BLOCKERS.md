# GPU measurements

## Retained text and byte ranges

The outstanding capability is random access to one logical range across
multiple ABI windows. The generated Rust binding converts each slice
length to u32 before calling K. This affects admission.rs (765 lines)
and frame_bar.rs (853 lines). A retained diagnostic or a frame evidence
field can exceed one window. The totals refer to file sizes. Every public
function has a K implementation.

Run `"$LASER" check repro/offset.lsrk` on this minimal file.

```text
@export_abi
pub fn gm_offset(bytes: Slice[u8], at: u64) -> u8:
	return bytes[at]
```

```text
[LSR0105] Error line 3:2 (64..80): storage index or extent: expected `u32`, found `u64`
```

A narrowing cast aliases byte 4294967296 to byte zero. Rechecking
the reproducer on Update 7 still gives LSR0105. An indexed sequence
of loans with u64 logical spans would let the existing token readers
and diagnostic formatter preserve exact offsets across a window.

The aggregate limit has been removed from the evidence log. K updates
three process records, six sets and the block banks in place. The host
retains only slots K names. The comparison in oracle/retained.rs
crossed 4 GiB of recognized rows with earlier and later witnesses. The
decimal continuation reduced a launch with more than 2^32 leading
zeros to 28 bytes. The separate oracle/page_limit.rs probe streams a
comment over 4 GiB. The optional oracle/large.rs test compares the
same two full-size inputs across both implementations. The device decoder, spread and command count also
accept successive windows.

Two source rows remain partial. For example, a single
`held\t1\theavy\tnot read: ` row followed by 2^32 arbitrary reason bytes
still needs a u32 input span and a new output string. A launch with
billions of significant digits can overflow the compact input too.
Reducing leading zeros preserves accepted numbers but cannot reproduce
an arbitrarily long original spelling echoed on error. Combined reason
buffers and the three concatenated Vulkan reports also use one ABI
loan. Buffer growth saturates at u32::MAX. No Rust parser fallback is
used. Paged input by itself does not solve publication of these results.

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
return actions and counts. The check compares unwind messages, state,
submissions and polls, including competing faults. The binding formats
foreign device values using their own Debug implementation.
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
619 of 971 were approved at the first checkpoint. The subsequent paging
code brought the fixture to 732 of 1187. The judge went from 910 of 1414 to 1065 of
1640. The pre-audit changes brought the judge to 1066 of 1641 and the
fixture to 735 of 1193. After the response the judge has 1116 of 1708
approved. The fixture is unchanged. Both libraries certify. The following notes
refer to sessions.lsrk.

- gm_block and gm_drain now forward to the policy calls on lines 33 and
  44. Two call_requires sites remain.
- gm_clock line 138 and gm_polled line 152 have two arithmetic residuals
  each on u64::MAX minus the accumulated CPU and wall values.
- The old increment in gm_next, one subtraction guard and one wall
  addition in gm_polled, and the denominator multiply in gm_average
  no longer appear as residuals. Explicit wrapping operations removed
  checked arithmetic sites. All runtime checks remain enabled.

## Resolved repository check timeout

Earlier runs exceeded the 60-second limit during caps tests. Two
pre-audit attempts reached reference checking. The second reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

All four commands passed separately on the merged branch, including
22 of 22 caps tests and 2371 references with no errors or unchecked
references. The pre-audit combined gate passed in 33.67 seconds with
the original time limit. After merging and applying the audit response,
the gate passed in 27.99 seconds with 2475 references and 22 caps tests.
