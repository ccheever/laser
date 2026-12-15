## For the lead

The mutation order includes unchanged draw/bytes, draw/turn, routing/bytes
and routing/transport. Coalesce duplicate declarations with their owning
groups, as for the plan reader. Keep the WebTransport import from types.
The save witnesses and legacy column checks use oracle/saves/order only.
They do not enter the joined web artifact.

The new rows are private to this group and declared once in
code/mutation_rows.lsrk. The standalone release imports this file.
WebMutationCode borrows one plan generation. The owner must preserve
the code pool and its id space until the last visited row. A successful
activation publishes its normal bytes, optional editable copy, view
range and split coordinates together. A failed draft publishes none.

Three projections would let the group consume existing u32 handles.

* For WebPage.region_edits, provide a page-owner append that accepts the
  checked byte range, original text, optional replacement and generation.
  Keep both shifts and the final page commit under that owner.
* For WebPlan.plan, provide the selected view's active handler code ranges
  and resource inputs in plan order. Include derive owner presence,
  selected regions and slot initializers. The mutation worklist accepts
  kind, id, offset and length. Do not include the same handler from an
  inactive arm.
* For WebCensus.sites, provide the site values and keys by generation in
  the census owner's order. The local converter supplies preorder rows
  with tag, start, end and bits into a borrowed UTF-8 pool. Document the
  scalar representation and member counts when sharing this projection.

This calls for accessor functions over existing handles. No change to
the numeric layout of types.lsrk is needed. See repro for the three
places where treating the handle as the payload fails.

The request_mount implementation is a local stand-in for sources.rs.
Replace it when the sources group publishes its equivalent. The JSON
writer uses base and the inline-script helper from sanitize. The
history audit uses the unmodified digest snapshot in the test unit.
