# Web shapes lane report

Keep shipping Rust. The full pre-change and post-change regression
checks passed on 3214567e. Both Cargo suites still fail on stock.
All three partial rows gained K behavior. None qualified for promotion.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 0–1 | None | 0 | 0 |
| 2 | Complete source | 2 | 949 |
| 2 | Partial source | 3 | 1,520 |
| 2 | Replayed Rust tests | 3 | 691 |
| 3–4 | None | 0 | 0 |
| Total | All assigned rows | 8 | 3,160 |

## Ownership changes

* shapes.rs now uses K for action/body interning, runtime publication
  order and the ancestry walk through nested lists, tabs and visit stacks.
  The host lends the plan projection and retains opaque state bytes.
* markup-row.rs now uses a single K index for (site, source). Rust
  holds the parsed documents so it can return borrowed references.
* markup.rs now asks K to select link services, resolve authority-free
  lowercase contact paths, trim hrefs, pack flags and write CSS values.
  The host still calls url::Url for general references.

The changes are experimental. [The index benchmark](index128.json)
measured 54.614 times the shipping Rust time at the paired median.
The current implementation reconstructs the index from
a snapshot on each request. The representation still needs profiling and optimization.

## Reproduction

Compiler 3214567e, Exact3 fa6a2bcc and rustc 1.100.1. The full check
ran before the changes at f225b6fc17 and after them at 1cfd411117.
An earlier [clean checkout](oracle/clean-check.json) at 1c46758e21 ran
`./check.sh check` successfully. The join now includes events,
active, hooks and controls, in addition to chunks, bindings, sanitize
and shapes. The update through 9103dc16d5 also needs the Markdown
field exports. The group copies that module unchanged and checks each
import against the dependency. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
maps the audit findings to checks.

The Rust capture passed 22 library cases and eight markup cases.
Its 23,657 calls yielded 3,554 distinct rows before edge fixtures.
The regenerated corpus matched the committed vectors byte for byte.
All 18 generated input families passed one million comparisons each,
including 743,092 invalid UTF-8 inputs. The baked row projection passed
a separate million comparisons. Each of the four new families passed
one million generated steps. They cover body interning and runtime,
list ancestry, document insertion and lookup, and piece decisions
including both IEEE style inputs. The ancestry oracle uses the original
Rust method with synthetic plan accessors. The document index checks
use nested Rust maps. Full documents still use stock Rust parsing.

| Check | Shapes | Baked projection |
|---|---:|---:|
| Native O3, ASan/UBSan and Pilot, each | 4,967 | 194 |
| Wasm vectors | 4,761 | 192 |
| Lean approved sites, each native and Wasm | 1,954 / 3,026 | 526 / 744 |
| Sampled edits | 830 | 40 |
| Direct refusals | 781 | 32 |
| Supplemental refusals | 26 | 8 |
| Documented equivalences | 23 | 0 |

The replay also runs with no Rust tree. The joined Wasm unit passed
all 4,761 shapes vectors. The native checks covered 90 chunk ratchets,
302 style IDs and 906 printer comparisons. Both sibling bypasses were
caught. All 60 operations rejected a bypass, an early return and a
substituted stock answer, including cases where K ran and the answer
bytes still matched. All three original factory faults were refused.
The mutation sweep refreshed ancestry, index, links and writer
and verified unchanged samples at their recorded pins. Each of the
four older timeouts failed an independent probe. The supplemental suite
passed 22 tests on the unchanged code. No survivor remains unexplained.

The Wasm JSON cases now cover 4,095, 4,096 and 4,097 bytes. The native
bridge also accepts larger tapes. The complete writers page long
lists and closure drafts. Windows across 2^32, two-token replay and
the 16,384-token switch exercise the cursor and concatenation. These
tests did not materialize a 4 GiB string. Single metadata loans and
several partial readers still have u32 limits.

## Integration

The focused 9 + 8 cases recorded 3,962 K returns and as many first
reads in the two complete rows, plus 543 calls to operations 66–70.
The focused cases consumed 56 index, 38 ancestry and 90 piece replies.
The positive projection case consumed five document index replies.
Restoring both stock bodies passed all 17 cases and correctly failed
the ownership check. The four assigned row tests stop at admission.
An extra built application passed the positive projection probe with
two keys and repeated Markdown. Neither unfiltered suite exercised
the baked projection.

| Suite | Passed | Failed | Ignored | Reproduced on stock |
|---|---:|---:|---:|---:|
| exact-static-web | 1,041 | 43 | 250 | 43 |
| exact-web-routes-check | 86 | 5 | 21 | 5 |

The full web run recorded 14,339 index calls, 738 ancestry calls
and 889 piece calls. Each call had one first read. The dependent
recorded 279 index calls and reads. Removing calls or reads for
each new operation failed all six negative controls. All 17
assigned cases passed in the unfiltered suite. The complete rows recorded 409,412
returns and first reads in web and 8,449 in routes. Removing reads independently for
each of the eleven operations failed the gate every time. The web library
passed 455 with 117 ignored. The two full Cargo jobs exited 101.
The failures include missing playwright-core, publication bytes,
script budgets, style syntax and route fixtures. Stock retries matched
every failing name, panic location and first diagnostic line. The
regression gate passed. Integration remains blocked. See
[evidence.json](evidence.json), [dependencies.json](dependencies.json)
and [failure logs](oracle/failures).

## Remaining ownership

K drives the callback order, guarded expressions, slot and style
decisions and output of component_factories.rs and view-arms.rs.
The host forwards external requests and applies the requested census
changes. The Rust tests embedded in the factories file stay Rust.

* shapes.rs needs expression evaluation, runtime binding IDs, slot
  selection, ownership and update projections. Mixed ranges span
  95 of 634 lines. The new index and key still share one u32 slice.
* markup-row.rs needs authored syntax with the original source map
  and plan identities. Rust obtains derive answers and stores syntax
  and document data. Shared cache decoding caps nesting at 64.
  Duplicate PlanBytes declarations require a separate K module.
  Mixed ranges span 226 of 589 lines.
* markup.rs needs binding and lowering facts and general URL resolution.
  The sanitizer admits invalid IPv6 hosts. The fetch URL service
  rejects authorities with userinfo that Rust markup accepts.
  Mixed ranges span 57 of 297 lines.

The three ownership probes and two fetch probes passed on all three
engines. The Rust URL control confirmed both differences. See
[BLOCKERS.md](BLOCKERS.md) for line ranges, limits and reproducers,
[NOTES.md](NOTES.md) for lead requests and [coverage.csv](coverage.csv)
for individual statuses.

## Comparison with Rust

In nine alternating pairs, the integrated median K/Rust time ratio
was 1.079. The second and eighth ratios were 0.889 and 1.273.
Median peak RSS was 109,756,416 bytes with K and 109,723,648 with
stock Rust. This Cargo test workload includes startup. It leaves
parity unresolved. See [pages.json](pages.json) for the paired runs.

Earlier section medians on this compiler were 1.368 for declarations, 1.040 for arms, 3.042
for factories, 7.687 for typed rows and 3.565 for encoded rows. Wide
callbacks measured 0.730 against shipping Rust and 2.705 against the
compact Rust writer. [research.md](research.md) gives ranges, memory
and the differences between the two Rust controls. Keep Rust until
correctness, ownership and performance all qualify.

## Repository check

Both final `npm run check` attempts exceeded the 60-second budget
during the LLP reference check. The four commands passed separately.
They checked seven budget categories, all 22 cap tests, issue formatting
and 2,475 references in 337 LLP documents across 74,437 files. The
standalone reference check reported zero errors and zero unchecked
references. See [both timeouts and individual results](oracle/failures/npm-ownership.txt).
