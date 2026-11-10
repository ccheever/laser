# apply

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 15008; sampled thread CPU: 14.832980 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 35.531%   5270.342 ms  allocator
 34.604%   5132.818 ms  dependency/std
 23.033%   3416.418 ms  system/other
  6.631%    983.634 ms  first-party
  0.201%     29.768 ms  first-party-unlocated

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
1.434 | 4.631 | `<snapback4_device::memory::Dirty as core::cmp::Ord>::cmp`
0.486 | 1.854 | `snapback4_core::wire::column_from_json`
0.437 | 6.039 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.420 | 7.803 | `<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.373 | 4.412 | `<snapback4_core::value::Value>::field`
0.307 | 0.307 | `snapback4_device::device::media::media_type`
0.293 | 4.221 | `<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.260 | 0.454 | `snapback4_core::key::escape`
0.246 | 0.246 | `<snapback4_core::value::Value>::as_object`
0.189 | 8.795 | `snapback4_core::wire::row_from_json`
0.132 | 6.790 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.127 | 0.594 | `snapback4_core::key::encode_one`
0.126 | 0.901 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.109 | 6.087 | `snapback4_core::schema::materialize_optional_fields`
0.107 | 6.890 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.086 | 0.179 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.073 | 0.989 | `snapback4_core::key::encode`
0.073 | 29.713 | `<snapback4_device::memory::MemoryTx>::put_image`
0.065 | 0.233 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.060 | 2.317 | `snapback4_core::rows::index_values`
0.060 | 0.745 | `<snapback4_core::schema::Schema>::table`
0.060 | 0.060 | `snapback4_core::value::Value::Row`
0.053 | 0.053 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_any::<<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::Visitor>`
0.047 | 1.915 | `<snapback4_core::schema::IndexComponent>::value`
0.042 | 4.221 | `<<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
96.988 | 0.000 | `snapback4_device::call::call_text::<snapback4_device::memory::MemoryStore>`
96.988 | 0.000 | `snapback4_device::call::try_call_text::<snapback4_device::memory::MemoryStore>`
86.303 | 0.000 | `snapback4_device::call::page_call::<snapback4_device::memory::MemoryStore>`
84.047 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication_inner`
84.047 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication`
51.199 | 0.000 | `<snapback4_device::memory::MemoryTx as snapback4_device::store::DeviceTx>::replace_rows::<<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication_inner::{closure#4}>`
50.899 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication_inner::{closure#4}`
34.541 | 0.007 | `<snapback4_device::memory::MemoryTx as snapback4_device::store::DeviceTx>::put_staged`
29.713 | 0.073 | `<snapback4_device::memory::MemoryTx>::put_image`
16.226 | 0.007 | `snapback4_device::device::snapshot::stage::<snapback4_device::memory::MemoryTx>`
14.792 | 0.013 | `snapback4_core::rows::index_write`
8.936 | 0.020 | `snapback4_device::device::history::events`
8.795 | 0.189 | `snapback4_core::wire::row_from_json`
7.943 | 0.013 | `snapback4_device::device::decoded::<snapback4_device::device::snapshot::Staged>`
7.930 | 0.000 | `<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
7.930 | 0.000 | `snapback4_core::json_codec::from_text::<snapback4_device::device::snapshot::Staged>`
7.803 | 0.420 | `<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
7.615 | 0.027 | `snapback4_core::schema::row_image`
7.516 | 0.040 | `<snapback4_device::memory::MemoryTx>::set_staged`
6.890 | 0.107 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
6.790 | 0.132 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
6.614 | 0.040 | `<snapback4_device::memory::MemoryTx>::set_row`
6.523 | 0.000 | `<snapback4_core::value::ObjectFields as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
6.450 | 0.007 | `<<snapback4_device::device::StreamPage as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
6.450 | 0.000 | `<snapback4_device::call::PageArgument as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.187 | 0.949 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.007 | 0.026 | `<snapback4_device::memory::MemoryTx>::set_meta_value`
0.007 | 0.033 | `<snapback4_core::ir::Expr as core::clone::Clone>::clone`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
0.949 | 0.187 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.060 | 0.000 | `<snapback4_core::ir::Program as core::clone::Clone>::clone`
0.033 | 0.007 | `<snapback4_core::ir::Expr as core::clone::Clone>::clone`
0.026 | 0.007 | `<snapback4_device::memory::MemoryTx>::set_meta_value`
0.007 | 0.000 | `<snapback4_core::schema::capabilities::CAPABILITIES::{closure#4} as core::ops::function::FnOnce<(&snapback4_core::schema::Schema,)>>::call_once`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
1.964 | 2.983 | `<serde_json::read::SliceRead>::skip_to_escape`
1.836 | 3.617 | `serde_json::ser::format_escaped_str_contents::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
1.490 | 1.490 | `<serde_json::de::MapAccess<_> as serde_core::de::MapAccess>::next_key_seed::has_next_key::<serde_json::read::StrRead>`
1.126 | 1.126 | `<alloc::raw_vec::RawVecInner>::capacity`
1.073 | 17.771 | `<u8 as core::slice::cmp::SliceOrd>::compare`
0.886 | 4.908 | `<serde_json::read::StrRead as serde_json::read::Read>::parse_str`
0.873 | 8.766 | `<alloc::string::String as core::clone::Clone>::clone`
0.838 | 5.810 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, snapback4_device::memory::Dirty, alloc::collections::btree::set_val::SetValZST, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<snapback4_device::memory::Dirty>`
0.803 | 7.039 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
0.796 | 0.796 | `<u64>::wrapping_sub`
0.746 | 4.022 | `<serde_json::read::SliceRead>::parse_str_bytes::<str, <serde_json::read::StrRead as serde_json::read::Read>::parse_str::{closure#0}>`
0.734 | 0.734 | `<serde_json::read::SliceRead as serde_json::read::Read>::peek`
0.611 | 5.638 | `serde_json::ser::format_escaped_str::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
0.540 | 0.540 | `<isize as core::cmp::Ord>::cmp`
0.538 | 2.199 | `<alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry`
0.513 | 4.094 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (alloc::string::String, alloc::string::String), snapback4_device::memory::Image, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<(alloc::string::String, alloc::string::String)>`
0.473 | 1.471 | `<alloc::collections::btree::map::IntoIter<alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::dying_next`
0.467 | 3.371 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<str>`
0.413 | 7.878 | `<alloc::vec::Vec<u8>>::append_elements`
0.374 | 1.883 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
0.373 | 5.313 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>::insert`
0.341 | 2.425 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
0.334 | 0.334 | `<core::slice::iter::Iter<snapback4_device::memory::Dirty> as core::iter::traits::iterator::Iterator>::next`
0.333 | 0.333 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, snapback4_device::memory::Dirty, alloc::collections::btree::set_val::SetValZST, alloc::collections::btree::node::marker::LeafOrInternal>>::force`
0.312 | 0.401 | `<core::slice::iter::Iter<alloc::string::String> as core::iter::traits::iterator::Iterator>::next`

## dependency/std: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
100.000 | 0.000 | `std::panic::catch_unwind::<&dyn core::ops::function::Fn<(), Output = i32> + core::marker::Sync + core::panic::unwind_safe::RefUnwindSafe, i32>`
100.000 | 0.000 | `std::panicking::catch_unwind::<i32, &dyn core::ops::function::Fn<(), Output = i32> + core::marker::Sync + core::panic::unwind_safe::RefUnwindSafe>`
100.000 | 0.000 | `std::rt::lang_start_internal`
100.000 | 0.000 | `<fn() as core::ops::function::FnOnce<()>>::call_once`
100.000 | 0.000 | `std::rt::lang_start::<()>::{closure#0}`
100.000 | 0.000 | `std::panicking::catch_unwind::do_call::<&dyn core::ops::function::Fn<(), Output = i32> + core::marker::Sync + core::panic::unwind_safe::RefUnwindSafe, i32>`
100.000 | 0.000 | `std::panicking::catch_unwind::<isize, std::rt::lang_start_internal::{closure#0}>`
100.000 | 0.000 | `std::sys::backtrace::__rust_begin_short_backtrace::<fn(), ()>`
100.000 | 0.000 | `std::panic::catch_unwind::<std::rt::lang_start_internal::{closure#0}, isize>`
100.000 | 0.000 | `<&dyn core::ops::function::Fn<(), Output = i32> + core::marker::Sync + core::panic::unwind_safe::RefUnwindSafe as core::ops::function::FnOnce<()>>::call_once`
100.000 | 0.000 | `std::panicking::catch_unwind::do_call::<std::rt::lang_start_internal::{closure#0}, isize>`
100.000 | 0.000 | `std::rt::lang_start_internal::{closure#0}`
17.771 | 1.073 | `<u8 as core::slice::cmp::SliceOrd>::compare`
17.771 | 0.000 | `<[u8] as core::cmp::Ord>::cmp`
13.267 | 0.000 | `<alloc::string::String as core::cmp::Ord>::cmp`
13.267 | 0.000 | `<alloc::vec::Vec<u8> as core::cmp::Ord>::cmp`
12.524 | 0.000 | `<alloc::raw_vec::RawVecInner>::with_capacity_in`
12.484 | 0.179 | `<alloc::raw_vec::RawVecInner>::try_allocate_in`
11.737 | 0.000 | `<alloc::vec::Vec<u8>>::with_capacity_in`
11.737 | 0.000 | `<alloc::raw_vec::RawVec<u8>>::with_capacity_in`
8.766 | 0.873 | `<alloc::string::String as core::clone::Clone>::clone`
8.054 | 0.000 | `<alloc::vec::Vec<u8> as core::clone::Clone>::clone`
7.930 | 0.107 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_struct::<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor>`
7.930 | 0.000 | `serde_json::de::from_trait::<serde_json::read::StrRead, snapback4_device::device::snapshot::Staged>`
7.930 | 0.000 | `serde_json::de::from_str::<snapback4_device::device::snapshot::Staged>`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
4.078 | 4.078 | `0x3c878`
4.059 | 4.059 | `0x3a990`
1.301 | 1.301 | `0x3a9e0`
1.292 | 1.292 | `0x3f4fc`
1.213 | 1.213 | `_free [Mach-O import stub]`
0.806 | 0.892 | `__rustc::__rdl_alloc`
0.763 | 0.763 | `0x3f51c`
0.723 | 0.723 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.718 | 0.718 | `0x4015c`
0.696 | 0.696 | `0x40110`
0.653 | 0.653 | `0x3aaf8`
0.646 | 0.646 | `0x3aa94`
0.632 | 0.632 | `0x3f568`
0.608 | 0.608 | `_malloc [Mach-O import stub]`
0.597 | 0.597 | `0x3c8fc`
0.573 | 0.573 | `0x3a9ec`
0.567 | 0.567 | `0x3f540`
0.561 | 0.561 | `0x3aac4`
0.548 | 0.548 | `0x40134`
0.495 | 0.495 | `0x387f8`
0.480 | 0.480 | `0x3c8e0`
0.475 | 0.475 | `0x3c9f8`
0.454 | 0.454 | `0x3c9c4`
0.446 | 1.019 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
0.369 | 0.369 | `0x3c948`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
14.944 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
14.944 | 0.007 | `<alloc::alloc::Global>::alloc_impl_runtime`
14.944 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
14.931 | 0.000 | `alloc::alloc::alloc`
13.581 | 0.013 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
13.581 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
9.148 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
9.148 | 0.000 | `alloc::alloc::dealloc_nonnull`
9.148 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
9.148 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
4.250 | 0.125 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
4.078 | 4.078 | `0x3c878`
4.059 | 4.059 | `0x3a990`
2.951 | 0.000 | `0x40357`
2.619 | 0.000 | `0x3fb2b`
2.305 | 0.007 | `alloc::alloc::realloc_nonnull`
1.974 | 0.073 | `<alloc::collections::btree::map::BTreeMap<_, _, _> as core::clone::Clone>::clone::clone_subtree::<alloc::string::String, snapback4_core::value::Value, alloc::alloc::Global>`
1.706 | 0.000 | `<alloc::alloc::Global>::grow_impl`
1.706 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::grow`
1.706 | 0.000 | `<alloc::alloc::Global>::grow_impl_runtime`
1.301 | 1.301 | `0x3a9e0`
1.292 | 1.292 | `0x3f4fc`
1.213 | 1.213 | `_free [Mach-O import stub]`
1.019 | 0.446 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
0.892 | 0.806 | `__rustc::__rdl_alloc`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
100.000 | 0.000 | `census_apply::main`
0.007 | 0.000 | `census_apply::unix_ms`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
14.207 | 14.207 | `_platform_memcmp`
5.498 | 5.498 | `_platform_memmove`
2.250 | 2.250 | `_memcmp [Mach-O import stub]`
0.863 | 0.863 | `_memcpy [Mach-O import stub]`
0.114 | 0.114 | `mach_absolute_time`
0.094 | 0.094 | `_memmove [Mach-O import stub]`
0.007 | 0.080 | `mach_vm_reclaim_try_cancel`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
100.000 | 0.000 | `main`
100.000 | 0.000 | `start`
14.207 | 14.207 | `_platform_memcmp`
5.498 | 5.498 | `_platform_memmove`
2.250 | 2.250 | `_memcmp [Mach-O import stub]`
1.718 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
0.863 | 0.863 | `_memcpy [Mach-O import stub]`
0.114 | 0.114 | `mach_absolute_time`
0.094 | 0.094 | `_memmove [Mach-O import stub]`
0.080 | 0.007 | `mach_vm_reclaim_try_cancel`
0.027 | 0.000 | `mach_vm_reclaim_try_enter`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
1.274 | snapback4/crates/snapback4-device/src/memory.rs:89 | `<snapback4_device::memory::Dirty as core::cmp::Ord>::cmp`
0.437 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.413 | snapback4/crates/snapback4-device/src/device/snapshot.rs:5 | `<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.392 | snapback4/crates/snapback4-core/src/wire.rs:112 | `snapback4_core::wire::column_from_json`
0.300 | snapback4/crates/snapback4-device/src/device/media.rs:36 | `snapback4_device::device::media::media_type`
0.280 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.246 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.186 | snapback4/crates/snapback4-core/src/json_codec.rs:43 | `<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.160 | snapback4/crates/snapback4-device/src/memory.rs:None | `<snapback4_device::memory::Dirty as core::cmp::Ord>::cmp`
0.134 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::escape`
0.132 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.126 | snapback4/crates/snapback4-core/src/key.rs:66 | `snapback4_core::key::escape`
0.126 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.107 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.107 | snapback4/crates/snapback4-core/src/json_codec.rs:24 | `<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.100 | snapback4/crates/snapback4-core/src/wire.rs:105 | `snapback4_core::wire::row_from_json`
0.087 | snapback4/crates/snapback4-core/src/value.rs:247 | `<snapback4_core::value::Value>::field`
0.087 | snapback4/crates/snapback4-core/src/key.rs:33 | `snapback4_core::key::encode_one`
0.080 | snapback4/crates/snapback4-core/src/wire.rs:125 | `snapback4_core::wire::column_from_json`
0.080 | snapback4/crates/snapback4-core/src/schema.rs:None | `snapback4_core::schema::materialize_optional_fields`
0.060 | snapback4/crates/snapback4-core/src/value.rs:28 | `snapback4_core::value::Value::Row`
0.059 | snapback4/crates/snapback4-device/src/memory_key.rs:37 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.058 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.053 | snapback4/crates/snapback4-core/src/json_codec.rs:None | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_any::<<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::Visitor>`
0.049 | snapback4/crates/snapback4-core/src/wire.rs:103 | `snapback4_core::wire::row_from_json`
0.047 | snapback4/crates/snapback4-core/src/schema.rs:565 | `<snapback4_core::schema::IndexComponent>::value`
0.042 | snapback4/crates/snapback4-core/src/json_codec.rs:39 | `<<snapback4_core::json_codec::validate_text::Checked as serde_core::de::Deserialize>::deserialize::Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.040 | snapback4/crates/snapback4-device/src/memory.rs:72 | `<snapback4_device::memory::PendingChange as core::convert::From<snapback4_device::memory::Change>>::from`
0.040 | snapback4/crates/snapback4-core/src/schema.rs:199 | `<snapback4_core::schema::Schema>::table`
0.033 | snapback4/crates/snapback4-device/src/device/snapshot.rs:5 | `<snapback4_device::device::snapshot::Staged as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.030 | snapback4/crates/snapback4-core/src/value.rs:176 | `<snapback4_core::value::Value>::as_str`
0.027 | snapback4/crates/snapback4-core/src/rows/caps.rs:30 | `snapback4_core::rows::caps::deltas`
0.027 | snapback4/crates/snapback4-device/src/memory.rs:457 | `<snapback4_device::memory::MemoryTx>::update_cap_counts`
0.027 | snapback4/crates/snapback4-device/src/device/media.rs:69 | `snapback4_device::device::media::remember`
0.027 | snapback4/crates/snapback4-device/src/memory_key.rs:19 | `<snapback4_device::memory::compact_key::Key>::tails`
0.027 | snapback4/crates/snapback4-device/src/device/media.rs:9 | `snapback4_device::device::media::row_key`
0.027 | snapback4/crates/snapback4-core/src/rows.rs:185 | `snapback4_core::rows::index_values`
0.027 | snapback4/crates/snapback4-core/src/rows.rs:186 | `snapback4_core::rows::index_values`
0.027 | snapback4/crates/snapback4-core/src/wire.rs:101 | `snapback4_core::wire::row_from_json`
0.027 | snapback4/crates/snapback4-core/src/key.rs:24 | `snapback4_core::key::encode`
0.027 | snapback4/crates/snapback4-device/src/memory.rs:438 | `<snapback4_device::memory::MemoryTx>::put_image`
0.020 | snapback4/crates/snapback4-core/src/rows.rs:159 | `snapback4_core::rows::index_keys`
0.020 | snapback4/crates/snapback4-core/src/key.rs:30 | `snapback4_core::key::encode`
0.020 | snapback4/crates/snapback4-core/src/key.rs:48 | `snapback4_core::key::encode_one`
0.020 | snapback4/crates/snapback4-core/src/schema.rs:1472 | `snapback4_core::schema::row_image`
0.020 | snapback4/crates/snapback4-device/src/memory.rs:475 | `<snapback4_device::memory::MemoryTx>::set_row`
0.020 | snapback4/crates/snapback4-core/src/wire.rs:56 | `snapback4_core::wire::to_json`
0.020 | snapback4/crates/snapback4-core/src/schema.rs:197 | `<snapback4_core::schema::Schema>::table`
0.020 | snapback4/crates/snapback4-device/src/memory.rs:None | `<snapback4_device::memory::MemoryTx>::put_image`
0.020 | snapback4/crates/snapback4-core/src/key.rs:29 | `snapback4_core::key::encode`
