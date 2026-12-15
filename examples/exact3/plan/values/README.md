# Plan values

Experimental group interface for the pinned exact-plan. See ../PLAN.md for
join order. The following table is the target contract. The coverage rows
describe what is executable.

The caller owns a Page word and borrows its field name for one synchronous
lookup. The session owns a value store, with one exclusive editor for its
slots, generations, reference counts, free lists, text and child links.
The two words of a PlanValue describe one scalar or one held reference.
Copying a descriptor as a read loan never grants a second hold. Retain
before publishing a copy. Release the last hold through an iterative work
list and return space to the session. A failed construction publishes
nothing. The decoding job owns its temporary stack and interning tables,
charges the root and declared children before traversal and charges each
validated text occurrence. Drop the job on cancellation or unexpected trap.
The plan owner lends validated type, field, limit and name projections.
Formatting and encoding append to the caller's writer with rollback.

### src/shared.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Str` | `PlanStr` | value store |
| `Str::ptr_eq` | `plan_str_ptr_eq` | value store |
| `Str::as_str` | `plan_str_as_str` | value store |
| `Str::strong_count` | `plan_str_strong_count` | value store |
| `HeapStr` | `PlanHeapStr` | value store |
| `InlineStr` | `PlanInlineStr` | value store |
| `InlineStr::CAP` | `PLAN_INLINE_CAP` | value store |
| `Items` | `PlanItems` | value store |
| `Items::ptr_eq` | `plan_items_ptr_eq` | value store |
| `Items::addr` | `plan_items_addr` | value store |
| `Items::strong_count` | `plan_items_strong_count` | value store |
| `Items::as_slice` | `plan_items_as_slice` | value store |
| `Str::addr` | `plan_str_addr` | value store |

### src/value.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Value` | `PlanValue` · `Number`, `Bool`, `HeapStr`, `InlineStr`, `Unit`, `Option`, `List`, `Record` | value store |
| `Value::str` | `plan_value_str` | value store |
| `Value::text` | `plan_value_text` | value store |
| `Value::str_shared_for_tests` | `plan_value_str_shared_for_tests` | value store |
| `Value::text_len` | `plan_value_text_len` | value store |
| `Value::is_str` | `plan_value_is_str` | value store |
| `Value::to_shared_str` | `plan_value_to_shared_str` | value store |
| `Value::same_str` | `plan_value_same_str` | value store |
| `Value::str_strong_count` | `plan_value_str_strong_count` | value store |
| `Value::str_identity` | `plan_value_str_identity` | value store |
| `Value::some` | `plan_value_some` | value store |
| `Value::NONE` | `PLAN_VALUE_NONE` | value store |
| `Value::record` | `plan_value_record` | value store |
| `Value::list` | `plan_value_list` | value store |
| `Value::as_number` | `plan_value_as_number` | value store |
| `Value::as_str` | `plan_value_as_str` | value store |
| `Value::as_bool` | `plan_value_as_bool` | value store |
| `Value::conforms` | `plan_value_conforms` | value store |
| `Value::typed` | `plan_value_typed` | value store |
| `Value::encode` | `plan_value_encode` | value store |
| `Value::to_bytes` | `plan_value_to_bytes` | value store |
| `Value::decode` | `plan_value_decode` | value store |
| `Value::from_bytes` | `plan_value_from_bytes` | value store |
| `Value::from_bytes_bounded` | `plan_value_from_bytes_bounded` | value store |
| `Plan::field_index` | `plan_field_index` | plan |
| `push_json_number` | `plan_push_json_number` | value store |
| `quote_json` | `plan_quote_json` | value store |
| `untyped_json` | `plan_untyped_json` | value store |

### src/mismatch.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `mismatch` | `plan_mismatch` | value store |

### src/page.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `SOURCE` | `PLAN_PAGE_SOURCE` | page |
| `FIELDS` | `PLAN_PAGE_FIELDS` | page |
| `NAVIGATION_TYPES` | `PLAN_PAGE_NAVIGATION_TYPES` | page |
| `GPU_TIERS` | `PLAN_PAGE_GPU_TIERS` | page |
| `Page` | `PlanPage` · `hidden`, `background`, `on_line`, `can_share`, `can_share_files`, `can_share_pictures`, `can_open_files`, `iframe_partition`, `has_focus`, `navigation`, `frozen`, `persisted`, `restores`, `gpu_tier` | page |
| `Page::from_bits` | `plan_page_from_bits` | page |
| `Page::bits` | `plan_page_bits` | page |
| `Page::in_background` | `plan_page_in_background` | page |
| `Page::gpu_tier` | `plan_page_gpu_tier` | page |
| `Page::navigation_type` | `plan_page_navigation_type` | page |
| `Page::visibility_state` | `plan_page_visibility_state` | page |
| `Page::field` | `plan_page_field` | page |

### Traits and conversions

| Rust | K | Owner |
| --- | --- | --- |
| `str_value!`, `Value::from` (&str, String, Str), Default, Debug, PartialEq | plan_value_is_str, plan_value_str, plan_value_from_shared, Unit, plan_value_debug, plan_value_eq | value store |
| `Str` From, Deref, AsRef, Borrow, Piece, Display, Debug, equality with str | plan_str_new, plan_str_as_str, plan_str_push_to, plan_str_debug, plan_str_eq | value store |
| `Items` From (Vec, array, Drain, slice), FromIterator, IntoIterator, Deref, Borrow, AsRef, Default, PartialEq, Debug | plan_items_from, plan_items_iter, plan_items_as_slice, empty items, plan_items_eq, plan_items_debug | value store |
| Str::addr, Clone, Default, Ord, Hash | plan_str_addr, plan_value_retain, empty string, plan_str_cmp, plan_value_str_identity for identity and plan_str_hash for content | value store |
| HeapStr and InlineStr equality, hash and debug | plan_value_eq, plan_str_hash, plan_str_debug | value store |
| Items and Value clone and drop | plan_value_retain, plan_value_release | value store |
| Page Default, Copy, Clone, Eq, Debug | zero word, copy, canonical bits, plan_page_debug | caller |

Run ./check.sh for verification and ./check.sh bench for paired samples.
The first workload is page background selection over shuffled wire words,
with the same returned bit, Rust control pairs and a paired median ratio.
Use the full sample range for uncertainty. A range crossing parity leaves
the result unresolved. Keep shipping Rust throughout.
