# Session sources

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 2 | 3 | 810 | authored.rs and provenance.rs partial, pinned_sources.rs replayed |
| 1 | 1 | 137 | style_origins.rs replayed through native K style |
| 0 | 1 | 180 | style_cost.rs untouched |
| Total | 5 | 1,127 | Two partial, two replayed, one untouched |

No rows advanced this pass. Both implementation files still depend
on live foreign objects. The style origin tests already ran through
native K style and have no three-arm differential in this group.

## What moved into K

For authored.rs the source store now checks graph and path capacities
before changing either, reports which loan to grow, rejects a conflicting
path and updates the design rank and both revisions on edit. K builds
the local import map as sorted typed rows and formats five source
diagnostics. Rust converts the map to the public BTreeMap.

For provenance.rs K opens and admits each of the twelve requests
in one call. It stores enclosing callers in typed rows with a path
range and the original coordinates and discards the whole prefix
on invalid UTF-8. The Rust host now supplies each caller directly
from the engine iterator.

## Evidence

* The standalone K library passed Lean verification with 312 approved
  sites and 229 residual sites on each target. The separate native
  style library has 1,488 approved sites and 869 residual sites.
* 256 Rust observations matched. All 275 source tests passed on native
  O3, ASan/UBSan, Pilot and wasm32. The sources and shared subset passed
  323 on each, plus 49 descriptor round trips and ABI checks. Adding
  archive and history gave 741 passing tests on each target.
* One million generated iterations compared imports, paths, caller
  chains, reader queries and shifts. 10,000 additional path operations
  and 1,029 range cases per arithmetic policy matched. The checked
  build matched 527 panics.
* All 33 skipped entries and 33 changed answers failed their adapter
  probes. In two extra controls the adapter called K and returned the
  Rust answer for local imports or enclosing callers. Both failed the
  sensitivity check. These two explicit substitutions cover the new
  collections. Other entries have the omission and changed-value tests.
* The baseline rejected all 59 explicit mutations and 24 of 25 sampled
  mutations. The equivalent column flag is in mutation-survivors.tsv.
  The two additional sweeps rejected all 16 sampled changes. The final
  K-only run with the Rust tree unavailable passed all 275 source tests.

## Timing

Eleven pairs of 100,000 Shift::range calls gave medians of 25.15 ms
for Rust and 66.86 ms for K. The median paired slowdown was 172.5
percent. Whole-process peak resident sizes were 2.25 MiB for Rust
and 1.5 MiB for K on this shared machine.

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

The minimal examples are in the group's repro directory. held.lsrk
shows the 687-line authored.rs borrow limitation. engine.lsrk shows
the live callback limitation for the 102-line provenance.rs file.
instructions.lsrk shows the input required by the 180-line macOS
measurement file. These are whole-file counts.
