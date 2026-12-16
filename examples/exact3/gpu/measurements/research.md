# Measurements experiment

[observed] The first slice compares the single-bar decision with judge_by
from the pinned path module. The 74 cases include both sets of thresholds,
adjacent binary64 values, missing pairs, nonpositive and nonfinite times
and seeded pairs. Changing strict greater-than to inclusive failed eight
cases. The local macOS SDK initially failed to link with lld 21
(`unknown target arm64e.x1-macos`). The runner selects Xcode ld in scratch
for native test links. No compiler changes.
