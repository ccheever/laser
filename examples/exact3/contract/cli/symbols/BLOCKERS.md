# What still needs the upstream owners

Each count below is the physical line count of an unfinished Rust file,
including the parts that already have a differential comparison. The
ledger includes one extra final segment per file. The examples under
repro/ run as dependency checks in the whole gate. They show why a
missing input cannot be synthesized from the current rows. None is a
compiler crash.

| Rust file | Lines | Capability still needed | Minimal K example |
| --- | ---: | --- | --- |
| src/symbols.rs | 1,322 | A driver transaction that lends the authored and expanded document for the same revision, including effects and diagnostics. | repro/symbols.lsrk |
| tests/it/visible_fields.rs | 630 | An executable plan from cli_compile for Runner::boot and the field assertions. | repro/visible_fields.lsrk |
| src/symbols/hints.rs | 376 | Authored handler ancestry from the expansion producer, including parent use sites and lexical shadows. | repro/hints.lsrk |
| src/symbols/types.rs | 243 | The occurrence and scope to checked member type mapping for a sealed root. | repro/types.lsrk |
| src/symbols/partial.rs | 223 | check_declarations on a new root after applying an exclusion. | repro/partial.lsrk |

The integrated driver now supplies cli_compile and cli_compile_path_source_all.
The field witness runs both. They request stages 12 and 11 respectively,
with no published plan. The graph witness calls cli_load_partial_with_sources
and cli_read_all_in. Both request the authored walk. The graph selector
cli_graph_check_source_types chooses which check to request. The actual
checked rows still require a producer. Command has only its assignment ledger.
See NOTES.md for the exact handoff. The Rust loader still reaches the
filesystem through read_to_string and canonicalize. Source positions use
the Rust Sources path table. The diagnostic text producer still supplies
CompileError::to_json. No reviewer was convened under the lane brief.

## Binding limit

The adapter grows the destination up to u32::MAX. The packet format has
32-bit offsets and still requires a whole input and output to fit in one
loan. Larger graphs, or a single field needing multiple loans, need a
segmented continuation in the producer and writer. Rust's packing checks
can panic outside that range. The tests establish agreement on bounded
inputs. They do not qualify a production replacement or establish behavior
for graphs over 4 GiB. The helper probes have no floating-point arguments.

## Stock failures

The initial stock debug test binary terminated in stack_depth with
`fatal runtime error: stack overflow, aborting`. See oracle/unoptimized.log.gz.
The paired full runs use the emit group's Cargo test configuration for the
four compiler packages. Keep the original test assertions intact.

Two failures in the assigned module remain on stock and in the focused adapter
run. At visible_fields.rs:626, a placeholder styling refusal expected by
`a_placeholder_part_colours_a_text_field_and_nothing_else` returned an Ok plan.
At line 46, `rows_on_any_arm_make_the_field_bare_even_when_cleared` failed
to boot with `unrepresented style alternative for style.background_image`.
See the compressed Cargo logs in oracle/. These failures prevent a clean
rung 3, even before accounting for the bodies still executed by Rust.

Both complete Cargo runs returned 101. Each had 116 failures including
those two field failures. No named test changed outcome between runs.
The remaining 114 failures are outside the assigned modules. The complete
failure lists and command lines are in evidence.json. The logs retain
the assertions and diagnostic output.

## Friction

The generated K replay initially used four spaces alongside tab-indented
source. The error was `mixed indentation. Use one tab or two spaces per
level throughout the file`. Emit one tab per level. Keep spaces inside byte
literals escaped so indentation normalization never changes a fixture.

The first generated Rust packet put the count placeholder at word zero.
All ten arm comparisons failed with `pilot: Ok(0)` and both native results
zero. Use editor at word zero, count at word one. The public graph oracle
caught the error before adding the rest of the projections. A shared typed
packet builder would make field order easier to check. This is a harness
issue and needs no language change.

The first message scanner used `text.eq_at(i,tag)` on a short suffix
and hit BoundsTrap. The guarded form checks `text.len-i>=tag.len`
first. A nontrapping starts-with predicate on a borrowed suffix would
avoid spelling the guard repeatedly. A fixed case now ends at the
marker exactly.

No unresolved compiler rejection. No compiler changes requested.

## Repository checks

The combined npm run check still exceeded its 60-second budget after
the integration merge. It passed all seven budget categories before
timing out in caps tests. Running the other gates separately passed
22 of 22 caps tests, issue formatting and ref-check on 337 documents
and 2,475 references in 74,470 files.
