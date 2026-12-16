# SVG group handoff

The six assigned source files cover 1,082 Rust lines. All six have
complete SVG implementations at rung 3. No files stop at rungs 1
or 2 and none have independent rung 4 review. No separate test
file was assigned. See [coverage.csv](coverage.csv), the
[interface](README.md) and [lead notes](NOTES.md).

## Checks

The [group run](evidence.json) uses Exact3 fa6a2bcc, K 3214567e
and rustc 1.100.1. The full joined library verified with Lean on
native64 and wasm32. Each target had 8,640 approved sites and
3,936 residual checks. A build with a missing Rust tree reproduced
the joined source, static archive and Wasm byte for byte.

| Check | Result |
|---|---|
| Fixed Rust and overlay outputs | 2,082 identical records |
| K replay | 101 passed on each of O3, ASan with UBSan, Pilot and Node Wasm |
| Generated inputs | 1 million each for 15 grammars plus shapes and diagonals |
| Additional typed inputs | 1 million each for dashes, origins and filter arguments |
| Seeded changes | 101 of 101 refused |
| Four refreshed [mutation sweeps](oracle/sweep.json) | 152 of 157 refused, 5 [equivalent](mutation-survivors.tsv), 0 timeouts |
| Bypassed bindings | 55 of 55 detected |
| Unmodified exact-kernel-style tests | 153 passed on stock and 153 with K |
| Unmodified exact-svg-file tests | 30 passed on stock and 30 with K |

The [benchmark](baseline.json) measured nine paired samples.
Transform-origin parsing and CSS took 37.64% longer through K,
with median peak RSS of 2.25 MiB versus 1.50 MiB for Rust.
Ordered fallbacks took 9.49% less time with 1.50 MiB for each.
The Rust control varied considerably. See [research.md](research.md)
for raw count interpretation, earlier failures and limitations.

The repository check passed all 22 cap tests, issue formatting
and validation of 2,475 references in 337 LLP documents and
the surrounding source tree.

## Resolved checks

The early focused benchmark reported LSR0102 for KsBlockTactic,
ks_trim_start and ks_space. Selecting position_try before computing
dependencies fixed the build. The first RSS measurement inherited
the driver peak of 40550400 bytes. The recorded measurements use
the child peak. The first standalone check reported
`KeyError: 'vectors'` when reading the summary before harvest.
The valid run records the stock vectors before comparing counts.

The first final sweep wrapper stopped with the following output.

    kmutate: svg/origin_value.lsrk: 37 seeded, 35 refused, 0 timed out, 2 SURVIVED
    subprocess.CalledProcessError: ... returned non-zero exit status 1.

The refreshed check requires the expected process status, complete
row counts and exact survivor expressions for each file.

## Blocker and next action

The parent check stops at oracle/shared.py line 70 with the
following output.

    assert requested.pop((name,p))==item['kind']
    KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')

The lead owns SEAMS.tsv. Refresh the waiting lists, adopt empty
entries and recompute totals as described in NOTES.md before the
combined style check. The SVG check runs the full production join
with a group-only Rust overlay. Other style owners still supply
property reads, environment and comparison substitution, authored
color services, appearance and effects linking. Rust owns the API
mirrors and their buffers. This is group evidence only. No compiler
blocker remains in the assigned files.
