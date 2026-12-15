## For the lead

No schema changes. The join needs base_compare, base_scalar, base_validate
and base_whitespace from base/004/text once. Use join.txt for local order.
The field result packs tag in bits 0..7, index in 8..31. All ones means
absent. cp_paint_field_supports_open_scalar takes a tag.
