## For the lead

No frozen record changes requested. Use sources.txt for production order.

The edits interface is callable. Pass a three-u32 result to
cl_edits_role_hint(text:, colour:, edit result:). Zero means no edit,
one stores start and exclusive end in UTF-8 bytes and an opaque fix.
CL_NONE reports malformed input. Preserve the original word slice.
cl_edits_clause(word:, fix:, edit dst:) and
cl_edits_lead(attr:, text:, word:, hint:, edit dst:) return byte counts
or CL_NONE on insufficient space. cl_edits_shifted(edit hint:, offset:)
moves the interval into a larger value and preserves the fix.
The non-colour path is available for decorations. The colour path
also handles unrecognized Exact and UIKit spellings.
