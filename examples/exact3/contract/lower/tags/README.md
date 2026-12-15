# Contract tag and attribute vocabulary

The lead owns this directory. The [aggregate API](../README.md) gives
the public types. Import ClTag, ClAttrTarget and ClPropTy from the frozen
types file when needed. The public synchronous form passes a u32 key
for an immutable row. CL_NONE means no match. The ROM has static lifetime.
The caller lends all input slices and disjoint output storage. A failed
lookup publishes nothing. On capacity failure discard private output.

| Rust | K implementation and ownership |
|---|---|
| Tag, tag | cl_tags_tag selects the node, fixed style and prop values and optional positional wire id. cl_tags_entry copies the immutable descriptor. |
| AttrTarget, attr, style | cl_tags_attr and cl_tags_style own ordered hint, state, style and attribute decisions. Style descriptors are borrowed from foundation. |
| PropTy, prop_ty | cl_tags_prop_ty maps a prop wire number to the four frozen tags. |
| HEAD_FIELDS, renamed | CL_TAGS_HEAD_FIELDS, cl_tags_renamed. K owns strict old name matching and repair strings. |
| attr_valued, rows | cl_tags_attr_valued and cl_tags_rows choose resets, resize handlers, shorthand and flex rows from expression projections. |
| paragraph, html_tag, validate_list, check_exclusion, flex_container, multicol_on_flex | cl_tags_paragraph, cl_tags_html_tag, cl_tags_validate_list, cl_tags_check_exclusion, cl_tags_flex_container, cl_tags_multicol_on_flex. The first refusal selects its original span. |
| host_transform_recipients, link_colour, link_color | cl_tags_host_transform_recipients and cl_tags_link_colour own ancestor and text choices. The caller retains the builder and expression tables. |
| requires_authored_value, value_admission | cl_tags_requires_authored_value and cl_tags_value_admission classify the five value-dependent names. |
| similar, similar_in, similar_attr, similar_tag | cl_spelling_similar_in, cl_spelling_similar_attr and cl_spelling_similar_tag own single-edit search and ambiguity across tokens. |
| roles::check | cl_roles_check accepts or selects the first bad role and formats its diagnostic. |

Names describe the target API. Coverage records which bodies have landed.

## Using the first slice

Build after foundation in [sources.txt](sources.txt) order. The four
lookup functions return a descriptor ordinal or CL_NONE. Plain styles
start at CL_TAGS_STYLE, and reuse foundation's style ordinals. Copy
a descriptor with cl_tags_entry into 512 lent bytes. The byte count
is CL_NONE on refusal. All multi-byte integers are little endian.

* Tag descriptors have node u8, positional prop u16 (65535 absent),
  fixed style count and prop count u8. Each style then prop pair gives
  a wire ID (style u8, prop u16), a byte length u8 and UTF-8 bytes.
* Targets start with the ClAttrTarget discriminant. The rest is style
  IDs for Styles, a prop u16 for Prop and InvertedBoolProp or the handler
  name bytes for Handler. Other variants carry no bytes. HTML suggestions
  and old-name repairs are UTF-8. Head field access takes a zero-based index.
* Attr-valued, rows and role checks take a preorder projection of result
  expressions. Each three-word node has kind and two byte offsets for
  a string [start,end). Kinds 0–6 mean none, string, identifier, call,
  two result arms of ternary or match, let body and other. The caller
  preserves each node's source span. K checks the shape and visits both
  arms in order. Roles return zero on acceptance, the failing ordinal
  in the high word and diagnostic byte count in the low word, or all
  ones on refusal. Use text length plus 192 bytes. Style rows need
  256 bytes. Spelling needs 65 bytes and returns zero for no suggestion.
* Input names and values come from UTF-8 syntax. A malformed key cannot
  select a descriptor. Slice outputs are private until success.

Run `./check.sh` in this group for the differential and Wasm suites.
The parent check additionally exercises the scratch Rust adapter.
