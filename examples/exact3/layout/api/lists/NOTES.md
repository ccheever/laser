## For the lead

No shared declaration changes requested. Join in SOURCES order. The group
uses the shared unit copy and core hints. Give each domain a distinct
zero-filled, growable u64 slice. Preserve its prefix and extend with zeroes
on capacity refusal. All offsets are in words.

* Space and exclusion lookups are borrowed. A missing ID uses a presence
  flag or the reserved u32 maximum. Release status 0 means missing, 1
  remains live, 2 final. Consume both optional edges on every successful
  space release, as Storage.release_space does. Rectangles use five
  words in x, y, width, height, side order. Tokens use one word per byte.
* Allocation and reclamation are internal. No host maps or callback
  implementations are required. No handle survives disposal of its owner.
* Lane item lists have a separate buffer per family of clones. An empty
  list has directory 0. Lane snapshot payloads are immutable after
  installation. Span offsets are relative to the payload at slot + 4.
  A lookup borrows its snapshot. Retain the slot before replacement if
  a caller will still read it, then release when finished. The table
  accepts no fragment hold.
