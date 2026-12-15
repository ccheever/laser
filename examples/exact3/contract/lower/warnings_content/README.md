# Content warnings

These are the group interfaces for the warning dispatcher. Coverage tracks
the implemented subset. The dispatcher lends one checked generation until
return. Node, expression, span and UTF-8 ranges refer to that generation.
The caller owns the input and disjoint output storage. K selects occurrences,
builds messages and owns scratch until return. Only a successful prefix may
be published. Discard scratch on capacity refusal and retry with more room.
Nothing survives a trap. The dispatcher owns cross-pass order and the cap.

| Rust item in warnings | K interface | Local owner |
|---|---|---|
| contrast::split_light_dark | cl_warnings_split_light_dark | trimmed ranges and nesting depth |
| contrast::same_light_dark | cl_warnings_same_light_dark | parsed RGBA comparison |
| contrast::dark_accent_fill | cl_warnings_dark_accent_fill | arm walk and contrast |
| counts::count_plural | cl_warnings_counts | scope, chosen arms, noun suggestions and ordered unique spans |
| miswiring::names_may_match | cl_warnings_names_may_match | literal chunks and holes |
| miswiring::swipe | cl_warnings_swipe | descendant ids and ordered actions |
| miswiring::navigation_keys | cl_warnings_navigation_keys | route walk and key matching |
| miswiring::navigation_split | cl_warnings_navigation_split | placement and repair |
| miswiring::image_source | cl_warnings_image_source | bare word and repair |
| names::refusals | cl_warnings_names | best label and refused sites |
| parts::round_button_label | cl_warnings_round_button_label | signature and trimmed scalar count |
| parts::empty_state_in_list | cl_warnings_empty_state_in_list | list ancestors |
| parts::summary_card_in_list | cl_warnings_summary_card_in_list | grouped section context |
| roles::Controlled, controlled | ClControlled, cl_warnings_controlled | control ids and unplaced expressions |
| roles::applied | cl_warnings_applied | first known token |
| roles::keys | cl_warnings_keys | supplied and descendant keyboard handling |
| roles::button | cl_warnings_button | first nested button |
| roles::dialog_role | cl_warnings_dialog_role | modal exclusions |
| roles::level_without_heading | cl_warnings_level_without_heading | first level site |
| sounds::undeclared | cl_warnings_sounds | media names, joined operands, path patterns and sites |
| states::dead | cl_warnings_states | reverse sibling walk and state reads |
| svg::use_foreign_object | cl_warnings_svg | conditional targets, uses and seen sites |
| text_styles::TextStyles, TextStyle | ClTextStyles, ClTextStyle | job holds ordered span, occurrence and tag keys, optional style rows and attribute ranges |

Run ./check.sh with the parent port environment and RUST_TREE set to the
pinned Exact3 tree. Use ./check.sh bench for paired release measurements.
