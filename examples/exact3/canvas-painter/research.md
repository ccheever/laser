# Canvas painter port study

## Solid ink

The first differential sends FillColor, GlobalAlpha, Composite and FillRect
through the pinned crate. The 34 channel vectors include named points,
byte boundaries and seeded inputs for all operators. Exact representation
and payloads matched on all three arms. Four seeded changes were refused.
K handles conversion and premultiplication without allocation. The Rust
harness owns the recording and draws. The first standalone link failed
with "requires panic strategy abort" until the harness matched the workspace
release profile. See evidence.json and oracle/solid.txt.
