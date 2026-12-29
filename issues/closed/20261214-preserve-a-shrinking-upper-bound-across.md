# Preserve a shrinking upper bound across two inner loops

**Status:** Closed
**Resolution:** Laser K left main on 2026-12-29 and isn't worked on any more. Its compiler and ports are at the tag archive/k-2026-12-29. Not mended there.
**Systems:** Verification, Compiler
**Author:** Codex
**Date:** 2026-12-14

[observed] Run the following as `laser verify base.lsrk --lean --json`.
The checker leaves the first row load open and reports that
`end<=rows.len` is not inductive at the outer loop.

```
record Glyph:
	id: u32
	advance: f32
	x_offset: f32
	y_offset: f32
	cluster: u32

// Visit clusters in logical order, glyphs within one cluster in stored
// order. Round only after returning to the caller with the complete pen.
@export_abi
fn logical_pen(rows: SlabView[Glyph], origin: f64, rtl: bool) -> f64:
	facets no_gc, fuel
	certify no_alloc, no_trap
	var pen=origin
	if rtl:
		var end=rows.len
		while end>0:
			invariant end<=rows.len
			var first=end-1
			let last=rows.at(first)
			while first>0:
				invariant first<end
				invariant end<=rows.len
				invariant first<rows.len
				let prev=rows.at(first-1)
				if prev.cluster!=last.cluster: break
				first=first-1
			var sum: f64=0.0
			for i in first..<end:
				let g=rows.at(i)
				sum=sum+f32_to_f64(g.advance)
			pen=pen+sum
			end=first
		return pen
	var key: u32=0
	var group: f64=0.0
	for i in 0..<rows.len:
		let g=rows.at(i)
		let a=f32_to_f64(g.advance)
		if i==0 or key!=g.cluster:
			if i!=0: pen=pen+group
			key=g.cluster
			group=a
		else:
			group=group+a
	if rows.len!=0: pen=pen+group
	return pen

```

[observed] Extracting only the inner sum into a function requiring
`end<=rows.len` closes both obligations in the [actual port](../examples/line_break/glyphs.lsrk.in).
Removing the sum or the backward scan also isolates the interaction.
See `results/loops` in the [study](../llp/0038-exact3-line-breaking.research.md#cached-glyphs).

[inferred] A valid upper bound should survive a second loop which
does not write either endpoint. Test any checker change with an actual
out-of-range back edge and a mutation of the endpoint. The helper
already unblocks the port. No rule relaxation is proposed.
