# Two first attempts

[observed] Two fresh Astra 6.3 sessions each saw one brief,
a portable definition and a syntax example for another function.
The author chose the instructions, graph and physical layout.
Both machine files match the first fenced block of their response
byte for byte. No tools or retries. These are two examples with
different prompts, algorithms and builds. Neither is a rate estimate.

## Corrected brief

[observed] For [Brief](brief.lsrm) the author received the
[first two lines of the original prompt](../frames/author.md),
the following extra line, [Delta](../frames/delta.lsrk) and
[Repair](../joins/repair.lsrm). The old compiler accepted the
first submission. The author used two independent accumulators
and a separate four-pair path below 32. They identified extra
base computations and mask conversion as friction.

- Prompt SHA-256 `4645c037c3ce0bcbc191ccbc2005e4991104981038fbf28861612e472113dc7c`
- Machine SHA-256 `183753c541c36c3a054917f5686c14991d962e22c22e929161cda8f859be3629`
- Compiler SHA-256 `e6163bd1c72b968f24a05a58b729a5f3c7d89d78fe044d6a7ac31924728b1466`

```text
Use the previously frozen cfbd171c2 compiler. Require adjacent cmp and b.lo/b.hs or cmp and csel. Repeated csel may use the same compare. To exit a group after any access either reach a declared next group with both pointers and count advanced exactly, or reach an explicit terminal group with those advances. An example declaration is: group done 0 remaining w1 in 0..<1 carry count=w4. The done: label names the required output store itself. A group that did not access or advance may return when remaining == 0. No tools or cyber.
```

## Inverse

[observed] For [Undo](undo.lsrm) the author received the two
lines below, [portable Undo](undo.lsrk) and the previously
rejected [Delta](delta.lsrm). They chose a single 16-pair loop
and a scalar remainder. They called out both cursor advances
and both extra base computations per vector block. The first
submission passed on the combined verifier. The later build
improved the error messages.

- Prompt SHA-256 `b149f3bdc6938e4ce34bf35f3daeec1a5940ea2a24193588bd0fb4096b47b9a7`
- Machine SHA-256 `3bd8ac9a75d4e08a81c3ac7560c665e7b9bf928a2caf46b507115a4e748fa656`
- Compiler SHA-256 `2873e04a78ac2b42679b7f957cc2eed5a3bedb448e563d7230733cf9d6293bf5`
- Linked trial compiler SHA-256 `85518653ae3a9e1183775010508badc6f2b9f55b1a7b08e392bd66cb644af19d`

```text
Fresh independent performance author. No tools or agents, no cyber work. Provide one complete Laser K machine file in a fenced k block followed by a paragraph on strategy and friction. The compiler is frozen. Supplied portable undo and a syntax example for a different computation. Aim to beat tuned Rust NEON on Apple silicon for shuffled 0..21, 257, 4096. Do not change the portable K or write a custom proof.
machine arm64 undo abi align 64. ABI x0=prior, w1 its length, x2=live, w3 its length, w4 seed, x5 output. cmp w3,w1 then b.lo done is mandatory. str w4,[x5] then mov w0,#0 then ret is the required exit, with output in w4. No calls or stack. List every written X, V and nzcv under clobber. Data registers x0..15 and v0..7,v16..31. Tabs. Each group label binds cursor bases, output, remaining count and only named carries. total is the only carry. A carry may be the wrapping sum of registers (a vector contributes its four lanes summed), e.g. total=w4+%v4+%v5. All entries into a label must meet its interval (optional in 1.. or in 0..<4). Width 1..16 is pairs processed by a group. Check that many remaining before any access or cursor advance. A group can also skip to a later group without processing or advancing. To join a next group after accesses advance x0,x2 with add xN,xN,#bytes by the exact width in bytes and sub w1,w1,#pairs. If exactly the processed width remains on incoming paths you may instead return directly after stores, no updates needed. No group on done is needed. Conservative unsigned cmp w1,#k then b.lo/b.hs, cbz/cbnz w1 or b. No flags across declared group points. movi v4.4s,#0, add/sub v4.4s,v4.4s,v0.4s, ldr/str q0,[x0] (no offset), ldp/stp q0,q1,[x0] (no offset; can derive second base with add x7,x0,#32), addv s4,v4.4s, umov w7,v4.s[0], scalar ldr/str w6,[x0] or [x0,#4], scalar add/sub. No new instructions, no post-increment. Choose your own widths, graph and register schedule. We will run your first answer unchanged.
```
