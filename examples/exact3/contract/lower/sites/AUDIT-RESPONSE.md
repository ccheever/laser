# Contract lower sites audit response

The independent review of f871cbfb9 confirmed all three group rows
and reported five gaps. The regression inputs landed in 299cfb22d.
The fix and the expanded check are in 98b1d8081. The checks below run
as part of `./check.sh` unless a separate command is given.

## Findings and checks

| Finding | Change | Regression check |
|---|---|---|
| 1. M8, binary arity | Added a malformed postorder tree with a trailing leaf that masks the earlier underflow. | `test_cl_sites_binary_depth` checks both ternary and match at depth one and two. Changing the minimum depth to one now fails. |
| 2. M9, key isolation | The binding index preserves separate prop and event rows for a shared numeric ID. Duplicate writes update the row for their own kind. | `test_cl_sites_key_spaces` checks all eight output words for node 7, ID 0, spans 10 and 20. Rust binding vectors exercise both repeated writes and the prop-only case. Removing the kind check now fails. |
| 3. M4, leading delimiter | Added Rust declaration vectors for `@Lead`, `Lead`, `Tail@`, `@` and `é@🦀`. | Standalone replay checks the component range as well as the bytes. Starting the suffix walk at byte one loses `Lead` and fails the comparison. |
| 4. Quadratic binding scan | Replaced the per-insert search of preceding rows with a K-owned directory and lazily allocated pages. | [The size check](oracle/scale.rs) runs through the native ABI in core and full checks. `test_cl_sites_binding_pages` covers page transitions, repeat writes, maximum key, invalid key and short output. |
| 5. E13, supplied parent | Removed the row-count restriction, retained checked addition, and checked the refusal sentinel before taking the output slice. | Rust now supplies one row with parent 5 at base 1. All three K engines failed this test before the fix. The accepted result is parent 6. The check also covers equality with the count, the largest representable sum, absence and overflow. |

The old M1 edit removed a check that contradicted Rust. Its inverse
now fails the supplied-parent vectors. An input parent of u32::MAX
shares the optional wire encoding with absence. The host checks a
present maximum through K before encoding and preserves the original
presence bit on output. The new operation is subject to the same
runtime bypass check as the other exports.

## Scaling and additional mutation coverage

For each call a 256-entry directory indexes the high byte of a key.
K allocates a page of 256 u32 slots only on first access. It visits
each input once and touches a constant number of slots per write.
Props precede events. When an event reuses a prop ID its slot begins
pointing to the event's new row. The original prop row stays in the
output. Page initialization is bounded by the number of touched pages
and the index is released on return. No shared layout changed.

Before the fix, the new size check measured 2,561 and 655,457 microseconds
of median CPU time for 2,048 and 32,768 distinct props. Per-row cost grew
15.996 times and exceeded the 2.5 limit. With the new code the first
local sample measured 18.80 and 200 microseconds. The full run records
its own sample in [evidence.json](evidence.json). This measures the
binding operation only.

The first additional mutation sample exposed acceptance of an absent
or wrong negation byte and of a style spelling with a wrong byte.
`test_cl_sites_arm_operands` checks the matching and mismatching cases.
The default sample also exposed an untested empty source at the end of
the text buffer. `test_cl_sites_declaration_limits` now tests that exact
start and an exact end as well as each overrun. Repeat the additional
sample after `./check.sh join` with
`python3 -B oracle/mutate.py --extra`.

## Shared sources, evidence and ownership

The old join digest and Lean counts predated the lead's base update.
The group has no private base files and no entry in STALE-BASE.tsv.
The check now verifies every file under the lead's vendor/base against
the newest snapshot, including the nested libm file outside this join.
All 19 K files matched 006. A scratch trial appending one newline to
text.lsrk stopped the check with `text.lsrk differs from base snapshot 006`.
The refreshed join on compiler 9d7587d8 certified 557 of 833 sites.
The 276 residual checks remain active. Bounds and checked arithmetic
on the page index and output slots account for runtime checks in the
new binding code.

The module keeps all three confirmed statuses and physical counts.
The parent has removed its duplicate entries. The Rust host retains
projections, backing storage, calls to sibling producers and public
field materialization. K owns the new index, its storage and all
binding decisions. The new local arena can grow Wasm memory. The
Node harness now reserves space for the result and obtains fresh byte
views after guest calls.

## Mutation and size results

The usual seed 1243 refused 30 of 32 samples. The second seed 2026
refused 47 of 48. Neither run timed out. Both sampled the unreachable
zero end of decimal output. The first also sampled the redundant
capacity comparison. [The equivalence arguments](mutation-survivors.tsv)
apply to every survivor. The sample reports include each edit and its
outcome.

| Source | Seed 1243 | Seed 2026 |
|---|---|---|
| Regions | [7/8](oracle/regions.tsv) | [11/12](oracle/regions.extra.tsv) |
| Sites | [8/8](oracle/sites.tsv) | [12/12](oracle/sites.extra.tsv) |
| Choices | [7/8](oracle/choices.tsv) | [12/12](oracle/choices.extra.tsv) |
| Arms | [8/8](oracle/arms.tsv) | [12/12](oracle/arms.extra.tsv) |

The archive run took 21.48 µs for 2,048 keys and 323.56 µs for 32,768.
Median CPU time per row was 0.94 times the smaller case, down from
16.00 times in the reproducer. Each output row was checked in both
sizes before timing.

## Full check

The full command ran in an archive of 98b1d8081 on Linux x86-64.
The path included a space. The list and SHA-256 digests of all 41
group files matched afterward. A separate replay with RUST_TREE unset
passed. The new [evidence](evidence.json) records the current compiler
and source hashes, Rust version, snapshot matches and results.

All 169 fixed vectors and ten compiled outputs matched Rust. All
44 groups passed on optimized native, sanitizer, Pilot and Wasm.
The check rejected all 68 targeted faults. The generator matched
one million origin and declaration cases and one million bytecode
inputs. The 205 default lower tests, three operand limits, 177 default
origin tests and two origin model tests all passed. All 26 exported
operations were observed. Skipping any one changed the result or
failed the harvest. No bypass depended solely on a trace marker.

The previous macOS arm64 run was the independent reviewer's run of
the earlier revision. This revision was checked locally on Linux.
The exploratory contract CLI failures described in
[research.md](research.md) remain separate from the passing dependent.
