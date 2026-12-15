# Game core content report

The lane has integrated K behavior in all nine assigned rows. Four of
the five source files still require Rust for part of their behavior.
The complete source file is authoring/command_value.rs. The group is
blocked on the remaining generic and cross-group interfaces below.

## Coverage by highest evidence

| Rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3720 |
| 4 | 0 | 0 |

Rung 3 covers only the runtime behavior named in coverage.csv and
README.md. The totals do not imply that K owns all the lines.

| Status | Files | Assigned Rust lines |
|---|---:|---:|
| Complete source | 1 | 149 |
| Partial source | 4 | 1757 |
| Replayed tests | 3 | 1284 |
| Partial tests | 1 | 530 |

## Evidence

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1,
Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede. The successful
./check.sh writes evidence.json. The production join also builds with
./check.sh build without the Rust checkout.

* Native64 and wasm32 passed Lean and release builds. Each has 1890
  approved sites and 1531 residual. The 140-source game core aggregate
  passed ../check.sh build on both targets with 4870 of 8962 approved.
* 430/430 optimized, sanitized and Pilot cases passed. The isolated
  bounds suite passed 2/2 with one overlapping case. The checks refused
  77 targeted mutations and two isolated guard removals. The earlier
  kmutate samples and new tests for surviving edits are in research.md.
* All 418 recorded rows matched byte for byte. All 16384 additional
  native decimal comparisons and 108 Wasm calls passed.
* Unchanged Cargo tests passed through runtime bindings. Core passed
  887 with 19 ignored. The real dependent exact-game-scene passed 127
  with 2 ignored. No failures. All 55 assigned cases passed. The trace
  observed K on 18/19 content, 27/27 initializers, 4/4 bake and 5/5 rows.
* The offline repository gate passed 22/22 budget tests, issue checks
  and 1637 references across 24864 files. Local ledger validation checked
  each path, line count, trace, unchanged test source and vector hash.
* ./check.sh bench produced nine checksum-matched pairs for 20000 hashes
  per side. Medians were Rust 24.51 ms and K 25.83 ms. Combined process
  peak RSS was 10752 KiB. See oracle/baseline-2f0700f0.txt.

## Remaining work and blockers

1. K cannot accept the open set of typed maker, resolver and deferred
   setup callbacks. Rust retains generic invocation, session and history
   roots, world publication and debug fault effects. The separate K
   session covers closed plans and u32 publication at rung 2.
2. Erased resource and look row values require typed Data codecs,
   downcasts, cloning and reference-counted lifetimes. K selects the
   provider, slot and refusal. Rust owns arbitrary typed values.
3. Authored and Listing traits, type reflection and derived metadata
   still construct the initial description and bake constants in Rust.
   Generated closed-game K descriptors and hook tables would let K own
   those interfaces. See BLOCKERS.md for the probes.
4. The no-content checkpoint case in tests/content.rs exercises no
   content-group entry. Its setup and checkpoint behavior belongs to
   other groups. It is the only assigned case without a runtime K call.
5. The separate aggregate ledger command stops before Content with
   `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
   Delivery's older receipt needs renewal for the combined ledger.
   The earlier Tree and Pose signature mismatch is fixed upstream.

## Earlier failures and process deviation

The initial Bun mismatch, missing Cargo search paths, Wasm __multi3
link error, command punctuation mutation escape, adapter E0425 and
E0308, earlier rejected compiler-pin comparisons and stale native
archive are recorded in research.md and BLOCKERS.md. Their replacement
checks passed on the current pin. The check driver isolates the compiler
cache. No compiler edits, pushes or installs were made.

The first npm run check triggered an automatic npm version GET to
registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm runs used offline mode with the notifier disabled.
