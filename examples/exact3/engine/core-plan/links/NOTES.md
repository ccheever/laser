# Links integration

## For the lead

No changes to types.lsrk. The group join uses the base 004 UTF-8
declarations that index supplies, base_whitespace from native, and base
005 libm/integral from clocks. Include these even if native or clocks
is skipped. links/join.txt supplies the base 004 number reader and
fields once. Deduplicate these if another group uses them. Catalogue
at d45a2a5d3 has the host and viewport functions only. Keep the
links catalogue snapshot until it publishes names and carried kinds.

At d45a2a5d3 the combined scratch library build fails with LSR0102
for plan_read_code, PLAN_NONE, base_padded and PLAN_CODE_LAYOUT and
LSR0107 for the resulting invalid calls. No shared source was changed.
The full ten-group native library built after adding the following
declarations once in scratch via bytecode/oracle/join.py's project
helper, in this order before the groups.

| Source | Declarations |
|---|---|
| bytecode/vendor/plan/types.lsrk | PLAN_NONE PlanCode |
| bytecode/vendor/plan/unsettled.lsrk | plan_unsettled_body plan_code_derive plan_code_alias plan_code_next_alias plan_read_code |
| display/vendor/base/radix.lsrk | base_hex_digit base_padded |
| display/vendor/plan/layout.lsrk | PLAN_CODE_LAYOUT |

The stock census still reports 83 apps and 103 plans. Retain the
pinned fixtures until an upstream change is authorized.

The final scratch check with these providers found no duplicate names.
The combined library passed the Lean gate with 1,441 approved sites and
1,442 residuals. The unmodified join still emits the same eight errors.

The four links entry points named by PLAN.md are cp_regions_with,
cp_carried_kind, cp_column and cp_publish. Call cp_links_operand before
the store, and cp_publish after a successful call with its acceptance
boolean. Propagate a store fault immediately. cp_links_scan borrows a
two-word cursor initialized to zero. cp_links_admission requests the
authored-only scan and the ordered panel changes. Its return packs
the request in the low word and the count in the high word.
