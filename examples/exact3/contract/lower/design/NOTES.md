# Joining the design group

Use sources.txt in order. Supply the lead's base, types, foundation,
Forma core/name, assets' vendor/kernel/style/words and params/text
once. The standalone driver uses the same files, imports ClRange and
ClDesignScan from the staged sibling via join.import_records and omits
unrelated groups. No ABI pointer may escape the call.

## For the lead

No layout change requested. The group borrows the declared font, view,
attribute and expansion generations. Intern structurally equal payloads
to the same ID within one comparison. Each retained-scan request takes
the five ClDesignScan words or an empty slice. A zero action requests
a lite visit and preserves an existing offer. A nonzero action requests
typing (bit 0), then reuse (bit 1) or fresh scan and grouping (bit 2).
Publish grouped rows and leftovers on bit 3. Always bind against the
current design before returning the retained candidate. Drop an unused
offer after deciding, including on a refused build. A CL_NONE answer
invalidates the request. Keep the input generation live through bind.

## Call formats

* All indices, counts, ordinals, offsets and text lengths use u32.
  A packed string is a little-endian byte length followed by UTF-8.
  For mode checks repeat axis string, value count and packed values.
  Lend one seen byte per axis. Zero succeeds, a positive length returns
  the first diagnostic, CL_NONE discards both buffers. For profile
  substitution and measure lookup supply a list of packed strings.
* Scan words and expressions return a count of (start,length) pairs
  in UTF-8 bytes. Expression hits are ordered starts of recognized
  token words. Intern exact expressions by occurrence, pass IDs,
  one strictness byte per candidate and one slot per ID. Bind returns
  chosen occurrence ordinals in first-seen order.
* Leaves take four words per postorder node. A leaf has tag 0, choice
  1, let 2 and identifier 3. Then name ID, first child and second child.
  A let carries value then body. A choice omits its subject. Use fresh
  work and output arrays on retry. Abandon partial output on CL_NONE.
* Package merge takes parsed declaration kinds (axis, dial, params,
  export, token, icon) followed by packed names. Each call receives
  the original app token and icon names, never prior package additions.
  The header and per-item codes are documented in packages.lsrk.
  Span order follows the five ClDiagnostic fields after the text ranges.
* The synthetic fold result has the diagnostic index count in the high
  word and the survivor count or CL_NONE for fatal errors in the low
  word. Both words all ones means invalid input or capacity. Report the
  selected diagnostics before moving survivors. Supply the next Forma
  call with the compacted list, renumbered from zero.
* Scheme rows use the eight words documented in scheme.lsrk. Supply
  2 × key count + 3 × token count temporary words and three result
  words per token. Answers are (declaration ordinal, flat value ordinal,
  every tuple is One). The owner lends per-generation IDs, including
  role normalization, and keeps original spelling and CSS available.
* Binder rows lend exact CSS IDs, an inheritance flag per tuple and an
  optional profile ID. Read mapped IDs only after admission. Pass the
  default first for distinct measure selection. Plan selection returns
  CL_NONE for omitted entries or the u8 Plan code. No borrowed CSS
  survives release of the interning table.
* For profiles supply normalized name and value IDs, bounded flag,
  when count and colour parser acceptance in five words, plus packed
  trimmed text. Lend twice the sum of key and token counts in work
  words. Result pairs identify the declaration and its original
  source value. Freeze originals until all substitutions finish.
