# Web shapes lane report

Keep shipping Rust. The join failure in the audit of aa4e82d684 is
fixed. The checks now distinguish a regression against Rust from a
failing integration suite. No row qualifies for rung 3.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 0–1 | None | 0 | 0 |
| 2 | Complete source | 2 | 949 |
| 2 | Partial source | 3 | 1,520 |
| 2 | Replayed Rust tests | 3 | 691 |
| 3–4 | None | 0 | 0 |
| Total | All assigned rows | 8 | 3,160 |

## Reproduction

Compiler 3214567e, Exact3 fa6a2bcc and rustc 1.100.1. The
[clean checkout](oracle/clean-check.json) at 1c46758e21 ran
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
a separate million comparisons.

| Check | Shapes | Baked projection |
|---|---:|---:|
| Native O3, ASan/UBSan and Pilot, each | 4,699 | 194 |
| Wasm vectors | 4,533 | 192 |
| Lean approved sites, each native and Wasm | 1,830 / 2,758 | 526 / 744 |
| Sampled edits | 750 | 40 |
| Direct refusals | 710 | 32 |
| Supplemental refusals | 19 | 8 |
| Documented equivalences | 21 | 0 |

The replay also runs with no Rust tree. The joined Wasm unit passed
all 4,533 shapes vectors. The native checks covered 90 chunk ratchets,
302 style IDs and 906 printer comparisons. Both sibling bypasses were
caught. All 57 operations rejected a bypass, an early return and a
substituted stock answer, including cases where K ran and the answer
bytes still matched. All three original factory faults were refused.
The audit refreshed the samples for segments, writer and literal_data
and verified unchanged samples at their recorded pins. No survivor
remains unexplained.

The Wasm JSON cases now cover 4,095, 4,096 and 4,097 bytes. The native
bridge also accepts larger tapes. The complete writers page long
lists and closure drafts. Windows across 2^32, two-token replay and
the 16,384-token switch exercise the cursor and concatenation. These
tests did not materialize a 4 GiB string. Single metadata loans and
several partial readers still have u32 limits.

## Integration

The focused 9 + 8 cases recorded 3,962 K returns and as many first
reads in the two complete rows, plus 543 calls to operations 66–70.
Restoring both stock bodies passed all 17 cases and correctly failed
the ownership check. The four assigned row tests stop at admission.
An extra built application passed the positive projection probe with
two keys and repeated Markdown. Neither unfiltered suite exercised
the baked projection.

| Suite | Passed | Failed | Ignored | Reproduced on stock |
|---|---:|---:|---:|---:|
| exact-static-web | 1,041 | 43 | 250 | 43 |
| exact-web-routes-check | 86 | 5 | 21 | 5 |

The rerun with the updated Markdown exports also exited 0. All 17
assigned cases passed in the unfiltered suite. Web recorded 409,412
returns and first reads, routes 8,449. Removing reads independently for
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
  selection, list ancestry, ownership and update projections.
* markup-row.rs needs authored syntax with the original source map
  and plan identities. Rust obtains derive answers and stores syntax
  and document data. Shared cache decoding caps nesting at 64.
  Duplicate PlanBytes declarations require a separate K module.
* markup.rs needs binding and lowering facts and general URL resolution.
  The sanitizer admits invalid IPv6 hosts. The fetch URL service
  rejects authorities with userinfo that Rust markup accepts.

The three ownership probes and two fetch probes passed on all three
engines. The Rust URL control confirmed both differences. See
[BLOCKERS.md](BLOCKERS.md) for line ranges, limits and reproducers,
[NOTES.md](NOTES.md) for lead requests and [coverage.csv](coverage.csv)
for individual statuses.

## Comparison with Rust

In nine alternating pairs, the integrated median K/Rust time ratio
was 1.015. The second and eighth ratios were 0.936 and 1.159.
Median peak RSS was 110,264,320 bytes with K and 109,445,120 with
stock Rust. This Cargo test workload includes startup. It leaves
parity unresolved. See [pages.json](pages.json) for the paired runs.

Section medians were 1.368 for declarations, 1.040 for arms, 3.042
for factories, 7.687 for typed rows and 3.565 for encoded rows. Wide
callbacks measured 0.730 against shipping Rust and 2.705 against the
compact Rust writer. [research.md](research.md) gives ranges, memory
and the differences between the two Rust controls. Keep Rust until
correctness, ownership and performance all qualify.

## Repository check

The final `npm run check` passed in 47.91 seconds. It verified seven
budget categories, all 22 cap tests, issue formatting and 2,475 references
in 337 LLP documents across 74,424 files. Earlier runs exceeded the
60-second budget. All four parts also passed separately. See the
[initial timeouts](oracle/failures/npm-aa4e82d684.txt) and the
[later timeout and separate checks](oracle/failures/npm-f4a3f02618.txt).
