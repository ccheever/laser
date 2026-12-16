# Apple product builds

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] LLP 0041 §What the ports taught us and LLP 0041.004 §Conversions
motivate comparing written bytes and counts separately and retaining u32
indices. LLP 0037 §Results and decisions motivates an exact-capacity case
and a short output with its earlier contents intact. The directory and
layout graph examples reserve before publishing. This path needs one
exclusive contiguous window, with no persistent graph.

## Measurement plan

Compare product_directory on the two origin fixture names, an ordinary
private product and a shared product among Unicode separators. Use the
original function compiled by rustc -O and generated K bindings with
the same synthetic root, process environment, owned OS result and checks.
Also compare pure shared-name selection with Rust split_whitespace.
Alternate order across eleven pairs. Report median paired K/Rust and
a resampled 95% interval, a Rust/Rust control and peak process RSS.
Keep Rust unless every workload has a clear win and integration passes.
This measures path construction and its boundary. Full SDK link timing
is a separate workload.

[observed] The first run in benchmark.json puts selection at 2.57 times
Rust (paired interval 2.49 to 2.71), the directory boundary at 1.45
(1.43 to 1.55). K decodes every scalar even after an early match because
an invalid suffix invalidates the whole environment variable. The isolated
Rust comparator takes a validated string. This favors Rust in that arm.
The directory arm includes environment acquisition on both sides.
Retain Rust. No language change proposed. The base 007 text provider
supplies UTF-8 decoding and Unicode whitespace without a local character table.
