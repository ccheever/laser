## For the lead

Keep CpPanelFacts and CpTabPatch unchanged. Tabs needs the same live
kept-row, Scope, Value, Instances and nested render loans requested in
rows/NOTES.md. A render needs Gate::holds, Sole::render and window facts
during the call, including nested renders and refusal. No additional
shared type requested.

## Joined providers

join.txt supplies six fragments. Resolve cp_literal from bytecode
and the instruction reader from core-eval once. The fallback six-byte
load reader has the group-specific name cp_tabs_direct until admission
lands. cp_tabs_order returns (mounted index + 1, parent index + 1),
using zero as the insertion marker and zero parent for a root. Apply
the plan in order and discard later commands on the first error.

cp_tabs_open takes nine u32 words per entry. They are parent + 1,
direct, role, id, key, back, controls, selected and waiting site.
One pool interns all strings for the duration of the call, with 0
absent and 1 through 3 reserved for tabpanel, tablist and tab. The
ordered result names waiting sites. UINT32_MAX refuses the output.

cp_tabs_window_selection selects malformed, empty, mounted panels,
outer, kept, fresh patch, replacement or root candidate as codes
0 through 7. Preserve an empty candidate. cp_tabs_window_at returns
0 for a hook, 1 for retained and 2 plus the directory index for
a candidate. cp_tabs_kept_window emits the row and waiting index
for each site copied into the current collection.
