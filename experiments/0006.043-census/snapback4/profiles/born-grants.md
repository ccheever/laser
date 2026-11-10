# born-grants

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 3967; sampled thread CPU: 3.933718 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 44.807%   1762.572 ms  dependency/std
 25.473%   1002.021 ms  allocator
 23.178%    911.752 ms  system/other
  5.221%    205.398 ms  first-party
  1.295%     50.944 ms  first-party-unlocated
  0.026%      1.031 ms  unresolved

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.427 | 0.427 | `snapback4_core::schema::reservations::slots`
0.376 | 0.499 | `<snapback4_core::meter::Meter>::charge`
0.189 | 0.523 | `snapback4_core::schema::reservations::reservation`
0.174 | 1.528 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.156 | 0.156 | `<snapback4_core::value::Value>::as_object`
0.148 | 1.478 | `<snapback4_core::value::Value>::field`
0.124 | 0.124 | `snapback4_core::schema::contains_system_principal`
0.123 | 0.123 | `<snapback4_core::engine::runner::Runner>::refuse_timeline_write`
0.123 | 0.172 | `snapback4_core::value::identity_fits::{closure#0}`
0.106 | 0.106 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.100 | 0.125 | `snapback4_core::engine::rules::rule_probes`
0.098 | 0.147 | `<snapback4_core::schema::Table>::engine_field`
0.093 | 0.093 | `snapback4_core::engine::validate::validate_column_minimum`
0.084 | 1.402 | `<snapback4_core::partition::pending::PendingEvents>::push`
0.078 | 0.078 | `<snapback4_core::schema::Schema>::write_reservation::{closure#4}`
0.076 | 1.719 | `<snapback4_core::engine::authorized_scan::GuardedRows>::get`
0.075 | 0.100 | `<snapback4_core::value::Value>::retained_heap`
0.075 | 0.075 | `<snapback4_core::meter::Metered>::slot`
0.075 | 1.057 | `<snapback4_core::schema::Schema>::write_reservation`
0.075 | 0.343 | `snapback4_core::value::validate_identities`
0.073 | 0.073 | `snapback4_core::engine::validate::fits`
0.070 | 0.324 | `snapback4_core::key::encode`
0.056 | 10.396 | `snapback4_core::schema::audience_binding`
0.055 | 0.429 | `snapback4_core::partition::partitions`
0.053 | 3.928 | `<snapback4_core::engine::runner::Runner>::check_constraints`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
88.607 | 0.000 | `<snapback4_core::engine::Engine>::seed_at::<alloc::vec::Vec<(alloc::string::String, snapback4_core::value::Value)>>`
76.019 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert`
76.019 | 0.025 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>`
74.778 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert_attempt`
74.778 | 0.000 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}`
74.778 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert::{closure#0}`
72.283 | 0.025 | `<snapback4_core::engine::runner::Runner>::insert_upsert`
72.082 | 0.050 | `<snapback4_core::engine::runner::Runner>::insert_attempt`
28.210 | 0.025 | `snapback4_core::partition::account_row_change::<true>`
22.802 | 0.018 | `<snapback4_core::engine::runner::Runner>::maintain_scratch::<u64, <snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}>`
22.783 | 0.000 | `<snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}`
22.783 | 0.000 | `<snapback4_core::engine::authorized_scan::GuardedRows>::put`
22.610 | 0.000 | `<snapback4_core::store::Tx>::put`
10.471 | 0.025 | `snapback4_core::partition::binding`
10.396 | 0.056 | `snapback4_core::schema::audience_binding`
8.948 | 0.000 | `snapback4_core::partition::append`
8.625 | 0.000 | `<snapback4_core::engine::runner::Runner>::metered_scan::<bool, snapback4_core::partition::account_row_change<true>::{closure#18}>`
8.625 | 0.000 | `snapback4_core::partition::account_row_change::<true>::{closure#18}`
8.625 | 0.028 | `snapback4_core::partition::key_has_row::<snapback4_core::partition::account_row_change<true>::{closure#18}::{closure#0}>`
7.443 | 0.024 | `<snapback4_core::store::Tx>::scan`
7.443 | 0.000 | `<snapback4_core::engine::authorized_scan::GuardedRows>::scan`
6.278 | 0.000 | `<snapback4_core::store::Tx>::append_log`
5.938 | 0.000 | `snapback4_core::partition::account_row_change::<true>::{closure#8}`
5.542 | 0.000 | `<snapback4_core::engine::Engine>::memory::<core::iter::adapters::map::Map<alloc::vec::into_iter::IntoIter<snapback4_lang::bind::program::BoundProgram>, born_perf::engine::{closure#0}>>`
4.292 | 0.000 | `<snapback4_core::store::Store>::initialize_schema`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.396 | 3.794 | `snapback4_core::engine::validate::validate_image`
0.222 | 0.572 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.144 | 0.144 | `<snapback4_core::engine::runner::Runner>::charge_source_indexes`
0.126 | 8.771 | `<snapback4_core::store::Tx>::scan_keys`
0.126 | 1.708 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::fetch::{closure#1}>`
0.099 | 22.610 | `<snapback4_core::store::Tx>::put_indexed`
0.076 | 0.076 | `snapback4_core::rows::disclosed::column`
0.075 | 38.122 | `<snapback4_core::engine::runner::Runner>::row_changed`
0.026 | 0.026 | `<snapback4_core::partition::pending::PendingEvents>::withdraw`
0.005 | 0.010 | `<snapback4_lang::ast::TableDecl as core::clone::Clone>::clone`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
38.122 | 0.075 | `<snapback4_core::engine::runner::Runner>::row_changed`
22.610 | 0.099 | `<snapback4_core::store::Tx>::put_indexed`
8.771 | 0.126 | `<snapback4_core::store::Tx>::scan_keys`
3.794 | 0.396 | `snapback4_core::engine::validate::validate_image`
1.708 | 0.126 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::fetch::{closure#1}>`
0.572 | 0.222 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.144 | 0.144 | `<snapback4_core::engine::runner::Runner>::charge_source_indexes`
0.076 | 0.076 | `snapback4_core::rows::disclosed::column`
0.026 | 0.026 | `<snapback4_core::partition::pending::PendingEvents>::withdraw`
0.010 | 0.005 | `<snapback4_lang::ast::TableDecl as core::clone::Clone>::clone`
0.005 | 0.000 | `<snapback4_lang::ast::Expr as core::clone::Clone>::clone`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
3.442 | 30.447 | `sqlite3VdbeExec`
2.336 | 3.882 | `sqlite3VdbeRecordCompareWithSkip`
1.719 | 7.138 | `sqlite3BtreeIndexMoveto`
1.264 | 1.264 | `vdbeRecordCompareInt`
1.105 | 1.105 | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write`
0.804 | 7.680 | `<u8 as core::slice::cmp::SliceOrd>::compare`
0.758 | 3.979 | `balance_nonroot`
0.580 | 3.598 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (alloc::string::String, alloc::string::String, alloc::string::String), usize, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<(alloc::string::String, alloc::string::String, alloc::string::String)>`
0.562 | 0.562 | `<alloc::raw_vec::RawVecInner>::capacity`
0.470 | 1.975 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
0.414 | 5.948 | `core::fmt::write`
0.386 | 0.386 | `<core::fmt::Formatter>::pad`
0.377 | 1.645 | `sqlite3MemSize`
0.375 | 0.694 | `serde_json::ser::format_escaped_str_contents::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
0.370 | 2.922 | `<rusqlite::statement::Statement>::bind_parameter::<&&dyn rusqlite::types::to_sql::ToSql>`
0.355 | 3.515 | `core::ptr::copy_nonoverlapping::<u8>`
0.355 | 0.512 | `sqlite3GetToken`
0.354 | 0.354 | `sqlite3DbMallocRawNN`
0.353 | 4.687 | `<alloc::string::String as core::fmt::Write>::write_str`
0.351 | 3.747 | `<alloc::string::String as core::clone::Clone>::clone`
0.350 | 3.730 | `memjrnlWrite`
0.349 | 0.500 | `vdbeUnbind`
0.329 | 5.490 | `<alloc::raw_vec::RawVecInner>::deallocate`
0.322 | 0.372 | `releaseMemArray`
0.302 | 5.218 | `<alloc::raw_vec::RawVecInner>::finish_grow`

## dependency/std: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
97.571 | 0.000 | `<std::sys::thread::unix::Thread>::new::thread_start`
97.571 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
97.571 | 0.000 | `<fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once`
97.571 | 0.000 | `std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>>`
97.571 | 0.000 | `std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>>`
97.571 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
97.571 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
97.571 | 0.000 | `std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()>`
97.571 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
97.571 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}`
97.571 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}`
97.571 | 0.000 | `<alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once`
97.571 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
97.571 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
97.571 | 0.000 | `<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0}`
97.571 | 0.000 | `<born_perf::born_grants_in_one_commit_grow_linearly::{closure#0} as core::ops::function::FnOnce<()>>::call_once`
74.778 | 0.000 | `<core::result::Result<(), snapback4_core::error::RuntimeError>>::and_then::<(), <snapback4_core::engine::runner::Runner>::target_attempt<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}>`
31.070 | 0.102 | `sqlite3_step`
30.898 | 0.249 | `sqlite3Step`
30.447 | 3.442 | `sqlite3VdbeExec`
29.042 | 0.000 | `<rusqlite::raw_statement::RawStatement>::step`
22.548 | 0.000 | `<rusqlite::statement::Statement>::execute::<&[&dyn rusqlite::types::to_sql::ToSql]>`
20.635 | 0.050 | `<rusqlite::statement::Statement>::execute_with_bound_parameters`
8.588 | 0.000 | `<rusqlite::statement::Statement>::step`
8.406 | 0.044 | `sqlite3BtreeInsert`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
1.373 | 1.373 | `0x3c878`
0.867 | 0.867 | `0x352b4`
0.726 | 0.786 | `__rustc::__rdl_alloc`
0.679 | 0.679 | `0x3a9e0`
0.608 | 0.608 | `_free [Mach-O import stub]`
0.579 | 0.579 | `0x3a990`
0.523 | 0.523 | `0x3c948`
0.516 | 0.516 | `0x387f8`
0.452 | 0.452 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.438 | 0.438 | `0x3f4fc`
0.435 | 0.435 | `0x3ab6c`
0.425 | 0.425 | `0x40110`
0.409 | 0.409 | `0x3aa94`
0.373 | 0.373 | `0x3f540`
0.369 | 0.369 | `0x40134`
0.343 | 0.343 | `0x3c97c`
0.336 | 0.336 | `0x3a9ec`
0.328 | 0.328 | `0x33a20`
0.323 | 0.323 | `0x33b40`
0.298 | 0.298 | `0x3f51c`
0.294 | 0.294 | `0x3aac4`
0.288 | 0.288 | `0x4015c`
0.256 | 0.256 | `0x3aa4c`
0.254 | 0.254 | `0x3abb8`
0.251 | 0.251 | `_malloc [Mach-O import stub]`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
8.899 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
8.899 | 0.000 | `<alloc::alloc::Global>::alloc_impl_runtime`
8.899 | 0.003 | `alloc::alloc::alloc`
8.899 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
6.313 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
6.313 | 0.025 | `alloc::alloc::dealloc_nonnull`
6.313 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
6.313 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
6.150 | 0.000 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
6.150 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
3.576 | 0.148 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
3.124 | 0.000 | `0x40357`
3.122 | 0.000 | `<alloc::alloc::Global>::grow_impl`
3.122 | 0.000 | `<alloc::alloc::Global>::grow_impl_runtime`
3.122 | 0.000 | `alloc::alloc::realloc_nonnull`
3.122 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::grow`
3.001 | 0.000 | `0x3fb2b`
1.373 | 1.373 | `0x3c878`
1.090 | 0.000 | `<hashbrown::raw::RawTableInner>::reserve_rehash_inner::<alloc::alloc::Global>`
1.090 | 0.000 | `<hashbrown::raw::RawTableInner>::resize_inner::<alloc::alloc::Global>`
0.867 | 0.867 | `0x352b4`
0.856 | 0.000 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::deallocating_end::<alloc::alloc::Global>`
0.856 | 0.000 | `<alloc::collections::btree::navigate::LazyLeafRange<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>>>::deallocating_end::<alloc::alloc::Global>`
0.856 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Dying, alloc::string::String, core::option::Option<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, alloc::collections::btree::node::marker::LeafOrInternal>>::deallocate_and_ascend::<alloc::alloc::Global>`
0.832 | 0.000 | `0x3882b`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
97.571 | 0.000 | `test::run_test::{closure#1}`
97.571 | 0.000 | `born_perf::born_grants_in_one_commit_grow_linearly`
97.571 | 0.000 | `test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>>`
97.571 | 0.000 | `test::run_test::{closure#0}`
97.571 | 0.000 | `test::run_test_in_process`
97.571 | 0.000 | `born_perf::seed_grants`
97.571 | 0.000 | `born_perf::born_grants_in_one_commit_grow_linearly::{closure#0}`
97.571 | 0.000 | `test::run_test_in_process::{closure#0}`
5.837 | 0.000 | `born_perf::engine`
2.427 | 0.000 | `test::test_main_inner::<test::test_main_static::{closure#0}>`
2.427 | 0.000 | `test::test_main_static`
2.427 | 0.000 | `test::console::run_tests_console`
2.423 | 0.000 | `test::run_tests::<test::console::run_tests_console::{closure#2}>`
0.722 | 0.000 | `born_perf::seed_grants::{closure#0}`
0.001 | 0.000 | `test::console::on_test_event`
0.001 | 0.000 | `test::console::run_tests_console::{closure#2}`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
8.533 | 8.533 | `_platform_memcmp`
7.687 | 7.687 | `_platform_memmove`
2.422 | 2.422 | `semaphore_wait_trap`
1.058 | 1.058 | `_memcmp [Mach-O import stub]`
0.858 | 0.858 | `mach_absolute_time`
0.728 | 0.728 | `_memcpy [Mach-O import stub]`
0.564 | 0.564 | `mach_msg2_trap`
0.372 | 0.372 | `pthread_mutex_lock`
0.242 | 0.242 | `_platform_memset`
0.231 | 0.231 | `pthread_mutex_unlock`
0.151 | 0.151 | `_pthread_mutex_lock [Mach-O import stub]`
0.124 | 0.124 | `_pthread_mutex_unlock [Mach-O import stub]`
0.097 | 0.097 | `_bzero [Mach-O import stub]`
0.035 | 0.035 | `_platform_strlen`
0.025 | 0.025 | `_memmove [Mach-O import stub]`
0.025 | 0.050 | `mach_vm_reclaim_try_enter`
0.025 | 0.025 | `__bzero`
0.003 | 0.003 | `write`
0.000 | 0.000 | `_kernelrpc_mach_vm_deallocate_trap`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
97.571 | 0.000 | `_pthread_start`
8.533 | 8.533 | `_platform_memcmp`
7.687 | 7.687 | `_platform_memmove`
2.429 | 0.000 | `start`
2.427 | 0.000 | `main`
2.422 | 2.422 | `semaphore_wait_trap`
1.062 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
1.058 | 1.058 | `_memcmp [Mach-O import stub]`
0.858 | 0.858 | `mach_absolute_time`
0.728 | 0.728 | `_memcpy [Mach-O import stub]`
0.564 | 0.000 | `mach_vm_deferred_reclamation_buffer_resize`
0.564 | 0.000 | `mach_msg2_internal`
0.564 | 0.000 | `mach_vm_reclaim_ring_resize`
0.564 | 0.564 | `mach_msg2_trap`
0.372 | 0.372 | `pthread_mutex_lock`
0.242 | 0.242 | `_platform_memset`
0.231 | 0.231 | `pthread_mutex_unlock`
0.151 | 0.151 | `_pthread_mutex_lock [Mach-O import stub]`
0.124 | 0.124 | `_pthread_mutex_unlock [Mach-O import stub]`
0.097 | 0.097 | `_bzero [Mach-O import stub]`
0.050 | 0.025 | `mach_vm_reclaim_try_enter`
0.035 | 0.035 | `_platform_strlen`
0.025 | 0.025 | `_memmove [Mach-O import stub]`
0.025 | 0.025 | `__bzero`
0.003 | 0.003 | `write`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.025 | 0.025 | `0x16e4`
0.002 | 0.002 | `0x28c78`

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
2.422 | 0.000 | `0x349b`
2.422 | 0.000 | `0x3b27`
0.025 | 0.025 | `0x16e4`
0.002 | 0.000 | `0x75e7`
0.002 | 0.000 | `0x39e87`
0.002 | 0.000 | `0x2899b`
0.002 | 0.000 | `0x7d33`
0.002 | 0.000 | `0x77eb`
0.002 | 0.000 | `0x7733`
0.002 | 0.000 | `0x28baf`
0.002 | 0.002 | `0x28c78`

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
0.276 | snapback4/crates/snapback4-core/src/meter.rs:179 | `<snapback4_core::meter::Meter>::charge`
0.226 | snapback4/crates/snapback4-core/src/schema/reservations.rs:43 | `snapback4_core::schema::reservations::slots`
0.174 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.156 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.106 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::cmp::PartialEq>::eq`
0.101 | snapback4/crates/snapback4-core/src/schema/reservations.rs:None | `snapback4_core::schema::reservations::slots`
0.078 | snapback4/crates/snapback4-core/src/schema/reservations.rs:203 | `<snapback4_core::schema::Schema>::write_reservation::{closure#4}`
0.078 | snapback4/crates/snapback4-core/src/schema/reservations.rs:88 | `snapback4_core::schema::reservations::reservation`
0.076 | snapback4/crates/snapback4-core/src/schema/through.rs:25 | `<snapback4_core::schema::Table>::engine_field`
0.076 | snapback4/crates/snapback4-core/src/schema.rs:1438 | `snapback4_core::schema::contains_system_principal`
0.076 | snapback4/crates/snapback4-core/src/engine/timeline_authority.rs:55 | `<snapback4_core::engine::runner::Runner>::refuse_timeline_write`
0.075 | snapback4/crates/snapback4-core/src/value.rs:245 | `<snapback4_core::value::Value>::retained_heap`
0.075 | snapback4/crates/snapback4-core/src/schema/reservations.rs:49 | `snapback4_core::schema::reservations::slots`
0.075 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.075 | snapback4/crates/snapback4-core/src/meter.rs:66 | `<snapback4_core::meter::Metered>::slot`
0.075 | snapback4/crates/snapback4-core/src/schema/reservations.rs:204 | `<snapback4_core::schema::Schema>::write_reservation`
0.075 | snapback4/crates/snapback4-core/src/value.rs:400 | `snapback4_core::value::validate_identities`
0.060 | snapback4/crates/snapback4-core/src/schema/reservations.rs:142 | `snapback4_core::schema::reservations::reservation`
0.055 | snapback4/crates/snapback4-core/src/partition/pending.rs:33 | `<snapback4_core::partition::pending::PendingEvents>::push`
0.055 | snapback4/crates/snapback4-core/src/partition.rs:130 | `snapback4_core::partition::partitions`
0.051 | snapback4/crates/snapback4-core/src/engine/authorized_scan.rs:43 | `<snapback4_core::engine::authorized_scan::GuardedRows>::get`
0.051 | snapback4/crates/snapback4-core/src/engine/write.rs:401 | `<snapback4_core::engine::runner::Runner>::with_defaults`
0.051 | snapback4/crates/snapback4-core/src/meter.rs:None | `<snapback4_core::meter::Meter>::charge`
0.051 | snapback4/crates/snapback4-core/src/schema/reservations.rs:143 | `snapback4_core::schema::reservations::reservation`
0.050 | snapback4/crates/snapback4-core/src/partition.rs:703 | `snapback4_core::partition::append::{closure#0}`
0.050 | snapback4/crates/snapback4-core/src/value.rs:393 | `snapback4_core::value::identity_fits::{closure#0}`
0.050 | snapback4/crates/snapback4-core/src/engine/validate.rs:81 | `snapback4_core::engine::validate::validate_column`
0.050 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.050 | snapback4/crates/snapback4-core/src/meter.rs:192 | `<snapback4_core::meter::Meter>::restore`
0.050 | snapback4/crates/snapback4-core/src/schema/through.rs:37 | `<snapback4_core::schema::Table>::deadline`
0.050 | snapback4/crates/snapback4-core/src/meter.rs:161 | `<snapback4_core::meter::Meter>::charge`
0.049 | snapback4/crates/snapback4-core/src/engine/validate.rs:163 | `snapback4_core::engine::validate::fits`
0.048 | snapback4/crates/snapback4-core/src/engine/rules.rs:None | `snapback4_core::engine::rules::rule_probes`
0.048 | snapback4/crates/snapback4-core/src/schema.rs:1444 | `snapback4_core::schema::contains_system_principal`
0.048 | snapback4/crates/snapback4-core/src/meter.rs:None | `<snapback4_core::meter::Ceilings>::of`
0.047 | snapback4/crates/snapback4-core/src/store/caps.rs:23 | `<snapback4_core::store::Tx>::update_cap_counts`
0.047 | snapback4/crates/snapback4-core/src/value.rs:None | `snapback4_core::value::identity_fits::{closure#0}`
0.047 | snapback4/crates/snapback4-core/src/value.rs:247 | `<snapback4_core::value::Value>::field`
0.047 | snapback4/crates/snapback4-core/src/engine/validate.rs:85 | `snapback4_core::engine::validate::validate_column_minimum`
0.046 | snapback4/crates/snapback4-core/src/schema/columns.rs:23 | `<snapback4_core::schema::Schema>::private_owner`
0.045 | snapback4/crates/snapback4-core/src/key.rs:29 | `snapback4_core::key::encode`
0.044 | snapback4/crates/snapback4-core/src/engine/write.rs:421 | `<snapback4_core::engine::runner::Runner>::refuse_engine_owned`
0.041 | snapback4/crates/snapback4-core/src/schema/capabilities.rs:91 | `<snapback4_core::schema::Schema as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.040 | snapback4/crates/snapback4-core/src/value.rs:375 | `snapback4_core::value::canonical_json::<alloc::collections::btree::map::BTreeMap<alloc::string::String, u64>>`
0.031 | snapback4/crates/snapback4-core/src/store/adoption_report.rs:68 | `<snapback4_core::store::adoption_report::AdoptionReport>::phase`
0.030 | snapback4/crates/snapback4-core/src/rows.rs:114 | `snapback4_core::rows::scan_range`
0.029 | snapback4/crates/snapback4-core/src/partition/pending.rs:28 | `<snapback4_core::partition::pending::PendingEvents>::push`
0.029 | snapback4/crates/snapback4-core/src/rows.rs:158 | `snapback4_core::rows::index_keys`
0.028 | snapback4/crates/snapback4-core/src/schema.rs:1386 | `snapback4_core::schema::audience_binding`
0.028 | snapback4/crates/snapback4-core/src/key.rs:80 | `snapback4_core::key::upper_bound`
