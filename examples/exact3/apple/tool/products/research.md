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

## Build choices and product identity

[observed] oracle/jobs.py takes the target, archive, fixture flags, names,
identifier and preparation expressions directly from build.rs into a
scratch Rust driver. The 1,290 answers cover 384 target combinations, 256
archive decisions, 560 fixture rows, 84 pairs of names and identifiers,
and six preparation observations. Probe names come from the startup
and edit fixtures. This compares the input projection only. It gives no
evidence for rendering the UI, staging the probe source or committing edits.
The carrier probe records success order. Local tests cover prior failure,
misuse, malformed text and the no-write guarantee for short windows.
The policy truth tables are local tests, weaker than differential rows.

[observed] The first matched integration sample in integration.json
contains 29 passing tool library tests and four passing dependent tests
in each arm. The origin suite had nine passes, one failure and two ignored
in each. The after-call trace includes 28 build decisions and four dependent
directory calls. An initial dependent filter selected zero tests and the
driver rejected that result. The correct path is resident_tests::caltrain::.
The SDK fixture compiler accepted the normal and seeded Swift sources.
Neither compile executed a simulator.

[inferred] Scratch Rust retains the manifest, plan and provider payloads.
The observed tests stop mostly at admission. No integration or timing
claim for a signed product follows from these results.
