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

## Entry dispatch

[observed] The original products module ran unchanged against observable
build_at and stamp callees in oracle/entries.rs. The 70 rows include
provider errors, empty successes and all action tags. The other 110
rows link the unmodified tool directly. Three private cases check invalid
action and UTF-8 inputs. Both bounded surveys refused 40 faults each.
The dispatch trial does not time child providers. The ABI keeps payload
loans live with the caller. The matching Rust enum is decoded only at
the edge. K tests the action, optional arguments and success policy.

[inferred] Passing a request value for an immediate child call avoids
storing a callback in K. This uses the same pattern as the other group
handoffs. No new syntax is needed for this boundary. A scalar tag cannot
prove the lifetime of a foreign payload. Keep the adapter experimental.
