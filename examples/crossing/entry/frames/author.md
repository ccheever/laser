# A fresh author's frame delta

[observed] A fresh Astra 6.3 author received the two lines below and
then [the portable delta](delta.lsrk) and [a different example](../joins/repair.lsrm).
The prompt SHA-256 was
`46d2b942006262a9e8550977710861ccb26b48d0b34135ec0b6ee5571678adf5`.
The first submission below has source SHA-256
`9b71141f5ba97af006abfd46273bfba09c6b3d9ec509abe7387780fc7fb31e80`.
The frozen compiler SHA-256 was
`1f5429c3e3fb91a29a616937d40c5b04915002bedecb9a0d94d733045d188037`.

[observed] The first submission failed. Lean reported “group refused
a guard, frame, access, register, stride, path or budget”. The same
binary refused again after the wide comparison was moved below the
vector addition, then again with the scalar comparison moved below
the store too. With both changes it accepted a back edge to `tail`
in place of `cbnz w1,one`. It also accepted keeping the author's
original back edge and adding a terminal declaration for `done`.
That is the [assisted version](delta.lsrm). The prompt omitted the
width-zero form. The programmer did not receive a diagnostic about
the missing boundary or either lost comparison.

[inferred] The latter version preserves the author's graph. Its
instruction order differs at the two comparisons. The checker
forgets the comparison across these non-flag-setting operations.
Returning directly after the last pair also requires establishing
a transition before finishing. These are two concrete problems to
solve for the next author. The supplied algorithm, worked example,
assistance and absence of a separately optimized assembly opponent
exclude this trial from independent qualification.

[observed] The follow-up [short](short.lsrm) is my edit. It keeps
the eight-pair body and scalar tail. The same frozen compiler accepted
it. After code review we added lookup equality statements and restated
the counted-loop theorem with its original list reader. All three
linked schedules in [the driver](trial_frames.py) use the resulting
build, SHA-256
`e6163bd1c72b968f24a05a58b729a5f3c7d89d78fe044d6a7ac31924728b1466`.

## Brief

```text
Independent frozen compiler author. No tools, agents or cyber. One fenced block with just a complete K machine file, then one paragraph on strategy and friction. Read the supplied portable delta and syntax example for a different computation. Implement delta as fast as possible for Apple silicon. Small shuffled lengths 0 through 21, 257, 4096, stable and changed frames. You choose the graph, distribution of the carry, register layout and instruction schedule. Aim to beat optimized Rust NEON. Do not write a personal proof or alter the supplied K. No generated code, no C or raw assembly. Return one primary attempt.
machine arm64 delta abi align 64. ABI x0 = prior, w1 its length, x2 = live, w3 its length, w4 seed, x5 separate output. Use exactly cmp w3,w1 then b.lo done. Only final str w4,[x5] then mov w0,#0 then ret for success or length miss. Tabs. x0..x15 and v0..7,v16..31. List all modified X, V and nzcv under clobber. Each group width 1..16 is number of pairs consumed. A group must advance both pointers by exactly the width in bytes with add xN,xN,#bytes and sub w1,w1,#pairs. A group can instead reach a later-declared group or return with no array access or pointer change. At labels you get both cursors, output, remaining, and only declared carries or keep facts, e.g. keep v6=1 for all four u32 lanes. count is the only carry. A group can use in K.. for an incoming lower bound proved on every edge. Prove enough pairs before any access, and zero before returning on success. Use unsigned cmp w1,#K then b.lo or b.hs, cbz/cbnz w1, or b. No post-increment. Pair or single Q loads/stores at base, no offset (can derive second base via add x7,x0,#32), scalar word ldr/str with positive scaled byte offsets or bare [x0] etc. Vector sub/add .4s, cmeq .4s against #0, movi vD.4s,#0 or #1, bic .16b, addv s, umov w. Scalar sub/add w, mov wN,#1, immediate cmp wN,#0 then csel wD,wzr,wN,eq, etc. No new instructions. Model counts one for each nonzero difference using addition of if zero then zero else one, with wrapping addition and projections as sums over vector lanes. Include the clobbers and all labels. No helper calls needed.
```

## First submission

```k
machine arm64 delta abi align 64:
	clobber x0,x1,x2,x4,x6,x7,x8,x9,x10,v0,v1,v2,v3,v4,v6,v16,v17,v18,v19,nzcv
	observe values
	group wide 16 remaining w1 in 16.. carry count=w4+%v4 keep v6=1
	group eight 8 remaining w1 carry count=w4+%v4 keep v6=1
	group four 4 remaining w1 carry count=w4+%v4 keep v6=1
	group tail 1 remaining w1 carry count=w4
	group one 1 remaining w1 in 1.. carry count=w4
	entry:
		cmp w3,w1
		b.lo done
		cmp w1,#4
		b.lo tail
		movi v6.4s,#1
		movi v4.4s,#0
		cmp w1,#16
		b.lo eight
	wide:
		ldp q0,q1,[x0]
		ldp q2,q3,[x2]
		add x7,x0,#32
		add x8,x2,#32
		ldp q16,q17,[x7]
		ldp q18,q19,[x8]
		sub v0.4s,v2.4s,v0.4s
		sub v1.4s,v3.4s,v1.4s
		stp q2,q3,[x0]
		sub v16.4s,v18.4s,v16.4s
		sub v17.4s,v19.4s,v17.4s
		stp q18,q19,[x7]
		cmeq v2.4s,v0.4s,#0
		cmeq v3.4s,v1.4s,#0
		stp q0,q1,[x2]
		cmeq v18.4s,v16.4s,#0
		cmeq v19.4s,v17.4s,#0
		stp q16,q17,[x8]
		bic v2.16b,v6.16b,v2.16b
		bic v3.16b,v6.16b,v3.16b
		add x0,x0,#64
		bic v18.16b,v6.16b,v18.16b
		bic v19.16b,v6.16b,v19.16b
		add x2,x2,#64
		add v2.4s,v2.4s,v3.4s
		sub w1,w1,#16
		add v18.4s,v18.4s,v19.4s
		add v4.4s,v4.4s,v2.4s
		cmp w1,#16
		add v4.4s,v4.4s,v18.4s
		b.hs wide
	eight:
		cmp w1,#8
		b.lo four
		ldp q0,q1,[x0]
		ldp q2,q3,[x2]
		sub v0.4s,v2.4s,v0.4s
		sub v1.4s,v3.4s,v1.4s
		stp q2,q3,[x0]
		cmeq v2.4s,v0.4s,#0
		cmeq v3.4s,v1.4s,#0
		stp q0,q1,[x2]
		add x0,x0,#32
		bic v2.16b,v6.16b,v2.16b
		bic v3.16b,v6.16b,v3.16b
		add x2,x2,#32
		sub w1,w1,#8
		add v2.4s,v2.4s,v3.4s
		add v4.4s,v4.4s,v2.4s
	four:
		cmp w1,#4
		b.lo fold
		ldr q0,[x0]
		ldr q2,[x2]
		sub v0.4s,v2.4s,v0.4s
		str q2,[x0]
		cmeq v2.4s,v0.4s,#0
		str q0,[x2]
		add x0,x0,#16
		bic v2.16b,v6.16b,v2.16b
		add x2,x2,#16
		sub w1,w1,#4
		add v4.4s,v4.4s,v2.4s
	fold:
		addv s4,v4.4s
		umov w7,v4.s[0]
		add w4,w4,w7
	tail:
		cbz w1,done
	one:
		ldr w6,[x0]
		ldr w7,[x2]
		mov w9,#1
		sub w8,w7,w6
		str w7,[x0]
		cmp w8,#0
		str w8,[x2]
		csel w10,wzr,w9,eq
		add x0,x0,#4
		add x2,x2,#4
		sub w1,w1,#1
		add w4,w4,w10
		cbnz w1,one
	done:
		str w4,[x5]
		mov w0,#0
		ret
```

The 16-pair loop overlaps four independent NEON differences with paired memory operations and combines change indicators in two partial sums. The 8- and 4-pair groups share the vector carry, leaving one horizontal reduction and at most three scalar iterations. Frames shorter than four bypass vector setup entirely. Stable and changed frames follow identical instruction paths. The main friction is the restricted addressing and counting vocabulary, which costs two derived bases per wide iteration and an explicit `bic` per vector. This is an untested primary attempt. Rust NEON parity remains unmeasured.
