# Sheet and motion observations

## Number rendering

The first comparison extracts the unchanged private fmt_css_num source
and the arguments of its three assertions. K strips either signed zero
before testing whether a conversion through f32 is exact. It calls the
unchanged number module from base 006. All 41 outputs and short buffers
agreed on all three test arms. The two deliberate faults change the zero
digit and reverse the width decision. The comparison isolates a function
and gives no evidence about plan traversal or publication. The reference
build uses the pinned toolchain. No new language feature is needed here.

[Baseline](baseline.json) has nine alternating pairs, each arm emitting
127,300 bytes in 4,100 calls. The K wrapper allocates 350 bytes per call,
then checks UTF-8. Rust allocates its own String. The shared process
peaked at 2,244,608 bytes. There is no separate peak for either arm.
The observed range for Rust alone spans 1.39 to 362 ms. K took 6.16 to
262 ms. This does not establish parity.

## Declaration normalization

K validates both strings and builds a stable sequence in a local arena.
The last value in each complete group is retained separately. An authored
shorthand shares the group's position but stays after the collapsed
longhands. K scans quotes, escapes, nested parentheses and Unicode trim
boundaries. The closed name index is committed data from the styles
group's Print rows. A reversed sequence exercises all printed names.
The isolated reference takes the private functions unchanged and rebuilds
their style lookup from the same frozen registry. A wrong registry could
affect both. The full publication comparison must check this dependency.

The three-build run reached 108 tests. An optimized native comparison
matched one million seeded cases. Partial array import support required
a local value record. A first join failed with
`K line 182: place native imports before all declarations`.
The harness now collects imports before declarations, matching the lead.

## Motion

K uses the shared WebMotion record. An isolated reference compiles the
original detect, event, runtime, template selector and dynamic_style
bodies with plan and census fixtures. It checks every event in the plan
schema against seven combinations of property kind, ID and gesture fact.
Dynamic style covers all 256 bits plus one invalid bit. The reference
expression is fixed and shaped, so it does not exercise binding elision.
The script module is committed as literal pieces with photo alternatives
selected by K. SHA-256 uses snapshot 006. The isolated digest comparison
uses hashlib. Asset location, full Wasm validation and host I/O remain
Rust. The previous compiler's run passed 194 tests in total and 1,246
Wasm calls. Its mutation phase was interrupted by the compiler rollout.
