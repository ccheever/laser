# Independent first attempts

[observed] Two separate Astra 6.3 sessions each received a single
prompt without tools. The fenced answers below are linked as source
files. Neither session saw the other answer. Each hash is SHA-256.

## Tag filter

[observed] Prompt `fd5a7d90b09bbef8e6c3e30a674320a1715b82d556c329b800b0ba1acfa4da4b`.
Append [mark.lsrk](mark.lsrk) then [both.lsrm](both.lsrm) directly to the following brief.

```text
Independent performance author. No tools, agents, edits or cyber. Return your first submission as a single fenced k block with the entire machine definition, no comments in it, followed by one paragraph explaining decisions. We froze the K compiler before sending you this problem. Write the portable tag aging filter below in checked K machine language for Apple M5 Ultra. Lengths shuffle 0..21 then 257 and 4096. You choose register assignment, graph, scheduling and widths. Aim to beat Rust. No custom proof or compiler edits. The other file after it is a syntax example only.
Use machine arm64 mark abi align 64, one tab for declarations and labels, two tabs for instructions. ABI x0 readonly tags w1 length, x2 editable ages w3 length, w4 seed w5 mask x6 separate output. Require cmp w3,w1 immediately followed by b.lo done and exact str w4,[x6] then mov w0,#0 then ret. Every modified X register including W aliases and nzcv must appear in clobber. Only x0..x15. Each group label gives cursor bases x0,x2, output and remaining count w1 and ONLY declared carries which must name all portable loop scalars, touched=w4,mask=w5. All incoming edges need to meet any in 1.. bound. Check room for the width before any access. If there was no access and no advance you can pass unchanged to a later declaration. If consuming pairs advance both cursors by width*4 and subtract exactly width pairs before meeting next group. Return also permitted on the last edit when incoming count equals processed width. Only final values matter, stores of unchanged values legal. Each width 1..16. Flags are dead across group boundaries. No branches to interior of a group to create cycles. Scalar W add,sub,and,eor,orr and adds,subs,ands unshifted register. Unsigned 12-bit immediate for add/sub and adds/subs. CMP and immediate SUBS supply b.lo/b.hs, flag-writing instructions supply EQ/NE for b.eq/b.ne,csel,csinc,cinc,cset. CBZ, CBNZ W. W word and pair loads/stores ldr,str,ldp,stp with bare [x0] or literal offsets, pre/post-index e.g. [x2],#4, [x2,#4]!, [x2,#4]. Only scalar registers for this exercise. Be careful to keep the output pointer intact. No inline or helper calls.
```

[Answer](mark.lsrm) `74f1edf9ebfdbab7eb32750ed984eb33bd2fd5505278c6cdb556860646918936`.

Author's note

> I chose a branchless 16-element main loop with three independent hit-count chains, paired memory operations, and interleaved loads to expose instruction-level parallelism. Processing the first pair last permits post-indexed cursor advances without separate pointer arithmetic. The four-element loop handles short inputs and remainders, leaving at most three scalar iterations. All partial counts merge into `w4` before crossing group boundaries, and every age update uses wrapping conditional increment. Compiler acceptance and performance against Rust remain unverified.

## Frame changes

[observed] Prompt `03a062d00c2d90cbca8ad8bb6452dcdcdf8dd77bcc069fd067d35d41ecc87cfa`.
Append [../frames/delta.lsrk](../frames/delta.lsrk) directly to the following brief.

```text
Independent assembly performance author. Only the portable definition below. No tools, edits, agents or cyber work. Give one complete Darwin Apple M5 Ultra Arm64 leaf assembly implementation for this image frame-change kernel, in a single fenced asm block, plus a paragraph on strategy. Aim to beat tuned Rust NEON on shuffled 0..21, 257, 4096, and million-word images. The changed fraction is usually half. You choose algorithm, widths, schedule, NEON, branches. No input overreads, racing, alias or extra storage. Exactly this ABI x0 first u32 array, w1 first length, x2 second u32 array, w3 second length, w4 starting count, x5 pointer to a separate u32 result. Upper bits of length and seed undefined, views initialized disjoint editable, word aligned. If w1>w3 leave both intact and return seed in result slot. Otherwise update first length pairs and leave any suffix intact. Word arithmetic wraps. Store result in [x5], return zero status in w0. Only x0..x15, v0..v7 and v16..v31 scratch, no stack no calls. Start body with instruction; no directives, entry label, comments or external refs, use Lchallenge... labels internally. Only regular integer instructions and NEON. Only one primary attempt.
```

[Answer](expert.s) `64dc87d4cc19fd97848f3b04e22053620f9681bc0cea847f1d777e34060e4f2c`.

Author's note

> The strategy starts with `seed + length` and subtracts equalities using NEON’s all-ones comparison masks. The 32-word loop uses paired transfers and four independent accumulators, with comparisons and differences computed in parallel. For shuffled short lengths, overlapping in-bounds windows reduce unpredictable remainder branches. All overlapping loads precede their stores, duplicate writes are identical, and a generated lane mask prevents duplicate counting. The one-to-three-word path uses the same principle with conditional comparisons. Performance against tuned Rust remains unmeasured.
