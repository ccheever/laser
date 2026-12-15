# Timeline checks

[observed] The first grouped compilation stopped at the reserved
parameter name `out` with `[LSR0002] expected parameter name`.
The output slice is now named dst. The first generated comparison
then exposed a difference in the representation of equal view sides.

```text
assertion left == right failed: case 9130 mode 1 s="view( 0 -0)"
  left: Some(([4, 0, 0, 0, 2147483648], "view(0px)"))
 right: Some(([4, 0, 0, 0, 0], "view(0px)"))
```

[observed] AnimationTimeline stores canonical CSS. Equal sides
collapse to the first one, including its sign. The anonymous getter
on that CSS consequently sees the first side twice. An explicitly
constructed AnimationTimeline with the raw string still exposes both
signs. The regression exercises both paths. The generator with seed
0x871965 then accepted 122,518 drag, 365,027 animation, 413,027 scope,
311,539 name, 149,301 range, 232,791 inset and 224,066 raw anonymous
inputs out of one million per mode, with matching refusals.

[observed] The initial 1,616 vectors matched on the integrated
example, native K and Wasm. The final corpus adds boundary strings,
malformed calls and short clock identifiers.

[observed] Three kmutate sweeps refused 116 of 120 changes initially.
Inputs with a closing parenthesis and no open parenthesis killed
both scroll changes on replay. Each failed three tests in a 91-test
control. The range suffix length and the private identifier guard
survived the repeat. See mutation-survivors.tsv for the equivalence
arguments. No sweep timed out.

[observed] The first full check stopped at the seeded change
to the length check on a dashed name.

```text
fault_ident.lsrk --json returned 0
{"ok":true,"passed":91,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":3311.594}
```

[observed] At exactly two bytes the private identifier helper
already rejected the empty suffix. The earlier change at line 7
was equivalent only because the prefix check also required the
suffix. The prefix now checks the two dashes and the helper alone
enforces nonempty. Dropping that requirement failed two native
tests. The previous sweep entries refer to the pre-change program.

[observed] A separate probe of RangeName::Contain.offsets with
[-0, 0, 0, 0, 0] and [-0, -0, 0, -0, -0] yielded [-0, 0] for
both on arm64. Selecting the first operand on a tie lost one
sign. The adapter supplies the host tie rule for zeros as four
bits. The grammar example also runs all 32 zero-sign combinations
through Contain, Entry and Exit. The first replay call passed
signs before the other arguments, producing LSR0109. Restoring
declaration order fixed the call.

[observed] The clean source-only build without the Rust tree
variables produced an identical joined source, 432,296-byte
native archive and 422,160-byte Wasm module. The shape provider
now always takes platform.lsrk for numeric extrema, removing
target-based source selection. This leaves the K bytes on this
machine unchanged. No x86-64 run was available.

[observed] Repeating the two sweeps affected by the guard and
zero-sign changes refused all 40 timeline faults and 39 of 40
range faults. The extra lookup at end of input returns no offset.
It is recorded in mutation-survivors.tsv. The second pair of
runs is appended in oracle/sweeps.tsv in run order.

[observed] The separate rerun of the grammar comparison with
three additional getter probes matched Rust over ten million
calls. Out of a million each, 51,638 raw values supplied a clock,
121,717 a dashed name and 156,829 contained the queried scope
name. The standalone evidence covers the first seven entries.
The root check includes all ten.

[observed] The standalone group check passed 491 joined tests on
native O3, ASan with UBSan, Pilot and Node Wasm, with 12,703 vectors
including 2,152 timeline vectors. It refused all 25 seeded changes
and all 85 binding skips. Both original and integrated suites passed
153 style tests and 30 SVG dependent tests. Native and Wasm each
reported 2,451 approved and 1,101 residual sites.
