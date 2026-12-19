# Ribbon author trial

[observed] A fresh Astra 6.3 session received the brief below. The
author had no compiler or other tools. The [K](ribbon.lsrk) and
[machine](ribbon.lsrm) files are the two code blocks from the
reply, compared byte for byte. The rest of the reply follows the
brief. See the [trial record](../../../../llp/0049.017.013.005-observable-values.rfc.md#independent-transfer).

## Supplied brief

```text
Independent Laser K authoring exercise. No tools, agents, cyber work or special process. Compiler frozen; plain text response only. Author two compilable files for a new small kernel of your own design called ribbon. Pick a meaningful non-cryptographic application beyond addition/subtraction of two rows or sparse masked updates. Use two edit Slice[u32] views and exactly two u32 scalar inputs, a loop-carried state, a private pure helper that you inline in your own machine implementation, and one other interesting scheduling choice. Must be easy to model independently. Aim for speed. No per-program proof. Implementation must give identical final values for every u32 input and full storage. Include all code, a one-paragraph explanation and major language friction. Only two fenced code blocks, portable first, then machine. We will run your submission as written and may return compiler diagnostics. Do not request help.
Compiler constraints are given below followed by a reference strict-mode example illustrating file conventions only. Choose your own algorithm, register assignments, branches and schedules. Portable syntax uses tabs, labelled args, +% -% ^ & |. Use private u32 helper (no exports except public kernel), return a single expression. No imports, arrays, implicit checks, mul, shifts or comparisons beyond mandated short guard plus equality or inequality to zero. Use one loop with carried words initialized by scalar bindings, updated each iteration. Access both views only at i. Return initial answer if first length exceeds second.
Machine file begins machine arm64 ribbon abi align 64: followed by clobber declaration including nzcv, then line observe values, then iterate, then entry: (one-tab labels and declarations, two-tab instructions). No proc, no frame and no bl. x0 and x2 first and second addresses, w1 w3 u32 lengths; w4 w5 input scalars; x6 separate output. w0-w15, every write clobbers the X alias. Use cmp w3,w1 immediately followed by b.lo done. Initialize W index=0. Header must split cbz w1,done vs active visit or equivalent bottom cbnz test, reenter header after each visit with index+1 remaining-1, both original bases and x6 intact. Carry all live scalars explicitly incl unchanged parameters. No register state survives header except declared carries, index, remaining, bases and output. Supported W instructions mov, eor, and, orr, add, sub, cbz, cbnz, cmp wN,#0 followed immediately by one or more csel ... eq or ne, b, ldr and str scaled indexed as in example, decimal immediates up to 4095 for add/sub. Preserve expression tree, including order of operands for subtraction. End at done with contiguous str wResult,[x6] then mov w0,#0 then ret. Word arithmetic wraps. Whole-entry values permit pure inlining, forwarding, redundant stores and changing order on the two exclusively edited buffers. Use the same instruction spelling and indentation as the example.
fn mix(a,b,mask:u32)->u32:
	facets no_gc, fuel
	certify no_alloc
	return (a^mask)+%b

@export_abi
pub fn repair(src:Slice[u32],edit dst:Slice[u32],seed:u32,mask:u32)->u32:
	facets no_gc, fuel
	certify no_alloc
	if src.len>dst.len: return seed
	var total=seed
	for i in 0..<src.len:
		let item=src[i]
		if item!=0:
			let prior=dst[i]
			let next=mix(a:item,b:prior,mask:mask)
			dst[i]=next
			total=total+%next
	return total
machine arm64 repair abi align 64:
	clobber x0,x1,x4,x7,x8,x9,nzcv
	iterate visit index w7 remaining w1 carry total=w4,mask=w5
	proc mix(w8,w9,w5)->w8 clobber x8
	entry:
		stp x29,x30,[sp,#-16]!
		mov x29,sp
		cmp w3,w1
		b.lo done
		mov w7,#0
	visit:
		cbz w1,done
		ldr w8,[x0,w7,uxtw #2]
		cbz w8,skip
		ldr w9,[x2,w7,uxtw #2]
		bl mix
		str w8,[x2,w7,uxtw #2]
		add w4,w4,w8
	skip:
		add w7,w7,#1
		sub w1,w1,#1
		b visit
	done:
		str w4,[x6]
		mov w0,#0
		ldp x29,x30,[sp],#16
		ret
	mix:
		eor w8,w8,w5
		add w8,w8,w9
		ret
```

## Author comment

Ribbon is a lossless second-order difference encoder for sampled signals split into even and odd lanes. It replaces each sample with the change in its first difference, using the supplied previous sample and initial slope, and returns the last original sample. The machine implementation inlines both helper calls, shares their first differences, issues both loads early, and writes the new slope directly into its carry register. The major language friction is expressing shared intermediate results across a single-expression helper and two carried assignments. The portable version repeats arithmetic that the machine schedule can reuse. Compilation and timing remain unverified.
