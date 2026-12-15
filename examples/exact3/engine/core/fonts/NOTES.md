# Calls from the style and layout owners

- Use core_value_in for the ordinary literal reader. The property is
  the style id. Value kind 0 is Bool, 1 is Number in binary64 bits,
  2 is a UTF-8 loan. A zero result tag means absence. The other tags
  are shared with the style wire parser. Product callbacks are separate.
- Keep the numeric column independent of the named link. A caller
  with no named reader must refuse a named start before loading a row.
  The four built-in links encode whether names and lengths are held.
- Keep reader words and sorted page ids with CoreHeld. Save the undo
  length with the transaction. Rewind in reverse using core_named_toggle.
  Pass new root masks and CoreNamedVisit for each body change. Resolve
  a generation on demand, before calling the seam for that slot.
- Put custom property tokens and computed extensions in one sorted
  arena of CoreStyleEntry. Inherit into a private candidate. Discard
  the candidate if a push fails. See README.md for integration limits.
