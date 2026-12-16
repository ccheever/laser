# Session sources

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 2 | 3 | 810 | authored.rs and provenance.rs partial, pinned_sources.rs replayed |
| 1 | 1 | 137 | style_origins.rs replayed through native K style |
| 0 | 1 | 180 | style_cost.rs untouched |
| Total | 5 | 1,127 | Two partial, two replayed, one untouched |

No source file is complete. Neither of the two source rows advanced in
rung. The style origin test row rose from untouched to replayed after
all five unmodified cases made successful K calls. Its fixture uses
exact-style directly. It has no three-arm differential in this group.

## Shared types

Worked on authored.rs first. K consumes the shared source path, ranked
index, snapshot and shift capture. It owns raw path storage, both graph
digests, selected design rank, publication label, shift bytes, delta
and revision handles. K binds the held identity slot across revert. It now stores the path
and graph together, chooses the buffer to grow on refusal, builds the
ordered local import map and formats source diagnostics. One million
local import results matched Rust including the raw path spellings.
For provenance.rs the shared reader controls all twelve requests.
K validates column presence and path chains and formats positions.

## Evidence

* The standalone K library passed Lean verification with 305 approved
  sites and 226 residual sites on each target. The separate native
  style library has 1,488 approved sites and 869 residual sites.
* 256 Rust observations matched. All 273 source tests passed on native
  O3, ASan/UBSan, Pilot and wasm32. The earlier sources and shared subset passed
  318 on each, plus 49 descriptor round trips and ABI checks. Adding
  archive and history gave 736 passing tests on each target.
* One million generated iterations, 10,000 path operations and 1,029
  range cases for each arithmetic policy matched. The checked build
  matched 527 panics. All 35 skipped entries and 35 changed answers
  failed their adapter probes.
* The baseline rejected all 59 explicit mutations. Its K-only run
  with the Rust checkout unavailable passed all 270 original tests.
  The catalog sweep rejected eight more mutations.
* The per-file mutation sample refused 24 of 25. One equivalent column
  flag survived. See mutation-survivors.tsv and the initial misses
  recorded in research.md.
* The 11-pair baseline shows a median paired slowdown of 102.3 percent
  for Shift::range and 1.5 MiB process peak RSS on each side.

## Package comparison

After merging 31a620780c, the default `./check.sh` passed the comparison.
Stock and linked exact-session each had 432 passes, 11 failures and
73 ignored tests, with identical failing names and exit 101.
Both exact-session-host-engine runs passed all 14 tests. A separate
linked replay passed all six pinned and style cases. The full failure
output and per-case K entry names are in sources/evidence.json. The
repository check also passed. No rung 3 or rung 4 credit is claimed.

## Blockers

* The stock failures cover ambiguous badge selections, Notes counts
  and CLI walks, the fixture census, a launcher lookup, record_cli
  and three seeded explanation cases. Rung 3 requires a passing suite.

* Authored source discovery, compiler errors, syntax visitors and the
  borrowable held Identity payload need the providers in NOTES.md. The
  graph still requires single u32-sized loans and Unix path operations.
* Provenance needs typed engine results and their live generation.
  Rust still clones Detail and projects engine data.
* The three ignored style_cost cases depend on macOS proc_pid_rusage.
  They are compiled out on this Linux host.
* At 9103dc16d5 the all-group joined and k-only checks stopped at
  `vendor/contract/syntax/members/test_steps.lsrk`. The editing subset
  stopped at `vendor/forma/edit/packet.lsrk`. Both mismatches are outside
  sources. The group join resolves the cross-module arena loan in scratch
  to accommodate the lead's Wasm stack option.
