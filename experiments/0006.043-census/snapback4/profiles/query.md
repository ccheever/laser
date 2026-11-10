# query

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 15002; sampled thread CPU: 14.836474 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 36.417%   5402.974 ms  dependency/std
 31.910%   4734.253 ms  system/other
 24.667%   3659.698 ms  allocator
  6.616%    981.640 ms  first-party
  0.384%     56.909 ms  first-party-unlocated
  0.007%      1.000 ms  unresolved

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
1.297 | 2.819 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
1.010 | 16.732 | `<snapback4_core::value::Value>::field`
0.537 | 0.537 | `<snapback4_core::value::Value>::as_object`
0.455 | 33.647 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.380 | 3.517 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.337 | 2.233 | `snapback4_core::key::unescape`
0.289 | 9.098 | `snapback4_core::schema::materialize_optional_fields`
0.276 | 33.460 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.200 | 0.200 | `<snapback4_core::maintain::Predicate>::steps`
0.185 | 4.222 | `snapback4_core::key::decode`
0.180 | 0.187 | `<snapback4_core::value::Value>::total_cmp`
0.160 | 2.822 | `<snapback4_device::memory::compact_index::Index>::range::{closure#2}`
0.159 | 0.763 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.100 | 0.935 | `<snapback4_device::memory::compact_key::Key>::bytes`
0.087 | 8.852 | `snapback4_core::schema::row_image`
0.083 | 1.565 | `<snapback4_core::maintain::Operand>::value`
0.080 | 5.081 | `<snapback4_core::engine::runner::Runner>::is_provisional`
0.060 | 0.067 | `<snapback4_core::schema::Table>::expiry_column`
0.060 | 0.073 | `<snapback4_device::memory::Image as core::ops::deref::Deref>::deref`
0.054 | 9.717 | `<snapback4_core::schema::Table>::deadline`
0.053 | 0.511 | `<snapback4_core::value::ObjectFields as core::convert::From<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>>::from`
0.053 | 19.186 | `<snapback4_core::engine::runner::Runner>::live_contribution`
0.047 | 99.873 | `<snapback4_core::engine::runner::Runner>::live_aggregate_inner`
0.040 | 0.307 | `snapback4_core::key::upper_bound`
0.040 | 0.047 | `snapback4_core::key::escape`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.993 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::query_with_coverage`
99.993 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::query`
99.993 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::query_observation`
99.993 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::query_observation_search::{closure#0}`
99.993 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::query_observation_search`
99.987 | 0.000 | `snapback4_core::engine::local::observe_query`
99.953 | 0.000 | `<snapback4_core::engine::runner::Runner>::run`
99.953 | 0.000 | `snapback4_core::engine::local::observe_query::{closure#1}`
99.946 | 0.000 | `<snapback4_core::engine::runner::Runner>::statements::{closure#0}`
99.946 | 0.000 | `<snapback4_core::engine::runner::Runner>::statements`
99.946 | 0.000 | `<snapback4_core::engine::runner::Runner>::run::{closure#5}`
99.933 | 0.000 | `<snapback4_core::engine::runner::Runner>::binding_expr`
99.926 | 0.000 | `<snapback4_core::engine::runner::Runner>::expr`
99.926 | 0.000 | `<snapback4_core::engine::runner::Runner>::presence_expr`
99.920 | 0.000 | `<snapback4_core::engine::runner::Runner>::get_inner`
99.920 | 0.000 | `<snapback4_core::engine::runner::Runner>::get`
99.920 | 0.000 | `<snapback4_core::engine::runner::Runner>::get_uncached`
99.886 | 0.000 | `<snapback4_core::engine::runner::Runner>::get_prepared`
99.886 | 0.000 | `<snapback4_core::engine::runner::Runner>::get_inner::{closure#3}`
99.880 | 0.000 | `<snapback4_core::engine::runner::Runner>::authorized_point`
99.873 | 0.000 | `<snapback4_core::engine::runner::Runner>::live_aggregate_prepaid`
99.873 | 0.047 | `<snapback4_core::engine::runner::Runner>::live_aggregate_inner`
50.796 | 0.007 | `<snapback4_core::engine::authorized_scan::GuardedRows>::scan`
50.796 | 0.000 | `<snapback4_core::engine::runner::Runner>::metered_scan::<alloc::vec::Vec<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, <snapback4_core::engine::runner::Runner>::live_aggregate_inner::{closure#1}>`
50.796 | 0.000 | `<snapback4_core::engine::runner::Runner>::live_aggregate_inner::{closure#1}`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.195 | 0.415 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.182 | 1.532 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.007 | 49.712 | `<snapback4_device::memory::MemoryTx>::range`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
49.712 | 0.007 | `<snapback4_device::memory::MemoryTx>::range`
1.532 | 0.182 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.415 | 0.195 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.007 | 0.000 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::engine::authorized_point::AuthorizedRow>, <snapback4_core::engine::runner::Runner>::authorized_point::{closure#2}>`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
2.557 | 3.895 | `<serde_json::read::SliceRead>::skip_to_escape`
2.310 | 14.306 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<str>`
1.742 | 8.352 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
1.465 | 4.455 | `<alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry`
1.270 | 1.270 | `<serde_json::read::SliceRead as serde_json::read::Read>::peek`
1.265 | 6.084 | `<serde_json::read::StrRead as serde_json::read::Read>::parse_str`
1.265 | 30.181 | `<u8 as core::slice::cmp::SliceOrd>::compare`
1.136 | 8.058 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
1.121 | 2.039 | `<serde_json::de::Deserializer<serde_json::read::StrRead>>::parse_whitespace`
1.085 | 7.498 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (alloc::string::String, alloc::string::String), snapback4_device::memory::Image, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<(alloc::string::String, alloc::string::String)>`
1.052 | 1.052 | `<serde_json::de::MapAccess<_> as serde_core::de::MapAccess>::next_key_seed::has_next_key::<serde_json::read::StrRead>`
0.999 | 0.999 | `<u64>::wrapping_sub`
0.840 | 4.658 | `<serde_json::de::VariantAccess<serde_json::read::StrRead> as serde_core::de::EnumAccess>::variant_seed::<core::marker::PhantomData<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Field>>`
0.838 | 5.631 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<alloc::string::String>`
0.828 | 11.875 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>::insert`
0.774 | 0.794 | `core::str::validations::run_utf8_validation`
0.658 | 33.587 | `<&mut serde_json::de::Deserializer<serde_json::read::StrRead> as serde_core::de::Deserializer>::deserialize_enum::<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor>`
0.614 | 4.819 | `<serde_json::read::SliceRead>::parse_str_bytes::<str, <serde_json::read::StrRead as serde_json::read::Read>::parse_str::{closure#0}>`
0.553 | 3.488 | `<alloc::raw_vec::RawVecInner>::finish_grow`
0.546 | 6.592 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>::entry`
0.535 | 1.738 | `<alloc::collections::btree::map::IntoIter<alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::dying_next`
0.526 | 0.526 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::keys`
0.502 | 0.502 | `<isize as core::cmp::Ord>::cmp`
0.423 | 0.695 | `<[u8] as core::cmp::PartialEq>::eq`
0.395 | 6.032 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::search_tree::<alloc::string::String>`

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
49.209 | 0.013 | `<alloc::vec::Vec<(snapback4_core::value::Value, alloc::vec::Vec<u8>)> as alloc::vec::spec_from_iter::SpecFromIter<(snapback4_core::value::Value, alloc::vec::Vec<u8>), core::iter::adapters::filter_map::FilterMap<core::iter::adapters::take::Take<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}>>, <snapback4_device::memory::MemoryTx>::range::{closure#0}>>>::from_iter`
49.195 | 0.000 | `<alloc::vec::Vec<(snapback4_core::value::Value, alloc::vec::Vec<u8>)> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<(snapback4_core::value::Value, alloc::vec::Vec<u8>), core::iter::adapters::filter_map::FilterMap<core::iter::adapters::take::Take<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}>>, <snapback4_device::memory::MemoryTx>::range::{closure#0}>>>::from_iter`
48.504 | 0.000 | `<core::iter::adapters::take::Take<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}>> as core::iter::traits::iterator::Iterator>::find_map::<(snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>`
48.504 | 0.000 | `<core::iter::adapters::filter_map::FilterMap<core::iter::adapters::take::Take<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}>>, <snapback4_device::memory::MemoryTx>::range::{closure#0}> as core::iter::traits::iterator::Iterator>::next`
48.498 | 0.000 | `<core::iter::adapters::take::Take<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}>> as core::iter::traits::iterator::Iterator>::try_fold::<(), core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>`
48.431 | 0.050 | `<core::iter::adapters::map::Map<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}> as core::iter::traits::iterator::Iterator>::try_fold::<(), <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.381 | 0.000 | `<core::iter::adapters::flatten::FlattenCompat<core::iter::adapters::map::Map<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>> as core::iter::traits::iterator::Iterator>::try_fold::<(), core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.381 | 0.000 | `<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}> as core::iter::traits::iterator::Iterator>::try_fold::<(), core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.381 | 0.000 | `<core::iter::adapters::filter::Filter<core::iter::adapters::flatten::FlatMap<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}> as core::iter::traits::iterator::Iterator>::try_fold::<(), core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.363 | 0.053 | `<core::iter::adapters::flatten::FlattenCompat<core::iter::adapters::map::Map<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::vec::Vec<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>)>, <snapback4_device::memory::compact_index::Index>::range::{closure#1}>, core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>>>::iter_try_fold::<(), <core::iter::adapters::flatten::FlattenCompat<_, _> as core::iter::traits::iterator::Iterator>::try_fold::flatten<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.303 | 0.000 | `<core::iter::adapters::flatten::FlattenCompat<_, _> as core::iter::traits::iterator::Iterator>::try_fold::flatten::<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)>, (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}`
48.303 | 0.019 | `<core::slice::iter::Iter<(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>)> as core::iter::traits::iterator::Iterator>::try_fold::<(), &mut core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}, core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>>`
48.190 | 0.338 | `<&mut core::iter::adapters::filter::filter_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#2}, core::iter::adapters::map::map_try_fold<&(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>), (&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>>, <snapback4_device::memory::compact_index::Index>::range::{closure#3}, <core::iter::adapters::take::Take<_> as core::iter::traits::iterator::Iterator>::try_fold::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (), core::ops::control_flow::ControlFlow<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, core::iter::traits::iterator::Iterator::find_map::check<(&snapback4_device::memory::compact_key::Key, &alloc::rc::Rc<str>), (snapback4_core::value::Value, alloc::vec::Vec<u8>), &mut <snapback4_device::memory::MemoryTx>::range::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0}>::{closure#0} as core::ops::function::FnMut<((), &(snapback4_device::memory::compact_key::Key, alloc::rc::Rc<str>))>>::call_mut`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
3.195 | 3.195 | `0x3a990`
3.155 | 3.155 | `0x3c878`
1.080 | 1.080 | `_free [Mach-O import stub]`
0.974 | 1.903 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
0.846 | 0.846 | `0x3f4fc`
0.752 | 0.752 | `0x3a9e0`
0.689 | 0.689 | `0x40110`
0.653 | 0.653 | `0x3a9ec`
0.649 | 0.649 | `0x3f51c`
0.606 | 0.606 | `0x3aac4`
0.593 | 0.593 | `_malloc [Mach-O import stub]`
0.519 | 0.519 | `0x3aaf8`
0.518 | 0.518 | `0x3aa94`
0.515 | 0.515 | `0x40134`
0.456 | 0.456 | `__rustc::__rdl_alloc`
0.440 | 0.440 | `0x3aa4c`
0.434 | 0.434 | `0x3c9f8`
0.403 | 0.403 | `0x3c8fc`
0.392 | 0.392 | `0x3c9c4`
0.389 | 0.389 | `0x4015c`
0.364 | 0.364 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.360 | 0.360 | `0x3aa04`
0.347 | 0.347 | `0x3c8cc`
0.341 | 0.341 | `0x3f540`
0.327 | 0.327 | `0x3f568`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
10.851 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
10.851 | 0.010 | `<alloc::alloc::Global>::alloc_impl_runtime`
10.851 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
10.841 | 0.000 | `alloc::alloc::alloc`
10.091 | 0.013 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
10.091 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
7.403 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
7.403 | 0.007 | `alloc::alloc::dealloc_nonnull`
7.403 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
7.403 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
3.195 | 3.195 | `0x3a990`
3.155 | 3.155 | `0x3c878`
1.903 | 0.974 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
1.477 | 0.067 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
1.081 | 0.000 | `<alloc::collections::btree::node::LeafNode<alloc::string::String, snapback4_core::value::Value>>::new::<alloc::alloc::Global>`
1.081 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Owned, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>>::new_leaf::<alloc::alloc::Global>`
1.080 | 1.080 | `_free [Mach-O import stub]`
0.870 | 0.000 | `<alloc::collections::btree::navigate::LazyLeafRange<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::deallocating_end::<alloc::alloc::Global>`
0.846 | 0.846 | `0x3f4fc`
0.830 | 0.000 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::deallocating_end::<alloc::alloc::Global>`
0.830 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::LeafOrInternal>>::deallocate_and_ascend::<alloc::alloc::Global>`
0.768 | 0.000 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert::<alloc::alloc::Global>`
0.752 | 0.752 | `0x3a9e0`
0.689 | 0.689 | `0x40110`
0.653 | 0.653 | `0x3a9ec`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
100.000 | 0.000 | `census_query::main`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
24.529 | 24.529 | `_platform_memcmp`
4.138 | 4.138 | `_memcmp [Mach-O import stub]`
2.736 | 2.736 | `_platform_memmove`
0.453 | 0.453 | `_memcpy [Mach-O import stub]`
0.033 | 0.033 | `mach_absolute_time`
0.020 | 0.020 | `<usize>::wrapping_sub`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
100.000 | 0.000 | `main`
100.000 | 0.000 | `start`
24.529 | 24.529 | `_platform_memcmp`
4.138 | 4.138 | `_memcmp [Mach-O import stub]`
2.736 | 2.736 | `_platform_memmove`
0.453 | 0.453 | `_memcpy [Mach-O import stub]`
0.398 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
0.033 | 0.033 | `mach_absolute_time`
0.020 | 0.020 | `<usize>::wrapping_sub`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.007 | 0.007 | `0x1110`

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
0.007 | 0.000 | `0xf0ff`
0.007 | 0.007 | `0x1110`

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
0.921 | snapback4/crates/snapback4-device/src/memory_key.rs:37 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.805 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.537 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.455 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.281 | snapback4/crates/snapback4-device/src/memory_key.rs:38 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.276 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.226 | snapback4/crates/snapback4-core/src/maintain.rs:66 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.205 | snapback4/crates/snapback4-core/src/value.rs:247 | `<snapback4_core::value::Value>::field`
0.203 | snapback4/crates/snapback4-core/src/key.rs:137 | `snapback4_core::key::unescape`
0.160 | snapback4/crates/snapback4-device/src/memory_index.rs:None | `<snapback4_device::memory::compact_index::Index>::range::{closure#2}`
0.154 | snapback4/crates/snapback4-core/src/schema.rs:None | `snapback4_core::schema::materialize_optional_fields`
0.153 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.147 | snapback4/crates/snapback4-core/src/maintain.rs:79 | `<snapback4_core::maintain::Predicate>::steps`
0.107 | snapback4/crates/snapback4-core/src/maintain.rs:77 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.087 | snapback4/crates/snapback4-core/src/key.rs:136 | `snapback4_core::key::unescape`
0.080 | snapback4/crates/snapback4-core/src/value.rs:291 | `<snapback4_core::value::Value>::total_cmp`
0.073 | snapback4/crates/snapback4-core/src/schema.rs:1464 | `snapback4_core::schema::materialize_optional_fields`
0.067 | snapback4/crates/snapback4-core/src/key.rs:130 | `snapback4_core::key::decode`
0.067 | snapback4/crates/snapback4-device/src/memory_key.rs:27 | `<snapback4_device::memory::compact_key::Key>::bytes`
0.060 | snapback4/crates/snapback4-core/src/value.rs:265 | `<snapback4_core::value::Value>::total_cmp`
0.060 | snapback4/crates/snapback4-core/src/key.rs:105 | `snapback4_core::key::decode`
0.060 | snapback4/crates/snapback4-core/src/schema/through.rs:31 | `<snapback4_core::schema::Table>::expiry_column`
0.060 | snapback4/crates/snapback4-core/src/schema.rs:1468 | `snapback4_core::schema::row_image`
0.060 | snapback4/crates/snapback4-device/src/memory.rs:49 | `<snapback4_device::memory::Image as core::ops::deref::Deref>::deref`
0.052 | snapback4/crates/snapback4-core/src/maintain.rs:43 | `<snapback4_core::maintain::Operand>::value`
0.048 | snapback4/crates/snapback4-device/src/memory_key.rs:None | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.047 | snapback4/crates/snapback4-core/src/engine/live_aggregate.rs:78 | `<snapback4_core::engine::runner::Runner>::live_contribution`
0.040 | snapback4/crates/snapback4-core/src/maintain.rs:80 | `<snapback4_core::maintain::Predicate>::steps`
0.040 | snapback4/crates/snapback4-core/src/engine/read_auth.rs:10 | `<snapback4_core::engine::runner::Runner>::is_provisional`
0.040 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::UnitVariantAccess<serde_json::read::StrRead>>`
0.035 | snapback4/crates/snapback4-core/src/schema.rs:1453 | `snapback4_core::schema::materialize_optional_fields`
0.034 | snapback4/crates/snapback4-device/src/memory_key.rs:29 | `<snapback4_device::memory::compact_key::Key>::bytes`
0.033 | snapback4/crates/snapback4-core/src/schema/through.rs:38 | `<snapback4_core::schema::Table>::deadline`
0.033 | snapback4/crates/snapback4-core/src/engine/live_aggregate.rs:None | `<snapback4_core::engine::runner::Runner>::live_aggregate_inner`
0.033 | snapback4/crates/snapback4-core/src/maintain.rs:65 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.033 | snapback4/crates/snapback4-core/src/maintain.rs:108 | `<snapback4_core::schema::Maintain>::selected`
0.033 | snapback4/crates/snapback4-device/src/memory_key.rs:41 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.031 | snapback4/crates/snapback4-core/src/key.rs:107 | `snapback4_core::key::decode`
0.027 | snapback4/crates/snapback4-core/src/schema.rs:1468 | `snapback4_core::schema::row_image::{closure#0}`
0.027 | snapback4/crates/snapback4-core/src/key.rs:79 | `snapback4_core::key::upper_bound`
0.027 | snapback4/crates/snapback4-core/src/value.rs:42 | `<snapback4_core::value::ObjectFields as core::convert::From<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>>::from`
0.027 | snapback4/crates/snapback4-core/src/engine/read_auth.rs:11 | `<snapback4_core::engine::runner::Runner>::is_provisional`
0.027 | snapback4/crates/snapback4-core/src/value.rs:177 | `<snapback4_core::value::Value>::as_str`
0.027 | snapback4/crates/snapback4-device/src/memory.rs:575 | `<snapback4_device::memory::MemoryTx>::range::{closure#0}`
0.027 | snapback4/crates/snapback4-core/src/key.rs:103 | `snapback4_core::key::decode`
0.027 | snapback4/crates/snapback4-core/src/meter.rs:None | `<snapback4_core::meter::Ceilings>::of`
0.027 | snapback4/crates/snapback4-core/src/schema.rs:1448 | `snapback4_core::schema::materialize_optional_fields`
0.027 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::escape`
0.027 | snapback4/crates/snapback4-core/src/value.rs:43 | `<snapback4_core::value::ObjectFields as core::convert::From<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>>::from`
0.027 | snapback4/crates/snapback4-core/src/value.rs:253 | `<snapback4_core::value::Value>::total_cmp`
