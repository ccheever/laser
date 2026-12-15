# TOML 1.1 reader

The reference is toml 1.2.3+spec-1.1.0, toml_parser 1.1.7 and
toml_datetime 1.1.3 at the Exact3 lock. The target is document reading
as Value or Table with default features. Search the Rust tree with
`rg 'toml::|use toml' -g '*.rs'` and follow inferred Table and Value
methods in the callers, including piece-table, loop and engine/carrier.
Writing and editing uses are listed separately so they cannot earn parser credit.

| Rust item used by Exact3 | K counterpart and state owner |
|---|---|
| toml::from_str, Table::from_str, Value::from_str | base_toml(s, edit events, edit text) borrows UTF-8, K validates and fills caller storage |
| de::Error::span, Display and its translate_position | Negative return locates the first error. base_toml_position(s, index) packs zero-based line above column. Caller owns diagnostic wording |
| Spanned::span, get_ref, into_inner | Event value range and typed payload, retained by caller |
| Value::Table, as_table, is_table | Table event with direct child links |
| Value::Array, as_array, is_array | Array event with ordered children |
| Value::String, as_str | Decoded byte range in text |
| Value::Boolean, as_bool, as_integer | Event tag and bits |
| Value::get, Index, Table::get, contains_key | base_toml_get(events, text, parent, key) or walk ordered children for indices |
| Table and map::Map keys, values, iter, into_iter, len, is_empty | Walk event links in document order. Caller owns any sorted view |
| Value::try_into, serde Deserialize | Consumer selects fields and validates types using events. No generic serde interpreter |
| Table::new, from_iter, insert, remove, get_mut, iter_mut, entry, Value::get_mut, as_table_mut, as_array_mut, IndexMut | Outside reader. Caller owns any editable copy |
| toml::to_string, Value::try_from, Display, toml! | Outside reader. Rust owns serialization and macro expansion |

Only the caller can publish or release buffers. A negative result or a trap
discards all writes. Each call starts fresh, including retries. No heap,
persistent cursor or host callback. Offsets and lengths are u32.
