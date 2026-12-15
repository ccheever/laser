# Stable CLI interfaces

Copy the module unchanged and import its public names directly. Records
are passed by value. There are no owned pointers or retained loans.
The original `shared.lsrk` remains frozen as described in PLAN.md.

## shared/admission_context.lsrk

`XcliAdmissionContext` has fields in this order.

| Field | Type | Meaning |
| --- | --- | --- |
| route | u32 | 0 absent, 1 tools, 2 translations, 3 locales, 4 iOS style, 5 named command, 6 native clipboard, 7 style, 8 property, 9 root SVG, 10 event, 11 node, 12 explicit sites |
| suffix | u32 | Byte offset of the name in the original key |
| node | u64 | iOS node number with the full host width |
| binding | u32 | 0 absent, 1 style, 2 property |
| wire | u32 | Resolved schema wire ID, meaningful only when binding is nonzero |

* `xcli_context` takes the key and host bytes, listed, missing and shadowed flags, site count, validated iOS suffix (zero for other keys) and parsed node number. The suffix must fit the key. Shadowed denotes a plan module named copyText.
* `xcli_context_bind` edits routes 4, 7 or 8 with style and prop candidates. Use u32::MAX for absence. A miss clears route and binding and returns false.
* `xcli_context_find` checks the resolved binding and wire against a loaned row with a binding tag in 0 through 2.
* `xcli_context_call` checks an opcode for routes 5, 6 and 12. Supply name equality, clipboard membership, explicit module membership and explicit send membership in that order. The tag selects a named operation internally.

Run `./shared/check.sh` to check the importing client with three execution
modes and run its optimized Wasm export. The combined check includes it.
