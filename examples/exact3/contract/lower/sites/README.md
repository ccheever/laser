# Contract sites and development selections

This group owns the site map and selection operations in the parent
[plan](../PLAN.md). Join the frozen declarations and foundation once,
then regions, sites, choices and arms in that order. Run `./check.sh`
with the environment in PORTING.md, or `./check.sh bench` for the
paired region check. Use u32 indices in one checked generation. A missing
reference is CL_NONE. The input generation owns the syntax, plan and
interned references until return. No native pointer is retained.

| Rust interface | K counterpart | Owner |
|---|---|---|
| CaptureSites, None, Mapped, WithOmissions, Admission, Verification, Selection, Publication { omissions } | ClCaptureSites tags 0 through 6 and payload | Entry supplies the mode |
| CaptureSites::from, is_mapped | cl_capture_sites_from, cl_capture_sites_is_mapped | Pure mode conversion |
| Sites, captures_callers | ClSites, cl_sites_captures_callers | The job owns the active map, then the result owns it |
| BindingSpans, props, events | ClBindingSpans, cl_sites_record_bindings | Sites owns the last span at each key |
| Declared, name, span, instance, component | ClDeclared, cl_sites_declared | Sites owns slots, derives, resources, actions, timers, sequences, tool names |
| NodeSite, span, end, instance, component_def, parent, slot_hosts, rows, omitted, looks, button, part, library | ClNodeSite, cl_sites_record, cl_sites_style_rows | Sites appends in node order, elements supplies the enclosing context and omissions |
| ButtonSite, native, bare_reason, migrate | ClButtonSite | Controls supplies the decision, the node retains it |
| Written, span, name | ClWritten | Origin retains the authored attribute |
| Origin, Own, Class, Tag, State, Folded, label, written | ClOrigin tags 0 through 4, cl_origin_label, cl_origin_written | Site rows own origin trees and strings |
| Sites instances, component_uses, regions, region_spans, extents | cl_sites_shared_body, cl_sites_region, cl_sites_check_regions | Sites rebases instances and owns both region lists. Entry checks both before publication |
| Sites surface_signatures, nodes, binding_spans, translations, commands, writes | ClSites, cl_sites_capture | Sites owns enabled tables. Their producers append during lowering |
| Input, Choice, unwritten, row, choose, Pending | ClSelectionInput, ClChoice, cl_selection_unwritten, cl_selection_row, cl_selection_choose, ClPending | Choice owns candidates, expression and ordered conditions. Elements queues the lexical context |
| Selection, key, candidates, winner, guards, inputs, Sites selections and selection_program | ClSelection, cl_selection_program | Drain pending once. Compile under each declaration, then publish only after builder finish |
| Authored, new, record, AttributeArms, key, attribute, winner, leaves, condition, Sites attribute_arms and arm_program | ClAuthored, cl_selection_record, ClAttributeArms | The job owns a lazy span index. Sites retains accepted records and relative bytecode |

Expression compilation, state composition, syntax traversal and plan
construction belong to their respective producers. The Rust adapter
must supply those calls for isolated integration. Synchronous callers
lend disjoint storage. Discard unpublished output on refusal or trap.
There is no asynchronous work or work credit in these two modules.

## Measurement rule

Compare optimized region count checks, alternating equal counts with
owner-only and span-only failures. Include the diagnostic bytes in the
result check. Report paired elapsed times and process peak RSS without
a replacement claim.
