## For the lead

No record changes requested. Use sources.txt with the shared lexical
tables and tags. Keep entry, diagnostic hints, class expansion and
expression providers explicit. The oracle adapter install(lower) takes
the scratch contract/lower/src directory and expects crate::cl_ffi.
The schema paths match styles. Use bytes for the output of cl_vocab_tags,
cl_vocab_attrs, cl_vocab_renamed and cl_vocab_html_tags, each a sequence
of NUL-terminated UTF-8 names. Pass each name to the corresponding
cl_tags lookup to obtain its immutable descriptor ordinal.

## Borrowed projections

* cl_dataset_data_words and cl_dataset_hatch_words take component roots
  and edges of node ordinals. Each node has first attr, attr count,
  first edge and edge count. Attribute words give name and value byte
  intervals, literal flag and span ID. Output triples are byte start,
  exclusive end and span ID. Supply one stack slot per syntax node.
* cl_dataset_data_row and cl_dataset_bindings use the seven-word form
  in bindings.lsrk. Pass a reply for each requested color, gesture or
  motion parse. Codes 1 through 11 select module hatch, word, binding,
  head gesture, gesture parse, color, selection, slider, swatch, backdrop
  and head attribute failures. The producer retains original spans.
  A nonzero meta[2] after success requests origin resize. Key assembly
  expects one expression per sorted triple followed by NativeProps.
* cl_style_hosts_undrawn borrows preorder nodes. Parent CL_NONE marks
  a root. Empty tags propagate containment through branches. Targets
  carry two half-open byte ranges for name and description. Attributes
  have name bounds, two word offsets into tags' expression triples,
  shared span identity, line and written flag. One scope byte per node,
  11 scratch words and three warning words per group. A warning has
  span ID and message bounds. The ID is style-undrawn. CL_NONE drops
  the scratch result. Borrow the same generation for all streams.
* cl_part_colors_components returns 0 through 2 spans, 3 for the
  scrollbar diagnostic or CL_NONE for malformed storage. Lend four
  u32 words. The checking entry returns the diagnostic length above
  the status. Check each successful span in order with TextColor.
* The grammar writers need 32768 bytes at the pin. cl_vocab_default
  takes a kernel bit number. cl_vocab_style_hosts takes the bit and
  zero-based entry, writing host, NUL, scope, NUL, none byte and reason.
  The schema image supplies defaults, image hints and hosts directly.
