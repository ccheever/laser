# Tab selection experiments

The first workload is Tree::to_open on the boot family's 2, 3 and 5
tabs in both orders and seeded trees. The seed harness takes the counts
and list order from tabs_tests.rs and the selector verbatim from tabs.rs.
116 trees matched on all three arms and in Node. These are projected
inputs. The boot projection does not exercise the renderer. Lean kept
25 runtime checks on the native selector.

The algorithm creates entry links in reverse order in a local arena.
A forward traversal of the entry array alone would visit late filled
holes in the wrong order. Waiting entries use insertion order and each
tablist uses document order. The arena dies at return, including refusal.
The external representation interns strings once per call.

The baseline includes the Rust result strings and conversion back to
ids. K builds its links from the projected rows and reuses caller result
capacity. Both check all outputs. Neither times plan evaluation, interning
or row rendering. Peak RSS includes both input representations. Shared
host load and these boundary differences preclude a parity claim.
