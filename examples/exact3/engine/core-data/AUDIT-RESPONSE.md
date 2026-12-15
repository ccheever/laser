# Core data response to the independent audit

The December 15 audit refuted seven complete rows. I withdrew all seven.
[Coverage](coverage.csv) now has 14 partial sources and three replayed
test files at rung 2. The shipping implementation remains Rust.

## Reproduction

The auditor's scratch checkout was on a different host. I reconstructed
the reported inputs in [audit.rs](oracle/audit.rs) and
[local.rs](oracle/local.rs), captured [the original Rust answers](oracle/audit.txt)
and committed them in 5bb3afe0e before repairing the implementation.
The old overlay disagreed on 11 of these 23 observations. The failing
rows were 01, 03, 06, 07, 10, 11 projection over the limit, 12, 13, 14,
16 with positive infinity and 26. Both the reference and the repaired
overlay must reproduce all 23 rows on every full check. Large record
comparisons retain the output length and a rolling checksum. Other
records retain all bytes. This reruns the reported failures and selected
controls from the audit, which had 75 assertions in total.

Run `./check.sh all` as described in [README](README.md). The
[run record](evidence.json) separates the original suites, additional
probes, controls, differential runs and mutations.

## Findings

| Finding | Change | Regression check |
|---|---|---|
| F1 | K derives delivery field shape and permitted choices from the type and field tables. A missing element type refuses even an empty list. A nonstring type accepts only the empty list. | 01–05, test_cd_delivery_shape, generated delivery |
| F2 | Check depth before processing an absent leaf. Start the separate zero-value walk at its own depth. | 06–09 cover absent leaves at 33 and 32 in both projection and validation. test_cd_surface_zero_depth checks the separate expansion limit. |
| F3 | Identify the root by its JSON node so unwrapping Option preserves the linked flag. | 12–13 with default and explicit activities, generated activities |
| F4 | Apply the inclusive 16 MiB guard at validation. Direct projection can parse larger objects. | 11 compares validation and projection at 16,777,216 and 16,777,217 bytes. |
| F5 | Accept a leading plus and three hex digits in a four-byte escape, as Rust's radix parser does. | 10, test_cd_quad_sign, generated JSON |
| F6 | Require a list element type when decoding a present array, including an empty one. | 14 and the valid empty arrays in generated JSON |
| F7 | Keep marker presence separately from its IEEE bits in the poll state and wire record. Preserve sequence advancement on conversion refusal. | 16 with absent, negative zero, both infinities and NaN, test_cd_poll_option_and_nested_zero |
| F8 | K inspects actual read cells before requesting root data. An all-local join leaves the callback untouched. | 26 checks zero calls and unchanged order for cell 3 below ten local slots. test_cd_need_roots covers the other side. |
| F9 / M1 | Seed removal of the validation guard at its new location. | test_cd_surface_budget and the full-size inputs in 11 |
| F10 / M3 | Seed a 33-word viewport scan. | test_cd_hinge_height changes only word 33 and verifies the old and new samples. |
| F11 / M6 | Seed rejection of a list exactly at capacity. | test_cd_delivery_capacity, test_cd_delivery_shape and 04–05 |
| F12 | Removed every complete and rung 3 claim. Require each suite to retain its own runtime calls. Report extra probes separately. | expected_bindings.json, per-binding early returns, source restoration and coverage checks |
| F13 | cd_host_shape in K resolves record, element, choice and interpreted-field logic. Rust still supplies Plan metadata including raw maxima, nontext defaults, target settings, live facts and Value conversion. | 01–05, generated delivery, host default and schema tests. The row stays partial. |
| F14 | Replace the four eager 64 MiB buffers with 256-byte initial storage and checked growth only on CE_SPACE. Discard intermediate output and keep poll words unchanged on a retry. | 11 exercises repeated growth. test_cd_short_field_or_output and cd_control_poll_retry check shortage, exact capacity and a single sequence increment. |
| F15 | Follow target OS overrides. Use the native OS string only with native std. Wasm uses the web value from the Page contract. Other native no_std platforms supply no platform and K refuses that field. | test_cd_host_invalid_shapes and cd_control_platform compare the web value with Page::field and check the empty case. The full overlay ran only on native macOS. |
| F16 | Retain the original two Rust const constructors. K equivalents run separately in a diagnostic probe. | cd_trace_const_viewport constructs a const point sample, uses the original environment constructor and compares both packed results. |

## How to interpret the evidence

- The original core-data and core-fetch suites precede private probes.
  The dependent reaches only cd_failure_new. The partial overlay still
  needs the Rust host, transaction and borrowed value interfaces.
  In particular, Rust enumerates root callbacks eagerly after K requests
  nonlocal root data. General callback scheduling remains open.
- The check records one forced early return for each distinct binding
  exercised across the five groups. A missing trace, unexpected success
  or missing skip marker fails the check. The direct binding controls
  cover otherwise unused wrappers and earn no integration credit.
  No adapter uses a serde derive.
- Seeded generators compare one million inputs per reported operation.
  Some share the same input stream. Original Rust decides whether bytes
  decode before a view is collected. In-memory finiteness has its own
  comparison. The header policy counter counts positive policy matches.
  The other counters measure successful parses, matches or predicates.
  These checks do not establish exhaustive equivalence.
- The independent mutation sample in oracle/mutations covers all local
  implementation files. The 336 seeded changes yielded 305 initial
  refusals and 31 accepted edits. Repeated tokens expand the latter
  to 36 positions. Of those, 23 fail the expanded tests and 13 have
  [individual equivalence arguments](mutation-survivors.tsv). No
  timeout was reported. Initial refusals can include build failures.
  The 66 faults in the main check must actually fail a test.
- The adapter still uses 32-bit indices and slice lengths. It supports
  bounded Plan inputs. Oversized native IDs, table offsets, or snapshots
  can exceed the bridge representation and some conversions can panic.
  The poll lookup uses 64-bit resource identity. A checked conversion
  elsewhere is not a proof of native usize equivalence. The owner,
  sweeps, reload and general Value boundaries remain experimental.
  Neither hosted Wasm nor full no_std integration was verified.
