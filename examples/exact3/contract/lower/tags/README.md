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
