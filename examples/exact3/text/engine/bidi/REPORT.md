# Text engine bidi group

All three assigned source files are complete at rung 3, covering 1,882
physical Rust lines. No files remain at rungs 0, 1 or 2 and no rung 4
review is claimed. There are no test files assigned to this group.
The previous group report already classified all three as complete.
This audit revisited each row and reconfirmed it after the changes.

| Rust file | Lines | K ownership |
| --- | ---: | --- |
| src/bidi.rs | 1,014 | Aligned paragraph columns, checkpoint work, status stack, isolate links, visual arrays and policy |
| src/linebreak/css.rs | 697 | Flow slots, source and style columns, visible UTF-8, segmentation requests and spans, break histories and restored offsets |
| src/bidi/sequence.rs | 171 | Gather, isolate continuation, budgeted resolution and scatter through borrowed shared rows |

All seven published interfaces are in use. Rust provides input conversion,
async dispatch, Shaper calls, external provider metadata and typed return
values in a scratch workspace. Shipping Rust is unchanged.

## Audit checks

1. The environment selected Laser 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25). Native64 and wasm32 each had 811 Lean approvals and 499 residual sites. Direction had 845 and 505, CSS had 886 and 505 respectively. This group uses no f32 arithmetic.
2. A git archive of the engine and published base snapshot at 9adc2088e0 passed the full check on macOS arm64. Fresh Rust recordings matched all 5,640 stored answers. All 117 cases passed on each of optimized native, checked native, Pilot and Wasm. Outputs stayed in scratch. Linux was not run.
3. With RUST_TREE unset, both targets and both native owners built. All three base files match snapshot 007 byte for byte.
4. Stock and staged exact-text passed 81 tests with seven initially ignored. Three additional release tests passed. Balance passed 3. The nine-group build also matched typeset on 12. The audit observed 39 required native returns and refused 39 missing witnesses. The negative build caught all 42 skips, 42 substituted refusals and 11 corrupted successful answers.
5. Each path occurs once in the coverage tables. The counts match wc -l. The parent inventory expects one extra field per file. See NOTES.md for the requested correction.
6. For each of resolve, resume, line, line_with_base, tailored, css_breaks and for_flow, one million seeded comparisons agreed. Three byte entry points each rejected one million malformed inputs. Native probes checked 1,616 results and 32 cancellations. Invalid bases and out-of-range visual lines were compared with stock panic behavior.
7. The full check rejected all 52 targeted mutations. The additional sample rejected 30 of 30 edits in the six changed K files. The four unchanged files retain 20 prior refusals at the same pin. See mutation-provenance.json for the exact revisions.

The repository gate exceeded 60 seconds. All four parts passed separately,
including 22 budget tests and 2,371 references. The baseline measured
47.21 ms median in Rust and 147.61 ms through the K adapter. Maximum
process RSS was 2,572,288 and 2,670,592 bytes respectively.

## Remaining limits

No assigned implementation waits on a shared type. The parent inventory
assertion still needs the lead's count change. The four full external
Unicode tests require EXACT_UCD_DIR, which was unavailable. The generated
owner binding caps individual slices at i32::MAX. ABI copies add linear
work outside the K charge count. The separate nine-group join verified
1,663 approved and 1,066 residual sites on each target. See BLOCKERS.md
for failures and research.md for the evidence limits.
