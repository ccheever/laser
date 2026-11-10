# diet

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 6173; sampled thread CPU: 6.122874 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 37.959%   2324.207 ms  dependency/std
 32.552%   1993.103 ms  allocator
 22.921%   1403.429 ms  system/other
  6.177%    378.221 ms  first-party
  0.391%     23.914 ms  first-party-unlocated

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
1.796 | 3.606 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.438 | 0.568 | `snapback4_core::key::escape`
0.438 | 4.646 | `<snapback4_core::value::Value>::field`
0.399 | 4.781 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.292 | 2.004 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.274 | 14.407 | `snapback4_core::schema::materialize_optional_fields`
0.226 | 16.755 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.194 | 0.194 | `<snapback4_core::value::Value>::as_object`
0.178 | 2.444 | `<snapback4_core::schema::IndexComponent>::value`
0.177 | 0.373 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.148 | 0.780 | `snapback4_core::key::encode_one`
0.145 | 16.836 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.142 | 1.474 | `snapback4_core::key::encode`
0.128 | 4.477 | `<snapback4_device::memory::compact_index::Index>::insert`
0.114 | 0.114 | `<snapback4_core::schema::Index>::word_component::{closure#0}`
0.099 | 6.771 | `snapback4_core::rows::index_keys`
0.097 | 21.838 | `<snapback4_device::memory::MemoryStore>::load::<alloc::vec::Vec<snapback4_device::memory::Change>>`
0.081 | 2.913 | `snapback4_core::rows::index_values`
0.065 | 0.470 | `<snapback4_core::value::ObjectFields as core::convert::From<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>>::from`
0.049 | 0.049 | `<snapback4_device::memory::compact_key::Key>::suffix::{closure#0}`
0.049 | 1.846 | `<snapback4_device::memory::compact_key::Key>::tails`
0.049 | 29.319 | `snapback4_core::rows::stored_index_keys`
0.049 | 0.065 | `snapback4_core::rows::caps::deltas`
0.049 | 18.370 | `snapback4_core::schema::row_image`
0.048 | 12.403 | `<<snapback4_device::memory::Change as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
54.984 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::open_store`
54.984 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::open_store_mode`
54.807 | 0.000 | `<snapback4_device::memory::MemoryStore as snapback4_device::store::DeviceStore>::install_open::<(core::option::Option<alloc::sync::Arc<snapback4_core::engine::native::Module>>, core::option::Option<alloc::string::String>, core::option::Option<alloc::string::String>), snapback4_device::device::opening_native::open<snapback4_device::memory::MemoryStore>::{closure#0}>`
54.807 | 0.000 | `snapback4_device::device::opening_native::open::<snapback4_device::memory::MemoryStore>`
54.807 | 0.000 | `<snapback4_device::memory::MemoryStore>::install_open_native::<(core::option::Option<alloc::sync::Arc<snapback4_core::engine::native::Module>>, core::option::Option<alloc::string::String>, core::option::Option<alloc::string::String>), snapback4_device::device::opening_native::open<snapback4_device::memory::MemoryStore>::{closure#0}>`
53.510 | 0.000 | `<snapback4_device::memory::MemoryStore as snapback4_device::store::DeviceStore>::install_checked`
53.445 | 0.000 | `<snapback4_device::memory::MemoryStore as snapback4_device::store::DeviceStore>::install`
52.995 | 0.032 | `<snapback4_device::memory::MemoryStore>::rebuild_entries`
29.319 | 0.049 | `snapback4_core::rows::stored_index_keys`
21.838 | 0.097 | `<snapback4_device::memory::MemoryStore>::load::<alloc::vec::Vec<snapback4_device::memory::Change>>`
18.370 | 0.049 | `snapback4_core::schema::row_image`
16.873 | 0.016 | `snapback4_device::memory::parsed::<snapback4_core::value::Value>`
16.836 | 0.145 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
16.809 | 0.000 | `snapback4_core::json_codec::from_text::<snapback4_core::value::Value>`
16.755 | 0.226 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
16.335 | 0.000 | `<snapback4_core::value::ObjectFields as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
14.407 | 0.274 | `snapback4_core::schema::materialize_optional_fields`
12.694 | 0.000 | `snapback4_core::json_codec::from_text::<alloc::vec::Vec<snapback4_device::memory::Change>>`
12.565 | 0.000 | `<snapback4_device::memory::Change as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
12.403 | 0.048 | `<<snapback4_device::memory::Change as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
6.771 | 0.099 | `snapback4_core::rows::index_keys`
5.978 | 0.032 | `snapback4_core::rows::index_key`
5.867 | 0.000 | `<snapback4_core::value::ObjectFields as core::ops::deref::DerefMut>::deref_mut`
5.167 | 0.000 | `snapback4_device::call::call_text::<snapback4_device::memory::MemoryStore>`
5.167 | 0.000 | `snapback4_device::call::try_call_text::<snapback4_device::memory::MemoryStore>`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.356 | 1.134 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.018 | 0.051 | `<snapback4_core::ir::Expr as core::clone::Clone>::clone`
0.016 | 0.016 | `<snapback4_core::schema::Maintain as core::clone::Clone>::clone`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
1.134 | 0.356 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.067 | 0.000 | `<snapback4_core::ir::Program as core::clone::Clone>::clone`
0.051 | 0.018 | `<snapback4_core::ir::Expr as core::clone::Clone>::clone`
0.016 | 0.016 | `<snapback4_core::schema::Maintain as core::clone::Clone>::clone`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
3.474 | 5.738 | `<serde_json::read::SliceRead>::skip_to_escape`
2.025 | 14.482 | `<serde_json::read::SliceRead>::parse_str_bytes::<str, <serde_json::read::StrRead as serde_json::read::Read>::parse_str::{closure#0}>`
1.520 | 1.520 | `<u64>::wrapping_sub`
1.488 | 1.488 | `<alloc::raw_vec::RawVecInner>::capacity`
1.376 | 10.632 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
1.307 | 3.654 | `serde_json::ser::format_escaped_str_contents::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
1.070 | 15.551 | `<serde_json::read::StrRead as serde_json::read::Read>::parse_str`
1.067 | 1.067 | `<serde_json::de::MapAccess<_> as serde_core::de::MapAccess>::next_key_seed::has_next_key::<serde_json::read::StrRead>`
1.052 | 14.617 | `<u8 as core::slice::cmp::SliceOrd>::compare`
0.917 | 2.857 | `<alloc::collections::btree::map::IntoIter<alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::dying_next`
0.844 | 4.160 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
0.832 | 11.626 | `<alloc::vec::Vec<u8>>::append_elements`
0.764 | 7.467 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>::insert`
0.739 | 0.739 | `<serde_json::read::SliceRead as serde_json::read::Read>::peek`
0.692 | 6.816 | `<alloc::string::String as core::clone::Clone>::clone`
0.660 | 2.784 | `<alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry`
0.648 | 0.648 | `serde_json::read::is_escape`
0.631 | 4.888 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (alloc::string::String, alloc::string::String), snapback4_device::memory::Image, alloc::collections::btree::node::marker::LeafOrInternal>>::search_tree::<(alloc::string::String, alloc::string::String)>`
0.627 | 2.895 | `<serde_json::de::VariantAccess<serde_json::read::StrRead> as serde_core::de::EnumAccess>::variant_seed::<core::marker::PhantomData<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Field>>`
0.569 | 3.448 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<str>`
0.560 | 1.289 | `serde_json::read::parse_escape::<serde_json::read::SliceRead>`
0.533 | 0.533 | `<usize>::checked_sub`
0.520 | 0.520 | `<isize as core::cmp::Ord>::cmp`
0.501 | 3.514 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
0.421 | 4.754 | `serde_json::ser::format_escaped_str::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`

## dependency/std: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.879 | 0.000 | `<std::sys::thread::unix::Thread>::new::thread_start`
99.879 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
99.879 | 0.000 | `<fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once`
99.879 | 0.000 | `std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>>`
99.879 | 0.000 | `std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>>`
99.879 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
99.879 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
99.879 | 0.000 | `std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()>`
99.879 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
99.879 | 0.000 | `<diet_timing::diet_hot_paths::{closure#0} as core::ops::function::FnOnce<()>>::call_once`
99.879 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}`
99.879 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}`
99.879 | 0.000 | `<alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once`
99.879 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
99.879 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
99.879 | 0.000 | `<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0}`
16.819 | 0.275 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_enum::<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor>`
16.809 | 0.049 | `serde_json::de::from_str::<snapback4_core::value::Value>`
16.760 | 0.167 | `serde_json::de::from_trait::<serde_json::read::StrRead, snapback4_core::value::Value>`
16.335 | 0.000 | `<core::marker::PhantomData<snapback4_core::value::ObjectFields> as serde_core::de::DeserializeSeed>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
16.335 | 0.000 | `<serde_json::de::VariantAccess<serde_json::read::StrRead> as serde_core::de::VariantAccess>::newtype_variant_seed::<core::marker::PhantomData<snapback4_core::value::ObjectFields>>`
16.335 | 0.000 | `<serde_json::de::VariantAccess<serde_json::read::StrRead> as serde_core::de::VariantAccess>::newtype_variant::<snapback4_core::value::ObjectFields>`
15.946 | 0.260 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_string::<serde_core::de::impls::StringVisitor>`
15.929 | 0.000 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value> as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
15.929 | 0.243 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_map::<<alloc::collections::btree::map::BTreeMap<_, _> as serde_core::de::Deserialize>::deserialize::MapVisitor<alloc::string::String, snapback4_core::value::Value>>`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
3.538 | 3.538 | `0x3a990`
1.670 | 1.670 | `_free [Mach-O import stub]`
1.625 | 1.625 | `0x3c878`
0.898 | 0.898 | `0x3a9ec`
0.809 | 0.842 | `__rustc::__rdl_alloc`
0.751 | 0.751 | `_malloc [Mach-O import stub]`
0.733 | 0.733 | `0x40110`
0.709 | 0.709 | `0x3a9e0`
0.695 | 0.695 | `0x3aa4c`
0.679 | 0.679 | `0x3f540`
0.663 | 0.663 | `0x3aac4`
0.658 | 0.658 | `0x3f51c`
0.647 | 0.647 | `0x3aaf8`
0.617 | 1.458 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
0.614 | 0.614 | `0x3f4fc`
0.546 | 0.546 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.533 | 0.533 | `0x3c8fc`
0.517 | 0.517 | `0x40134`
0.507 | 0.507 | `0x4015c`
0.479 | 0.479 | `0x3c8e0`
0.468 | 0.468 | `0x3c918`
0.454 | 0.454 | `0x3c9f8`
0.423 | 0.423 | `0x3aa94`
0.420 | 0.420 | `0x3c898`
0.394 | 0.394 | `0x3f568`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
14.209 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
14.209 | 0.032 | `<alloc::alloc::Global>::alloc_impl_runtime`
14.209 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
14.176 | 0.239 | `alloc::alloc::alloc`
12.702 | 0.000 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
12.702 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
7.921 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
7.921 | 0.000 | `alloc::alloc::dealloc_nonnull`
7.921 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
7.921 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
5.172 | 0.228 | `<alloc::collections::btree::map::BTreeMap<_, _, _> as core::clone::Clone>::clone::clone_subtree::<alloc::string::String, snapback4_core::value::Value, alloc::alloc::Global>`
3.846 | 0.065 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
3.538 | 3.538 | `0x3a990`
3.027 | 0.000 | `0x40357`
2.612 | 0.000 | `alloc::alloc::realloc_nonnull`
2.574 | 0.000 | `0x3fb2b`
1.737 | 0.000 | `<alloc::alloc::Global>::grow_impl`
1.737 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::grow`
1.737 | 0.000 | `<alloc::alloc::Global>::grow_impl_runtime`
1.670 | 1.670 | `_free [Mach-O import stub]`
1.625 | 1.625 | `0x3c878`
1.534 | 0.000 | `<alloc::collections::btree::navigate::LazyLeafRange<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::deallocating_end::<alloc::alloc::Global>`
1.501 | 0.000 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::deallocating_end::<alloc::alloc::Global>`
1.501 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::LeafOrInternal>>::deallocate_and_ascend::<alloc::alloc::Global>`
1.458 | 0.617 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.879 | 0.000 | `test::run_test::{closure#1}`
99.879 | 0.000 | `diet_timing::diet_hot_paths`
99.879 | 0.000 | `test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>>`
99.879 | 0.000 | `test::run_test::{closure#0}`
99.879 | 0.000 | `test::run_test_in_process`
99.879 | 0.000 | `diet_timing::diet_hot_paths::{closure#0}`
99.879 | 0.000 | `test::run_test_in_process::{closure#0}`
0.121 | 0.000 | `test::test_main_inner::<test::test_main_static::{closure#0}>`
0.121 | 0.000 | `test::test_main_static`
0.081 | 0.000 | `diet_timing::diet_hot_paths::{closure#1}`
0.078 | 0.000 | `test::run_tests::<test::console::run_tests_console::{closure#2}>`
0.078 | 0.000 | `test::console::run_tests_console`
0.043 | 0.000 | `test::cli::parse_opts`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
11.296 | 11.296 | `_platform_memcmp`
7.830 | 7.830 | `_platform_memmove`
1.903 | 1.903 | `_memcmp [Mach-O import stub]`
1.181 | 1.181 | `_memcpy [Mach-O import stub]`
0.324 | 0.324 | `mach_absolute_time`
0.107 | 0.107 | `_kernelrpc_mach_vm_deallocate_trap`
0.082 | 0.082 | `mach_msg2_trap`
0.078 | 0.078 | `semaphore_wait_trap`
0.049 | 0.049 | `_memmove [Mach-O import stub]`
0.040 | 0.040 | `_kernelrpc_mach_vm_map_trap`
0.016 | 0.032 | `<u64>::_fmt_inner`
0.016 | 0.048 | `<u64>::_fmt`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.879 | 0.000 | `_pthread_start`
11.296 | 11.296 | `_platform_memcmp`
7.830 | 7.830 | `_platform_memmove`
1.903 | 1.903 | `_memcmp [Mach-O import stub]`
1.317 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
1.181 | 1.181 | `_memcpy [Mach-O import stub]`
0.324 | 0.324 | `mach_absolute_time`
0.121 | 0.000 | `main`
0.121 | 0.000 | `start`
0.107 | 0.000 | `mach_vm_deallocate`
0.107 | 0.107 | `_kernelrpc_mach_vm_deallocate_trap`
0.082 | 0.000 | `mach_vm_deferred_reclamation_buffer_resize`
0.082 | 0.000 | `mach_msg2_internal`
0.082 | 0.000 | `mach_vm_reclaim_ring_resize`
0.082 | 0.082 | `mach_msg2_trap`
0.078 | 0.078 | `semaphore_wait_trap`
0.049 | 0.000 | `mach_vm_reclaim_try_cancel`
0.049 | 0.049 | `_memmove [Mach-O import stub]`
0.048 | 0.016 | `<u64>::_fmt`
0.040 | 0.040 | `_kernelrpc_mach_vm_map_trap`
0.040 | 0.000 | `mach_vm_map`
0.032 | 0.016 | `<u64>::_fmt_inner`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
0.078 | 0.000 | `0x349b`
0.078 | 0.000 | `0x3b27`

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
1.245 | snapback4/crates/snapback4-device/src/memory_key.rs:37 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.399 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.324 | snapback4/crates/snapback4-device/src/memory_key.rs:36 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.292 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.259 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::escape`
0.243 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.226 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.209 | snapback4/crates/snapback4-core/src/schema.rs:None | `snapback4_core::schema::materialize_optional_fields`
0.195 | snapback4/crates/snapback4-core/src/value.rs:247 | `<snapback4_core::value::Value>::field`
0.194 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.180 | snapback4/crates/snapback4-core/src/key.rs:66 | `snapback4_core::key::escape`
0.178 | snapback4/crates/snapback4-device/src/memory_key.rs:38 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.178 | snapback4/crates/snapback4-core/src/schema.rs:565 | `<snapback4_core::schema::IndexComponent>::value`
0.177 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.145 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.114 | snapback4/crates/snapback4-core/src/schema.rs:533 | `<snapback4_core::schema::Index>::word_component::{closure#0}`
0.099 | snapback4/crates/snapback4-core/src/key.rs:33 | `snapback4_core::key::encode_one`
0.095 | snapback4/crates/snapback4-device/src/memory_index.rs:54 | `<snapback4_device::memory::compact_index::Index>::insert`
0.076 | snapback4/crates/snapback4-core/src/key.rs:30 | `snapback4_core::key::encode`
0.065 | snapback4/crates/snapback4-core/src/value.rs:42 | `<snapback4_core::value::ObjectFields as core::convert::From<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>>::from`
0.050 | snapback4/crates/snapback4-core/src/rows.rs:176 | `snapback4_core::rows::index_keys`
0.049 | snapback4/crates/snapback4-core/src/rows.rs:158 | `snapback4_core::rows::index_keys`
0.049 | snapback4/crates/snapback4-core/src/rows/caps.rs:47 | `snapback4_core::rows::caps::deltas`
0.049 | snapback4/crates/snapback4-device/src/memory_key.rs:41 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.048 | snapback4/crates/snapback4-device/src/memory.rs:151 | `<snapback4_device::memory::MemoryStore>::load::<alloc::vec::Vec<snapback4_device::memory::Change>>`
0.038 | snapback4/crates/snapback4-device/src/device/snapshot.rs:5 | `<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.033 | snapback4/crates/snapback4-core/src/meter.rs:119 | `<snapback4_core::meter::Meter>::new`
0.032 | snapback4/crates/snapback4-device/src/memory_key.rs:None | `<[(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)]>::binary_search_by::<<[(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)]>::partition_point<<snapback4_device::memory::compact_index::Index>::floor::{closure#0}>::{closure#0}>`
0.032 | snapback4/crates/snapback4-core/src/schema.rs:1453 | `snapback4_core::schema::materialize_optional_fields`
0.032 | snapback4/crates/snapback4-device/src/memory.rs:35 | `<<snapback4_device::memory::Change as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.032 | snapback4/crates/snapback4-core/src/key.rs:48 | `snapback4_core::key::encode_one`
0.032 | snapback4/crates/snapback4-core/src/rows.rs:185 | `snapback4_core::rows::index_values`
0.032 | snapback4/crates/snapback4-core/src/schema.rs:1472 | `snapback4_core::schema::row_image`
0.032 | snapback4/crates/snapback4-core/src/rows.rs:186 | `snapback4_core::rows::index_values`
0.032 | snapback4/crates/snapback4-core/src/rows.rs:150 | `snapback4_core::rows::index_key`
0.032 | snapback4/crates/snapback4-device/src/memory_key.rs:None | `<snapback4_device::memory::compact_key::Key>::suffix::{closure#0}`
0.032 | snapback4/crates/snapback4-core/src/schema.rs:1468 | `snapback4_core::schema::row_image::{closure#0}`
0.032 | snapback4/crates/snapback4-device/src/memory_index.rs:39 | `<snapback4_device::memory::compact_index::Index>::insert`
0.032 | snapback4/crates/snapback4-core/src/key.rs:29 | `snapback4_core::key::encode`
0.032 | snapback4/crates/snapback4-core/src/rows.rs:179 | `snapback4_core::rows::stored_index_keys`
0.032 | snapback4/crates/snapback4-device/src/device/media.rs:36 | `snapback4_device::device::media::media_type`
0.021 | snapback4/crates/snapback4-device/src/memory.rs:256 | `<snapback4_device::memory::MemoryStore>::check_contribution_rebuild`
0.019 | snapback4/crates/snapback4-core/src/schema.rs:199 | `<snapback4_core::schema::Schema>::table`
0.017 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::encode`
0.017 | snapback4/crates/snapback4-device/src/memory_key.rs:19 | `<snapback4_device::memory::compact_key::Key>::tails`
0.016 | snapback4/crates/snapback4-device/src/memory_key.rs:24 | `<snapback4_device::memory::compact_key::Key>::suffix::{closure#0}`
0.016 | snapback4/crates/snapback4-core/src/schema.rs:None | `<snapback4_core::schema::ColumnType>::is_optional`
0.016 | snapback4/crates/snapback4-core/src/schema.rs:1448 | `snapback4_core::schema::materialize_optional_fields`
0.016 | snapback4/crates/snapback4-device/src/memory.rs:438 | `<snapback4_device::memory::MemoryTx>::put_image`
0.016 | snapback4/crates/snapback4-core/src/rows.rs:181 | `snapback4_core::rows::stored_index_keys`
