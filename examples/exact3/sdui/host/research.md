# SDUI host experiment

## Role lookup

The reference is the unmodified Exact3 crate. The recorder runs the two
host fixture builders and mounts their frames, then checks every NodeKind
decoded by the wire crate. K groups the contiguous tags, with an explicit
exception for Each, PreviewCard and the two first-party kinds. The role is
a scalar with no heap or retained state. This checks lookup independently
of the core transaction. It cannot establish slot or rollback correctness.

The native linker on the first attempt rejected an SDK target named
arm64e.x1-macos. The local link path in check.sh uses the SDK's linker.
A deliberately incorrect Text role must fail by name on the replay.

The first seven alternating pairs for 1,000,000 lookups per side had
median 605,791 ns for Rust and 1,475,208 ns for K. Both use zero heap
per invocation by inspection. The shared driver retains twenty enum
values during timing. The K binding is an extra call and status check.
The host was shared and the Rust samples ranged from 602,750 to
1,839,250 ns. This is an inconclusive microbenchmark.

## Leaves

The byte format uses offset/length spans like the sdui/wire port, raw
f32 bits, and a seven-word row for each text run. The wire lane's tree
walk and proportional layout generate positions in K. The vector lane
owns record encoding and runtime validation. The 256-node AST bound
permits stack scratch, but this spends far more space on a single glyph
than the Rust implementation. Rust collects foreign arguments and copies
the returned spans into owned String/Vec fields. A storage failure or
trap cannot publish a partially assembled scene.

Initial integration preparation ran concurrently with a scratch rebuild.
The old Cargo process had discovered the manifest before build.rs was
present. It failed with `Undefined symbols for architecture arm64:
_laser_sh_leaf, _laser_sh_role, _laser_sh_sdv_decode` in math_and_diagram
and `_laser_sh_role` in widgets. The reproduction command serializes
installation and Cargo. The original host tests passed on that path.

Vendor files are unchanged. The join selects whole declarations referenced
by the lane or other selected declarations. The published base is snapshot
006, including libm. No copy of Directory or LayoutGraph is needed.
Single-owner value updates and deliberate publication after reservation
follow those examples. K source here has no dependency on the Rust tree.

## Projection and parsers

A 29-word node retains fields invisible to PRJ1, including slot generation,
the semantic tag and the hash of the chart series. The K commit plan
removes obsolete slots, sets quota, and emits ordered writes inside one
core turn. It uses a zeroed 65536-word direct index, trading 512 KiB per
commit for constant-time keyed lookups. The adapter supplies the borrowed
storage and calls CoreSession through the existing Rust API. There is no
K sub-arena transaction implementation at the initial merge base.

The original mark mutation survived because the chart vectors supplied
tags directly. Replay now exercises sh_mark too. Initial rejection log
was an unexpected success (15 passed, 0 failed, all three arms). A
second batch added u16 capacity cases, duplicate sinks, visibility,
nonfinite flags, empty overrides, a one-sector pie and a stale cancel.
The JSON encoder emits keys in the workspace's serde_json map order using
the vendored quoted string and shortest decimal routines.

Native parser replay uses xorshift seed 0x1222facecafe with mutations
of four harvested inputs. It verifies errors and successful output, with
a separate comparison against Rust libm 0.2.16 for trigonometry and pie
wire. On arm64 Darwin the initial sample had 2697 sine differences
(maximum 1 ULP), 2733 cosine differences (1 ULP), and 26146 tangent
differences (3 ULP). The K values matched libm on all 196608 inputs.
