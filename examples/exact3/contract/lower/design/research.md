# Contract lowering, design

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

Group supplement to LLP 0042#how-the-work-is-organized. Scope and
constraints follow the lead PLAN and the working-set studies
LLP 0041#decision and LLP 0041.004#one-decision-before-verification.
The assignment excludes independent reviewers. Astra, Fable and Neon
seats are open.

## Package diagnostics

The named workload is 10,000 repetitions of five unband inputs. Compare
the median of 13 alternating paired elapsed-time ratios, report range
and a second Rust sample as a noise control. Each arm returns a fresh
String and checks outputs before timing. K uses the generated ABI with
UTF-8 validation, a zeroed destination and a checked String conversion.
Rust takes a validated str. Measure peak process RSS separately. A noisy
tie gives no evidence of parity. Keep shipping Rust.

[observed] The scalar inverse packs source index and line in a u64.
UTF-8 text is validated by shared base 006. A digit run can exceed u32
even though each in-band line fits. Saturating at the exclusive bound
preserves those bytes and still consumes all digits. The caller supplies
the maximum length, and K never needs a second allocation. Explicit
edit arguments and a checked output prefix fit this API. No language
change proposed.

[observed] On arm64 the first 13 [pairs](oracle/bench.csv) gave a median
K/Rust ratio of 1.162 (range 0.861–1.356). Peak RSS was 2,621,440 bytes
for K and 2,637,824 for Rust, measured by time -l on the same executable.
The control varies substantially. No speed or memory win is established.
The original 99-vector set missed the removal of decimal saturation.
Input 4563402752 closes that hole. The enlarged 100-vector check rejects
all four sampled faults.
