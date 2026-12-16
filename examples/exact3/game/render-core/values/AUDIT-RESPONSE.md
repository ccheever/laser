# Renderer values audit response

The independent review at 9103dc16d5 confirmed the four source rows.
It found a reproducibility failure, gaps in the ownership notes and
missing projection-fault inputs. The audit reported no Rust/K mismatch
on its 52 additional inputs. The four sources remain complete and the
four original test files remain replayed under the review's stated
scope. [Coverage](coverage.csv) records the retained host responsibilities.

## C1 — joined manifest

The failure reproduced at 31a620780c. After staging only values,
`oracle/join.py` stopped on `AssertionError: game/render-core/src/baked.rs`.
The file has 32 newline characters. The parent counts a 33rd empty line.

[check.py](oracle/check.py) now validates all 128 Rust paths, group
ownership, absence of duplicate claims, kinds and both line-count
conventions. Values requires physical newline counts. Before the join
it translates the 10 keys and 8 values counts to the parent's convention
in a disposable renderer copy. Other fields are unchanged. The original
manifest passes on the copy. An intentionally incorrect 31-line claim
for baked.rs still fails. The [lead handoff](NOTES.md) identifies the
corresponding change for the shared runner outside this group's scope.

## C2 and G4 — audit host

The reviewer reported missing wasm-ld and allocator-api2 0.2.22 in the
Linux offline cache. The check still builds both Wasm modules and
requires offline, locked Cargo tests. The macOS results in
[evidence.json](evidence.json) are separate from the reviewer's Linux
verification of native parity. No substitute for Wasm is used.

## G1 — component identity

`looks.rs` now names the checked literals. The defining macro belongs to
the store crate. K stores component ID 0x13b3f5afa0862d1c, list ID
0xffc28d752b99bd39 and index zero. The overlay binds the constants for
Rust's trait. The place and list vectors compare the constants, class,
names and cardinalities against the unmodified macro expansion. The
adapter also checks the runtime list header before publishing references.

## G2 — Rust view facade

`view.rs` now names phase, size, viewport, virtual_size, matrix,
camera_translation, snapping, of and screen. Rust selects the defaults
when the optional pixel row is absent and retains the borrowed matrix,
lens panic text and constructor signatures. The still-view constructor
uses rc_view_build. The separate rc_view_math_of helper is exercised
only by K replay. The screen constructor uses the schedule group's
rc_screen_matrix. Rust also splices borrowed strings and vertex-list
arguments into the refusal output and transports the panic and sink.

The [probe](oracle/probe.rs) compares all seven accessors on still,
screen, snapped and unsnapped pixel views against the Rust modules.
It now includes the actual screen-matrix implementation from both
workspaces. All 11 values calls and this additional schedule call
must be observed, and each must fail a bypass and a corrupted-result
control. This also covers the reviewer's discarded-mirror-result seed.

## G3 — projection fault coverage

[seeded.rs](oracle/seeded.rs) compiles the pinned Rust view module with
test configuration and debug assertions enabled. It records three
ordinary requests and the corresponding faults. Every pair must differ
before it can become a vector. The [K replay](oracle/replay.lsrk) checks
all 26 words, including signed zero, on all four execution modes.
The directed controls disable the depth substitution, zero addition
and signed-shift preservation independently.

## Mutation coverage and limits

* The redundant six-bit shift mask from reviewer edit 8 was removed.
  K masks u64 shift counts. The new mask test covers 63 and 64 in both
  words plus the last valid and first invalid discriminants, 124 and 125.
  The tag table checks all 125 variants. A directed edit changes the
  word boundary to 32.
* The longest catalog row is E0278 at 255 bytes. The Rust generator
  supplies maximum-width numeric arguments for every declaration,
  including seven-argument calls, signed extrema and a negative
  subnormal. The largest rendered scratch output is 311 bytes out
  of 512. The replay tests exact capacity and one byte short. Reducing
  the adapter's buffer to 310 also failed the capacity check.
* All seven files were resampled because the shared replay and vectors
  changed. The focused Wasm pass rejected 250 of 251 edits. The complete
  replay accepted only the [equivalent byte-16 comparison](mutation-survivors.tsv).
  There were no timeouts. The [receipt](oracle/sweeps.json) covers the
  compiler, both sets of test sources, committed vectors, runner and
  every vendored K file. The default check rejects stale receipts.
* The three base files match snapshot 007 byte for byte. The lead's
  shader_fns.lsrk differs from the upstream math file. The values unit
  imports only gm_select from it and its body is identical. The lead
  has the details in NOTES.md. No values input is a text parser or
  decoder. The receipt encoder sends the entire borrowed payload.

## Verification from a clean archive

The complete standalone check passed on macOS arm64 from a git archive
of 1d9d44f615 with Laser 3214567e49a7 and rustc 1.100.1. The check left
all 76,862 archived files unchanged. A separate cold build produced both
K targets with RUST_TREE, EXACT3_BASE and LANE_ROOT unset.

| Check | Result |
|---|---|
| Lean on native64 and wasm32, each | 609 of 802 sites approved in values and 2,236 of 2,998 in the join. The other 193 and 762 sites retain runtime checks |
| Rust comparison | 1,426 matching vectors and 29 passing tests on each of three native configurations and Wasm |
| Directed mutations | All 34 refused, including the three projection changes and the mask boundary |
| Original suites | 38 programs. 500 render-core and 236 exact-game-2d passed, with eight and two ignored respectively |
| Serial replay | 30 cases reached joined K. 29 called values directly. The shader length-band case used other groups. Ten device opens and zero skipped readbacks |
| Each profile | 120 diagnostics, 90 view panics, four accessor cases and 25 sink outcomes matched |
| Adapter controls | All 12 bypasses and 12 altered results were detected |

The [evidence](evidence.json) was checked against the freshly generated
vectors, compiler reports, joined source, static library and per-case
call traces. The [projection comparison](research.md#independent-audit-follow-up)
still favors shipping Rust. The shared manifest change for the lead
and the unavailable Linux rerun are the remaining integration limits.
