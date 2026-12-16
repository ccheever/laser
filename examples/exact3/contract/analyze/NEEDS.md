# Contract analysis dependencies

Line counts use wc -l at the Rust pin, matching coverage.csv.

| Input | Owner | Missing operation | Waiting row | Lines |
| --- | --- | --- | --- | ---: |
| Scope and Checked | contract-types | Produce inferred occurrences for computed expressions, including record receivers under pattern scopes. ct_advice_display reads the result if already present. | src/lib.rs | 720 |
| Retained actions | contract-syntax | Expand the full retained call graph including nested local calls and branches. cs_expand_actions reports status 4 for these cases. | src/rereads.rs | 667 |
| Large properties | contract-analyze | Carry a field and aggregate documents beyond a single u32 loan, including output continuation. | src/suggestions.rs | 231 |

The syntax walker, module kinds, type formatters and raw-bit number
formatter are available. Suggestions consume the supplied Expanded and
do not request retained expansion. The width limit applies across the
adapter. See repro/check.py for separate runnable boundary probes.
