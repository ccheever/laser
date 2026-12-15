# Environment and cell lengths

[observed] A first round of 1,510 stock examples gave 19 passes and

```text
FAIL test_ks_environment_640: pilot=Ok(0) arm1=test_ks_environment_640 0 0 arm2=test_ks_environment_640 0 0
```

Four negative radius cases exposed a missing policy. A scratch adapter
run reused the old archive and repeated the four mismatches. Rebuilding
with the corrected policy cleared them. A subsequent overlay replay of
3,628 cases distinguished all 26 skipped environment calls.

[observed] The initial 40-change sweeps rejected 35 changes in env and
29 in cells. Additional inputs cover the 256 wire kinds with indices on
both sides of the upper bound and both link states, invalid safe area
edges, signed zero, calc and comparison values. The second sweeps
rejected 40 and 39. The remaining bare-unit case is equivalent as
explained in mutation-survivors.tsv.

[observed] The first standalone run unexpectedly accepted a lower clamp.

```text
RuntimeError: laser test .../fault_narrow.lsrk --json returned 0
{"ok":true,"passed":48,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":4215.562}
```

The extreme values had the same saturated result. New cases include
both signs of 65,536, 65,537 and 33,554,430. The 3,804 stock vectors
now distinguish all 27 explicit changes. The standalone run passed
335 joined tests on all three native test arms and in Wasm. Stock
and integrated results matched for 153 style and 30 SVG tests. All
64 skipped bindings changed the result or failed their example.

[observed] Libm ceil and platform ceil agreed on the tested finite
operands. The separate generated-input test compares one million
combinations per entry. It runs with the optimized library. These
results leave the snapshot, publication, calculation and row ownership
gaps described in NOTES.md. The group remains partial.
