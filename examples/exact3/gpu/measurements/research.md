# Measurements experiment

[observed] The first slice compares the single-bar decision with judge_by
from the pinned path module. The 74 cases include both sets of thresholds,
adjacent binary64 values, missing pairs, nonpositive and nonfinite times
and seeded pairs. Changing strict greater-than to inclusive failed eight
cases. The local macOS SDK initially failed to link with lld 21
(`unknown target arm64e.x1-macos`). The runner selects Xcode ld in scratch
for native test links. No compiler changes.

## Admission records

[observed] The path modules have two real consumers. The driver copies
the GPU workspace, appends the original inline tests without any changes
to the adapter and preserves frame_bar_tests.rs. The module's 15 tests,
Vulkan's 46 and Metal's 17 include overlapping cases. Both stock and
adapted runs passed. A separate capture pass logs calls made by the
tests, deduplicates full records, adds both phones and Metal, and runs
the pristine judge on all 134 inputs. Each K build compares every frame
line, every finding and every cold reading. The compressed fixture keeps
the original text, including tabs and malformed lines.

[observed] K uses a numbered bank of 24 slots per executor. The number of
rows and the presence of each slot detect duplicates independently of
arrival order. Whole cycles and a low half bit cover the 65-bit sum.
The two 32-bit products and carries avoid loss in the verdict. The ratio
rounds to binary64 before decimal formatting. The base 007 number and text
helpers supply decimal parsing and UTF-8. Local helpers implement fixed
precision formatting, whitespace splitting, ranking and diagnostics.
A join keeps the borrowed row slices and returned records local. Raw
integer record imports alone cannot express those signatures.

[observed] The threshold baseline in oracle/bench.csv alternates nine
pairs of separate optimized processes. Both count 100550 misses in
200000 calls. Median time was 375000 ns Rust and 552542 ns K, with
2080 KiB peak RSS each. K includes a library call. Rust can inline and
remove temporary vectors. This shared-machine sample measures neither
the full parser nor adoption parity.

[inferred] Unread diagnostics on malformed counter text need more work.
Rust Debug escapes additional Unicode characters. The public Work enum
also permits manually supplied u128 counts beyond the 65-bit record
domain. The adapter currently represents only the record domain.
Admission errors preserve the rejected launch line but some other
Rust assertion diagnostics are collapsed to the offending line.
