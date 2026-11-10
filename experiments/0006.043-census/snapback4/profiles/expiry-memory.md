# expiry-memory

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 5228; sampled thread CPU: 5.172343 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 40.417%   2090.515 ms  dependency/std
 25.584%   1323.314 ms  allocator
 24.687%   1276.917 ms  system/other
  8.055%    416.630 ms  first-party
  1.240%     64.122 ms  first-party-unlocated
  0.016%      0.845 ms  unresolved

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.803 | 1.365 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.651 | 9.393 | `<snapback4_core::value::Value>::field`
0.630 | 0.630 | `<snapback4_core::value::Value>::as_object`
0.532 | 1.785 | `snapback4_core::key::escape`
0.410 | 0.410 | `snapback4_core::engine::write::target::column_copy_ceiling`
0.325 | 2.206 | `snapback4_core::key::encode_one`
0.289 | 3.494 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.153 | 1.826 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.153 | 0.515 | `<snapback4_device::memory::Dirty as core::cmp::Ord>::cmp`
0.148 | 9.490 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.134 | 0.134 | `<snapback4_core::value::disclosed::Disclosed>::visible`
0.134 | 9.414 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.134 | 0.364 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.115 | 4.911 | `snapback4_core::rows::index_values`
0.096 | 0.096 | `snapback4_core::engine::validate::fits`
0.096 | 1.888 | `snapback4_core::schema::reservations::reservation`
0.095 | 0.095 | `<snapback4_core::value::Value>::retained_heap`
0.093 | 10.231 | `snapback4_core::rows::index_keys`
0.077 | 0.077 | `<snapback4_core::schema::ColumnType>::contains_asset`
0.077 | 0.115 | `<snapback4_core::meter::Meter>::charge`
0.077 | 0.077 | `<snapback4_core::maintain::Predicate>::steps`
0.077 | 0.735 | `<snapback4_device::memory::compact_key::Key>::packed`
0.076 | 0.092 | `snapback4_core::value::validate_identities`
0.072 | 0.110 | `<snapback4_core::schema::Schema>::is_recount_work`
0.069 | 0.088 | `<snapback4_core::schema::RuleExpr as core::clone::Clone>::clone`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
53.397 | 0.000 | `<snapback4_core::engine::Engine>::seed::<core::iter::adapters::map::Map<core::ops::range::Range<usize>, expiring_counts::scale<expiring_counts::common::Memory>::{closure#0}>>`
53.397 | 0.000 | `<snapback4_core::engine::Engine>::seed_at::<core::iter::adapters::map::Map<core::ops::range::Range<usize>, expiring_counts::scale<expiring_counts::common::Memory>::{closure#0}>>`
50.521 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert`
50.521 | 0.000 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>`
49.632 | 0.019 | `<snapback4_core::engine::runner::Runner>::upsert_attempt`
49.632 | 0.000 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}`
49.632 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert::{closure#0}`
48.666 | 0.000 | `<snapback4_core::engine::runner::Runner>::insert_upsert`
48.647 | 0.000 | `<snapback4_core::engine::runner::Runner>::insert_attempt`
27.078 | 0.000 | `<snapback4_core::engine::runner::Runner>::maintain`
25.952 | 0.023 | `<snapback4_core::engine::runner::Runner>::maintain_scratch::<(), <snapback4_core::engine::runner::Runner>::maintain::{closure#2}>`
25.928 | 0.000 | `<snapback4_core::engine::runner::Runner>::maintain::{closure#2}`
25.909 | 0.038 | `<snapback4_core::engine::runner::Runner>::maintain_one`
24.106 | 0.038 | `<snapback4_core::engine::runner::Runner>::apply_aggregate`
22.530 | 0.000 | `<snapback4_core::engine::authorized_scan::GuardedRows>::put`
22.511 | 0.000 | `<snapback4_core::store::Tx>::put`
13.941 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply`
13.941 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication_inner`
13.941 | 0.000 | `<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication`
13.568 | 0.019 | `<snapback4_core::engine::runner::Runner>::maintain_scratch::<u64, <snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}>`
13.549 | 0.000 | `<snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}`
10.231 | 0.093 | `snapback4_core::rows::index_keys`
9.579 | 0.000 | `<snapback4_device::memory::MemoryTx as snapback4_device::store::DeviceTx>::replace_rows::<<snapback4_device::device::Device<snapback4_device::memory::MemoryStore>>::apply_publication_inner::{closure#4}>`
9.490 | 0.148 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
9.414 | 0.134 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.326 | 1.452 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.282 | 2.662 | `snapback4_core::engine::validate::validate_image`
0.214 | 22.511 | `<snapback4_core::store::Tx>::put_indexed`
0.193 | 31.631 | `<snapback4_core::engine::runner::Runner>::row_changed`
0.058 | 0.172 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.038 | 0.091 | `<snapback4_core::engine::runner::Runner>::contribution_heap`
0.038 | 0.491 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::fetch::{closure#1}>`
0.019 | 0.019 | `<snapback4_core::schema::Maintain as core::clone::Clone>::clone`
0.019 | 3.711 | `<snapback4_core::store::Tx>::scan_keys`
0.019 | 0.019 | `<snapback4_device::memory::MemoryTx>::set_meta_value`
0.019 | 0.019 | `snapback4_core::rows::disclosed::column`
0.013 | 0.013 | `snapback4_lang::bind::intent_walk::expression::<snapback4_lang::bind::intent::plan::{closure#11}>`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
31.631 | 0.193 | `<snapback4_core::engine::runner::Runner>::row_changed`
22.511 | 0.214 | `<snapback4_core::store::Tx>::put_indexed`
3.711 | 0.019 | `<snapback4_core::store::Tx>::scan_keys`
2.662 | 0.282 | `snapback4_core::engine::validate::validate_image`
2.219 | 0.000 | `<snapback4_device::memory::MemoryTx>::range`
1.452 | 0.326 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.491 | 0.038 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::fetch::{closure#1}>`
0.477 | 0.000 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<bool, <snapback4_core::engine::runner::Runner>::check_rule::{closure#1}>`
0.362 | 0.000 | `<snapback4_core::engine::runner::Runner>::aggregate_source_present::{closure#0}`
0.191 | 0.000 | `snapback4_core::engine::rules::timeline`
0.172 | 0.058 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.091 | 0.038 | `<snapback4_core::engine::runner::Runner>::contribution_heap`
0.091 | 0.000 | `<snapback4_core::partition::pending::PendingEvents>::withdraw`
0.039 | 0.000 | `<snapback4_core::engine::runner::Runner>::charge_source_indexes`
0.024 | 0.000 | `<snapback4_core::engine::runner::Runner>::rebuild_maintain`
0.019 | 0.019 | `<snapback4_core::schema::Maintain as core::clone::Clone>::clone`
0.019 | 0.019 | `<snapback4_device::memory::MemoryTx>::set_meta_value`
0.019 | 0.019 | `snapback4_core::rows::disclosed::column`
0.013 | 0.013 | `snapback4_lang::bind::intent_walk::expression::<snapback4_lang::bind::intent::plan::{closure#11}>`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
2.031 | 14.632 | `sqlite3VdbeExec`
1.659 | 7.997 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<str>`
1.136 | 1.136 | `<alloc::raw_vec::RawVecInner>::capacity`
0.936 | 14.797 | `<u8 as core::slice::cmp::SliceOrd>::compare`
0.876 | 3.419 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
0.850 | 1.743 | `sqlite3VdbeRecordCompareWithSkip`
0.846 | 2.348 | `serde_json::ser::format_escaped_str_contents::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
0.805 | 0.805 | `vdbeRecordCompareInt`
0.801 | 4.026 | `sqlite3BtreeIndexMoveto`
0.799 | 1.296 | `<serde_json::read::SliceRead>::skip_to_escape`
0.570 | 0.570 | `<isize as core::cmp::Ord>::cmp`
0.553 | 8.088 | `<alloc::vec::Vec<u8>>::append_elements`
0.537 | 3.780 | `<alloc::string::String as core::clone::Clone>::clone`
0.456 | 6.364 | `<alloc::raw_vec::RawVecInner>::finish_grow`
0.430 | 3.258 | `serde_json::ser::format_escaped_str::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
0.401 | 0.401 | `<u64>::wrapping_sub`
0.385 | 3.643 | `<serde_json::read::SliceRead>::parse_str_bytes::<str, <serde_json::read::StrRead as serde_json::read::Read>::parse_str::{closure#0}>`
0.363 | 1.369 | `<alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry`
0.361 | 3.380 | `<alloc::collections::btree::map::BTreeMap<alloc::string::String, snapback4_core::value::Value>>::insert`
0.343 | 0.744 | `<alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, serde_json::value::Value>>::insert_entry`
0.337 | 0.489 | `vdbeUnbind`
0.268 | 0.268 | `<serde_json::read::SliceRead as serde_json::read::Read>::peek`
0.267 | 4.571 | `core::fmt::write`
0.264 | 4.526 | `<alloc::raw_vec::RawVecInner>::deallocate`
0.263 | 1.136 | `<serde_json::de::VariantAccess<serde_json::read::StrRead> as serde_core::de::EnumAccess>::variant_seed::<core::marker::PhantomData<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Field>>`

## dependency/std: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.600 | 0.000 | `<std::sys::thread::unix::Thread>::new::thread_start`
99.600 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
99.600 | 0.000 | `<fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once`
99.600 | 0.000 | `std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>>`
99.600 | 0.000 | `<expiring_counts::scale_memory::{closure#0} as core::ops::function::FnOnce<()>>::call_once`
99.600 | 0.000 | `std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>>`
99.600 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
99.600 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
99.600 | 0.000 | `std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()>`
99.600 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
99.600 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}`
99.600 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}`
99.600 | 0.000 | `<alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once`
99.600 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
99.600 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
99.600 | 0.000 | `<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0}`
49.632 | 0.000 | `<core::result::Result<(), snapback4_core::error::RuntimeError>>::and_then::<(), <snapback4_core::engine::runner::Runner>::target_attempt<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}>`
15.072 | 0.058 | `sqlite3_step`
14.968 | 0.120 | `sqlite3Step`
14.797 | 0.936 | `<u8 as core::slice::cmp::SliceOrd>::compare`
14.797 | 0.000 | `<[u8] as core::cmp::Ord>::cmp`
14.632 | 2.031 | `sqlite3VdbeExec`
13.588 | 0.000 | `<rusqlite::raw_statement::RawStatement>::step`
12.951 | 0.036 | `<rusqlite::statement::Statement>::execute::<&[&dyn rusqlite::types::to_sql::ToSql]>`
11.830 | 0.000 | `<rusqlite::statement::Statement>::execute_with_bound_parameters`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.993 | 0.993 | `0x3c878`
0.903 | 0.903 | `_free [Mach-O import stub]`
0.747 | 0.747 | `0x3a9e0`
0.555 | 0.555 | `0x3f4fc`
0.535 | 0.535 | `0x3c8cc`
0.485 | 0.581 | `__rustc::__rdl_alloc`
0.485 | 0.485 | `0x3a9ec`
0.449 | 0.449 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.441 | 0.441 | `0x3f540`
0.422 | 0.422 | `0x40110`
0.408 | 0.408 | `0x3c8e0`
0.407 | 0.407 | `0x3aa94`
0.397 | 0.397 | `0x3c97c`
0.381 | 0.381 | `0x3aac4`
0.380 | 0.380 | `0x3ab6c`
0.377 | 0.377 | `0x3c948`
0.374 | 0.374 | `0x3c9c4`
0.364 | 0.364 | `0x387f8`
0.363 | 0.363 | `0x3f568`
0.363 | 0.363 | `0x40134`
0.361 | 0.361 | `0x3f51c`
0.347 | 0.347 | `0x3aaf8`
0.344 | 0.573 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<alloc::string::String, snapback4_core::value::Value>>::insert_entry::{closure#0}>`
0.328 | 0.328 | `_malloc [Mach-O import stub]`
0.325 | 0.325 | `0x3aa4c`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
8.102 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
8.102 | 0.038 | `<alloc::alloc::Global>::alloc_impl_runtime`
8.102 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
8.045 | 0.077 | `alloc::alloc::alloc`
7.123 | 0.000 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
7.123 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
5.284 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
5.284 | 0.000 | `alloc::alloc::dealloc_nonnull`
5.284 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
5.284 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
4.392 | 0.096 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
3.915 | 0.000 | `0x40357`
3.705 | 0.000 | `alloc::alloc::realloc_nonnull`
3.514 | 0.000 | `0x3fb2b`
3.066 | 0.000 | `<alloc::alloc::Global>::grow_impl`
3.066 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::grow`
3.066 | 0.000 | `<alloc::alloc::Global>::grow_impl_runtime`
0.995 | 0.000 | `0x4028b`
0.993 | 0.993 | `0x3c878`
0.903 | 0.903 | `_free [Mach-O import stub]`
0.880 | 0.000 | `0x30413`
0.747 | 0.747 | `0x3a9e0`
0.695 | 0.000 | `0x3038f`
0.639 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::shrink`
0.639 | 0.000 | `<alloc::alloc::Global>::shrink_impl_runtime`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.600 | 0.000 | `test::run_test::{closure#1}`
99.600 | 0.000 | `expiring_counts::scale_memory`
99.600 | 0.000 | `test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>>`
99.600 | 0.000 | `test::run_test::{closure#0}`
99.600 | 0.000 | `test::run_test_in_process`
99.600 | 0.000 | `expiring_counts::scale_memory::{closure#0}`
99.600 | 0.000 | `test::run_test_in_process::{closure#0}`
99.496 | 0.000 | `expiring_counts::scale::<expiring_counts::common::Memory>`
25.207 | 0.000 | `expiring_counts::snapshot::<snapback4_device::memory::MemoryStore>`
12.546 | 0.000 | `<expiring_counts::common::Memory as expiring_counts::common::Host>::open`
1.587 | 0.000 | `expiring_counts::snapshot::<snapback4_core::store::Store>::{closure#1}`
1.138 | 0.000 | `expiring_counts::common::compile`
0.739 | 0.000 | `<expiring_counts::common::Memory as expiring_counts::common::Host>::close`
0.572 | 0.000 | `expiring_counts::scale::<expiring_counts::common::Memory>::{closure#0}`
0.572 | 0.000 | `expiring_counts::row`
0.400 | 0.000 | `test::test_main_inner::<test::test_main_static::{closure#0}>`
0.400 | 0.000 | `test::test_main_static`
0.345 | 0.000 | `test::run_tests::<test::console::run_tests_console::{closure#2}>`
0.345 | 0.000 | `test::console::run_tests_console`
0.077 | 0.000 | `expiring_counts::read`
0.058 | 0.000 | `expiring_counts::common::id`
0.054 | 0.000 | `test::cli::parse_opts`
0.019 | 0.000 | `expiring_counts::snapshot::<snapback4_device::memory::MemoryStore>::{closure#0}`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
13.009 | 13.009 | `_platform_memcmp`
6.750 | 6.750 | `_platform_memmove`
2.317 | 2.317 | `_memcmp [Mach-O import stub]`
0.727 | 0.727 | `_memcpy [Mach-O import stub]`
0.345 | 0.345 | `semaphore_wait_trap`
0.315 | 0.315 | `mach_absolute_time`
0.269 | 0.269 | `pthread_mutex_lock`
0.249 | 0.249 | `pthread_mutex_unlock`
0.141 | 0.141 | `_memmove [Mach-O import stub]`
0.137 | 0.137 | `mach_msg2_trap`
0.129 | 0.129 | `_kernelrpc_mach_vm_deallocate_trap`
0.115 | 0.115 | `_pthread_mutex_unlock [Mach-O import stub]`
0.052 | 0.052 | `_pthread_mutex_lock [Mach-O import stub]`
0.038 | 0.038 | `_platform_memset`
0.019 | 0.019 | `write`
0.019 | 0.038 | `compiler_builtins::int::sdiv::__divti3`
0.019 | 0.019 | `<u64>::_fmt_inner`
0.019 | 0.019 | `<u128>::leading_zeros`
0.019 | 0.019 | `_bzero [Mach-O import stub]`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
99.600 | 0.000 | `_pthread_start`
13.009 | 13.009 | `_platform_memcmp`
6.750 | 6.750 | `_platform_memmove`
2.317 | 2.317 | `_memcmp [Mach-O import stub]`
1.015 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
0.727 | 0.727 | `_memcpy [Mach-O import stub]`
0.400 | 0.000 | `main`
0.400 | 0.000 | `start`
0.345 | 0.345 | `semaphore_wait_trap`
0.315 | 0.315 | `mach_absolute_time`
0.269 | 0.269 | `pthread_mutex_lock`
0.249 | 0.249 | `pthread_mutex_unlock`
0.141 | 0.141 | `_memmove [Mach-O import stub]`
0.137 | 0.000 | `mach_vm_deferred_reclamation_buffer_resize`
0.137 | 0.000 | `mach_msg2_internal`
0.137 | 0.000 | `mach_vm_reclaim_ring_resize`
0.137 | 0.137 | `mach_msg2_trap`
0.129 | 0.000 | `mach_vm_deallocate`
0.129 | 0.129 | `_kernelrpc_mach_vm_deallocate_trap`
0.115 | 0.115 | `_pthread_mutex_unlock [Mach-O import stub]`
0.052 | 0.052 | `_pthread_mutex_lock [Mach-O import stub]`
0.038 | 0.000 | `mach_vm_reclaim_try_enter`
0.038 | 0.019 | `compiler_builtins::int::sdiv::__divti3`
0.038 | 0.000 | `_divti3`
0.038 | 0.038 | `_platform_memset`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.016 | 0.016 | `0x94b8`

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
0.345 | 0.000 | `0x349b`
0.345 | 0.000 | `0x3b27`
0.016 | 0.016 | `0x94b8`

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
0.630 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.586 | snapback4/crates/snapback4-device/src/memory_key.rs:37 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.497 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.398 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::escape`
0.289 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.239 | snapback4/crates/snapback4-core/src/engine/write_target.rs:347 | `snapback4_core::engine::write::target::column_copy_ceiling`
0.171 | snapback4/crates/snapback4-core/src/engine/write_target.rs:359 | `snapback4_core::engine::write::target::column_copy_ceiling`
0.148 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::StrRead>>`
0.134 | snapback4/crates/snapback4-core/src/key.rs:48 | `snapback4_core::key::encode_one`
0.134 | snapback4/crates/snapback4-core/src/key.rs:66 | `snapback4_core::key::escape`
0.134 | snapback4/crates/snapback4-device/src/memory.rs:89 | `<snapback4_device::memory::Dirty as core::cmp::Ord>::cmp`
0.134 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_enum::<serde_json::de::VariantAccess<serde_json::read::StrRead>>`
0.097 | snapback4/crates/snapback4-core/src/value.rs:247 | `<snapback4_core::value::Value>::field`
0.096 | snapback4/crates/snapback4-core/src/key.rs:None | `snapback4_core::key::encode_one`
0.096 | snapback4/crates/snapback4-core/src/maintain.rs:66 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.096 | snapback4/crates/snapback4-core/src/key.rs:33 | `snapback4_core::key::encode_one`
0.095 | snapback4/crates/snapback4-core/src/value.rs:20 | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.077 | snapback4/crates/snapback4-core/src/schema.rs:466 | `<snapback4_core::schema::ColumnType>::contains_asset`
0.077 | snapback4/crates/snapback4-device/src/memory_key.rs:38 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.077 | snapback4/crates/snapback4-core/src/maintain.rs:79 | `<snapback4_core::maintain::Predicate>::steps`
0.076 | snapback4/crates/snapback4-core/src/value/disclosed.rs:157 | `<snapback4_core::value::disclosed::Disclosed>::visible`
0.076 | snapback4/crates/snapback4-device/src/memory_key.rs:41 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.072 | snapback4/crates/snapback4-core/src/maintain/row_key.rs:168 | `<snapback4_core::schema::Schema>::is_recount_work`
0.069 | snapback4/crates/snapback4-core/src/schema.rs:617 | `<snapback4_core::schema::RuleExpr as core::clone::Clone>::clone`
0.064 | snapback4/crates/snapback4-device/src/memory_key.rs:36 | `<snapback4_device::memory::compact_key::Key as core::cmp::Ord>::cmp`
0.058 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.058 | snapback4/crates/snapback4-core/src/engine/validate.rs:148 | `snapback4_core::engine::validate::fits`
0.057 | snapback4/crates/snapback4-device/src/device/snapshot.rs:5 | `<<snapback4_device::device::snapshot::Staged as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<serde_json::de::MapAccess<serde_json::read::StrRead>>`
0.057 | snapback4/crates/snapback4-core/src/maintain.rs:77 | `<snapback4_core::maintain::Predicate>::matches_with_member`
0.057 | snapback4/crates/snapback4-core/src/value.rs:None | `<snapback4_core::value::Value>::field`
0.057 | snapback4/crates/snapback4-core/src/schema/reference.rs:28 | `<snapback4_core::schema::reference::RuleTerm>::references`
0.057 | snapback4/crates/snapback4-core/src/value.rs:230 | `<snapback4_core::value::Value>::retained_heap`
0.055 | snapback4/crates/snapback4-core/src/rows.rs:159 | `snapback4_core::rows::index_keys`
0.039 | snapback4/crates/snapback4-core/src/key.rs:25 | `snapback4_core::key::encode`
0.038 | snapback4/crates/snapback4-device/src/memory_key.rs:14 | `<snapback4_device::memory::compact_key::Key>::packed`
0.038 | snapback4/crates/snapback4-core/src/value.rs:None | `<<snapback4_core::value::Value as serde_core::de::Deserialize>::deserialize::__FieldVisitor as serde_core::de::Visitor>::visit_str::<serde_json::error::Error>`
0.038 | snapback4/crates/snapback4-core/src/value/disclosed.rs:149 | `<snapback4_core::value::disclosed::Disclosed>::visible`
0.038 | snapback4/crates/snapback4-core/src/schema/through.rs:20 | `<snapback4_core::schema::Table>::engine_field`
0.038 | snapback4/crates/snapback4-core/src/meter.rs:161 | `<snapback4_core::meter::Meter>::charge`
0.038 | snapback4/crates/snapback4-core/src/value.rs:400 | `snapback4_core::value::validate_identities`
0.038 | snapback4/crates/snapback4-core/src/schema.rs:211 | `<snapback4_core::schema::Schema>::maintain_for::{closure#0}`
0.038 | snapback4/crates/snapback4-device/src/device.rs:92 | `<<snapback4_device::device::StreamEvent as serde_core::de::Deserialize>::deserialize::__Visitor as serde_core::de::Visitor>::visit_map::<&mut serde_json::value::de::MapDeserializer>`
0.038 | snapback4/crates/snapback4-core/src/value/disclosed.rs:132 | `<snapback4_core::schema::Table>::project_fields`
0.038 | snapback4/crates/snapback4-core/src/schema.rs:211 | `<snapback4_core::schema::Schema>::maintain_for`
0.038 | snapback4/crates/snapback4-core/src/value.rs:401 | `snapback4_core::value::validate_identities`
0.038 | snapback4/crates/snapback4-core/src/value.rs:265 | `<snapback4_core::value::Value>::total_cmp`
0.038 | snapback4/crates/snapback4-core/src/rows/caps.rs:47 | `snapback4_core::rows::caps::deltas`
0.038 | snapback4/crates/snapback4-core/src/engine/write_target.rs:None | `snapback4_core::engine::write::target::row_copy_ceiling::{closure#0}`
0.038 | snapback4/crates/snapback4-core/src/schema/reservations.rs:18 | `<snapback4_core::schema::reservations::WriteReservation as core::default::Default>::default`
0.038 | snapback4/crates/snapback4-core/src/rows.rs:186 | `snapback4_core::rows::index_values`
