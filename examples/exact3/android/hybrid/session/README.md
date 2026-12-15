# Session

The session asks K to select boot options, report missing Android
features, validate the bytecode carrier, gate input against a
borrowed scene row, drain engine verdicts and publish dark-mode
changes. A caller lends one numeric record per decision. Engine
calls, owned payloads and native platform handles remain with the
session. No pointer crosses a turn.

`ah_session_admit` borrows plan binding words and capability facts.
Each binding has its kind in the high half and its ID in the low
half. The unchanged core-link predicates find scheme and accent
bindings. The plan reader still supplies the semantic colour flag.
K returns the refusal length in bytes, zero for success or all ones
for short space.

`ah_session_target` borrows the scene header and the requested
node in the scene reader's eight-word format, plus effect, inherited
inert and submit information. The scene reader resolves ordinary
input. Rust supplies native chrome exceptions until the full scene
reader has those side tables.

`ah_session_route` returns the next engine action or final result.
The session retains its loader, transport, engine and snapshot.
Input payloads are opaque to the route selector.

## Records and actions

The admission tag distinguishes colour support, bytecode carrier
selection and missing platform features. For colour the first three
words are dynamic support, scope support and a semantic-role flag.
For bytecode they are carrier support, plan requirement and a value
of 0 for absent, 1 for empty or 2 for supplied. The high bit alone
requests opening the supplied bytecode. The underlying engine
decodes it and supplies corruption details. The platform check takes
supported and used masks plus one reserved word. Bits in order are
images, video, dialogs, vectors, layout motion, transforms, links,
native views and local calls. The current adapter uses this mask for
layout motion. Disabled native product variants still need a separate
build. The private checks cover the remaining mask order.

The route call takes five words. Unused words are zero.

| Operation | Input | Result |
|---|---|---|
| 1 | dark, pending, roots present, negative control, requested dark | dark, pending, changed in bits 0 through 2 |
| 2 | previous and current verdict | next verdict and bit 8 to stop draining |
| 3 | open dialog count, pending open, engine show | Back allowed |
| 4 | dialog gate, visit required, top present, top, expected | Back allowed for this visit |
| 5 | input kind, post verdict | stop, run once or drain |
| 6 | input kind, engine verdict, local support | success and loader or activation action |
| 7 | field hints present, secure | secure at capture |
| 8 | native, nonzero insets, kept present, length | resize and open-kept bits |
| 9 | last dialog time, requested time | nondecreasing dialog time |
| 10 | first tab, guards, native, native views | install button sizing, symbols, tab policy, guards, fields and receivers |

The adapter uses the pinned model's Verdict::ALL order. It retains
raw strings and transports. No JSON or bytecode parsing is claimed.

The K implementation has 111 lines. The 164-line replay uses a
2,048-word fixture buffer. This bounds only the packed fixtures.
The native input accepts slices. Adapter forwarding uses 28 Rust
lines plus 103 shared loan lines. Instrumentation and the generator
use another 129 Rust lines. Setup and replacement use 216 Python
lines. The launcher has ten shell lines. Vendor files and generated
bindings are separate.

Run `./session/check.sh` for the capture, differential comparison,
replacement and mutation review. Add `audit` for fresh edits or
`bench` for the three timing arms. On compiler 91ed8193 all 255
distinct observations matched in the three native and Pilot paths
and in Wasm. One million generated target decisions matched Rust.
All ten bypasses and 18 directed edits were refused. There were
85 refusals in 86 mechanical edits. The remaining edit returns an
equal timestamp in the tie case. See [evidence.json](evidence.json).
