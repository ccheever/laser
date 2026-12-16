# GPU measurements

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
K returns a status and an input range or action. The host translates it
into a panic. Successful outputs and refusal decisions are covered, along
with the explicit launch assertion. Rust standard-library diagnostics
and the exact payload of every host panic are not reproduced. A typed
failure with a caller-provided diagnostic sink and a panic bridge would
preserve those payloads. Admission remains partial.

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

## Repository check timeout

Three npm run check attempts exceeded the shared 60-second limit.
The final run reported "caps tests: spawnSync … ETIMEDOUT",
"issues: spawnSync … ETIMEDOUT", "LLP references and metadata: spawnSync
python3 ETIMEDOUT", "Gate exceeded its 60-second budget." and
"4 check(s) failed in 60.09s." Each of the four constituent commands
passed independently, including 22 of 22 budget regression tests and
2307 references with no errors or unchecked references.
