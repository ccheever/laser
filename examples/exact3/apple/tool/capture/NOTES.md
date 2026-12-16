# Calling capture

Join in order after controls and selection. The scalar ABI for rendering is
`at_capture_render(op, flags, part, text, edit dst)`. It returns a byte count,
negative exact requirement without writes, or -9223372036854775807 for
invalid UTF-8. Use an empty window to measure. Keep text immutable across
both calls. Parts 0 and 1 are header and Swift, 2 is newline-terminated
root-relative paths except for dialogs where it is the constructor suffix.

| op | flags from least significant bit up |
| --- | --- |
| 0 | AtCommands in order, captured present |
| 1 | captured present for a standalone drain |
| 2 | refusal code for key and guidance |
| 3 | AtLinkSelection in order, clock, shown |
| 4, 5 | worlds, identifiers with worker bit |
| 6 | AtFieldEntries in order with presence bits for handles, selected clock. Pass origin as text. Check at_capture_field_failure first. |
| 7 | at_capture_dialogs result, only on presence |
| 8, 9, 10 | event mask, search mask, keyboard/insets/textarea. Each returns paths on part 0. |
| 11, 12 | no-search Swift on part 0, installers in source order followed by canvas and resident |
| 13 | clock refusal on part 0 with archive as text |
| 14, 15, 16 | clipboard registration with prefix as text, standalone refusal, attach recipe with step and reuse part |

at_capture_plan_inputs takes low flags clock, scroll, companion, dialogs,
share and bits 12/13 for native views and refresh plus selection's plan
columns. at_captured_inputs_for_plan takes the full facts listed in
selection.lsrk. Both return presence, clock, shown in bits 0–2.
at_capture_command folds name and arity with a running mask starting at
zero. Bits 0–2 mean share, open and reply. at_capture_refusal returns
0 for acceptance. Use the plan provider for command iteration.

## Provider loans

Pass validated core-plan tables from the bytecode provider to
`at_capture_scan`, `at_capture_guards` and `at_capture_writer`.
Scan returns share, open, reply, dialog and invalid clipboard arity
in bits 0–4. The writer needs one u32 mark per action and one u64
slot per action plus one for the count. Status 0 means no writer,
1 selected, 2 arity mismatch, 3 missing grant and 4 short storage.
Render refusal text with op 17 using status 2 or 3. Pass each top-level string array member to
`at_capture_allow` with the prior state (initially false). Do not recurse into nested arrays or objects.

Use `at_capture_host` for flags 12 and 13 of the plan input call.
Its 33-byte nodes, 12-byte bindings, event bytes and original code
pool are the same loans as selection uses.

## For the lead

The lead's current core-plan projection omits CpClipboardSite. Add
CpClipboardSite alongside CpInstruction in the core_plan/types.lsrk
projection when admitting the complete clipboard dependency. At the
same time drop capture/vendor/site.lsrk from the capture order. That
file is the verbatim three-line declaration from the lead vendor.

## Clipboard code generation

A separate provider builds alongside the combined graph. Link both
libcapture.a and libclipboard_swift.a for the complete clipboard
adapter. On step 1, pass the two strings from the K recipe to
`at_capture_swift` with disjoint frame and output windows. Retry
-1 with larger windows. Treat -2 as malformed input and lower values
as an error message of length -3 minus status. A nonnegative count
publishes only that many Swift bytes. The provider keeps its copy of
base private to avoid duplicate symbols in the Apple archive.

## Clipboard requests

Call `at_capture_request` with the previous step (initially zero), reuse
flag and final byte of each root, build and module path. Pass an empty
loan for an empty path. Lend 768 bytes and 99 u32s. These bounds cover
the fixed K recipe only. The result is the used word count or zero for
short storage. The first three words give the next step, row count and
split index. Each following triple gives a loan index and a literal byte
span in the scratch text. Append the suffix to each element of that
loan. Slots 0 through 6 denote one empty value, root, build, module, SDK,
triple and the cache flags. The last can have any number of elements.
Decode a file path before converting its bytes to display text.

Step zero ends the call. Steps 1 to 6 request Swift generation, write,
cache flags, runtime compilation, SDK directory and adapter compilation.
On 7 or 8 publish the first rows to args and the rows starting at the
split to link. Preserve the SDK provider's edits on failure. Check the
failure transition with `at_clipboard_attach`. Use `at_capture_window`
with kinds 0, 1 and 2 for the register header, registry and write error.
One call per byte window avoids narrowing the entire prefix or path.

`at_capture_allow` advances the granted bit from an already decoded
manifest. `at_capture_select_writer` combines reachability, permission,
arity and standalone checks. Code 5 is the standalone error (op 15).
