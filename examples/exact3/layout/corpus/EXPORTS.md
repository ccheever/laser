# Stable layout/corpus K exports

Copy the indicated modules unchanged beside [shared.lsrk](shared.lsrk). The original 28 records remain frozen. Import every named type directly from its definition. Use zero-based row IDs and half-open spans. An arena and its borrowed rows live for one invocation. Retain no borrowed pointers after return. The sibling tests under shared/tests are executable examples.

The [waiting list](SEAMS.tsv) counts each partial file once per applicable seam. Counts overlap between seams. Published means tested with an importing consumer. Adopted means a production consumer has replaced the named Rust work. A file leaves all waiting lists when its last production body moves to K.

## Property including Template payloads

[shared/properties.lsrk](shared/properties.lsrk) Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication.

* `from "shared.lsrk" import LcProperty`
* `pub fn lc_prop_value(kind, tag: u32, a, b: i32) -> LcProperty`
* `pub fn lc_prop_span(edit row: LcProperty, first, count, limit: u32) -> bool`
* `pub fn lc_prop_find(edit rows: Arena[LcProperty], kind: u32) -> u32`
* `pub fn lc_prop_set(edit rows: Arena[LcProperty], value: LcProperty) -> bool`
* `pub fn lc_prop_emit(edit rows: Arena[LcProperty], payload: Slice[i32], start: u32, edit dst: Slice[i32]) -> i64`

## document::Node children and text

[shared/nodes.lsrk](shared/nodes.lsrk) Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation.

* `from "shared.lsrk" import LcNode`
* `pub fn lc_node_new(id, element: u32) -> LcNode`
* `pub fn lc_node_text(edit node: LcNode, first, n, available: u32) -> bool`
* `pub fn lc_node_append(edit rows: Arena[LcNode], edit edges: Arena[u32], value: LcNode, children: u32) -> u32`
* `pub fn lc_node_find(edit rows: Arena[LcNode], id: u32) -> u32`
* `pub fn lc_node_link(edit rows: Arena[LcNode], edit edges: Arena[u32], parent, slot, child: u32) -> bool`
