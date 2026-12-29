# Repeated canvas samples choose the wrong texel after coordinate overflow

**Status:** Closed
**Resolution:** Laser K left main on 2026-12-29 and isn't worked on any more. Its compiler and ports are at the tag archive/k-2026-12-29. Not mended there.
**Systems:** Exact3, Canvas
**Author:** Codex
**Date:** 2026-12-15

[observed] On port/exact3 at aa1a78cb3, a finite transform can
overflow in canvas_matrix_apply at pixel center (1.5, 0.5).
In repeat mode with nearest sampling, the K implementation gets
a NaN from f64_fmod. Both comparisons in cp_tex_index are false,
then canvas_id selects zero. Rust in canvas-painter/src/image.rs,
ImageShade::texel, uses rem_euclid followed by min(size - 1).
With a NaN that min chooses the upper edge. This is a difference
in the port. Changing the compiler's remainder would be wrong.

[observed] Run the following test alongside the port's
examples/exact3/canvas-painter/oracle/edges.lsrk. This uses a
two-pixel opaque black and red image, unit alpha, repeat on both
axes, no smoothing, and the largest finite f64 x scale.

```k
pub fn test_repeat_overflow() -> bool:
	var q: FixedArray[u64,15]=fixed_new()
	var data: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u32,4]=fixed_new()
	q[0]=2
	q[1]=1
	q[4]=1065353216
	q[5]=0x7fefffffffffffff
	q[8]=f64_to_bits(1.0)
	data[0]=0xff000000
	data[1]=0xff0000ff
	cp_sample_image(q: q.as_slice(),data: data.as_slice(),x: 1,y: 0,edit dst: dst.as_mut_slice())
	return dst[0]==1065353216
```

[observed] Isolating the original cp_sample_image and dependencies
returned black in Pilot, native -O3, instrumented native and
Wasm. The extracted Rust texel method returned red. The following
change in a scratch copy of canvas-painter/image.lsrk passed the
same test on all four paths. The original port checkout is untouched.

```k
if repeat:
	v=f64_fmod(x,size)
	if v!=v: return n-1
	if v<0.0: v=v+size
```

[inferred] Use the existing positive image dimensions precondition.
Test at the painter boundary before integrating. The isolated sample
establishes the difference at this API. It does not establish that
a particular document reaches it through every upstream transform
check. See [the remainder trial](../llp/0044.005-freestanding-remainder.rfc.md).
