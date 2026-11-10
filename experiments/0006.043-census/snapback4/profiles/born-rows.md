# born-rows

[observed] samply CPU-weighted profile, inline frames expanded.
Positive-CPU samples: 8956; sampled thread CPU: 8.669846 s.
Percentages use ALL sampled thread CPU (including fixture, dependencies and allocator).
Self = innermost inline frame; inclusive = distinct function occurrence per stack.
Inclusive rows overlap; they must not be added. CPU deltas are attributed to the current sampled stack.

## Exclusive categories

 46.624%   4042.217 ms  dependency/std
 24.159%   2094.528 ms  system/other
 18.867%   1635.767 ms  allocator
  8.365%    725.222 ms  first-party
  1.891%    163.955 ms  first-party-unlocated
  0.048%      4.188 ms  unresolved
  0.046%      3.969 ms  fixture

## first-party: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.483 | 0.879 | `<snapback4_core::meter::Meter>::charge`
0.393 | 0.393 | `snapback4_core::schema::reservations::slots`
0.285 | 1.804 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.236 | 0.236 | `<snapback4_core::meter::Metered>::slot`
0.227 | 0.227 | `snapback4_core::engine::validate::validate_column_minimum`
0.208 | 0.208 | `snapback4_core::engine::validate::fits`
0.197 | 0.197 | `<snapback4_core::value::Value>::as_object`
0.188 | 61.967 | `<snapback4_core::engine::runner::Runner>::insert_attempt`
0.176 | 1.661 | `<snapback4_core::schema::Schema>::write_reservation`
0.173 | 0.173 | `snapback4_core::engine::rules::probe_sites`
0.168 | 1.140 | `<snapback4_core::value::Value>::field`
0.164 | 4.859 | `<snapback4_core::engine::authorized_scan::GuardedRows>::get`
0.163 | 0.163 | `<snapback4_core::meter::Ceilings>::of`
0.159 | 0.510 | `<snapback4_core::engine::runner::Runner>::refuse_engine_owned`
0.154 | 1.357 | `snapback4_core::schema::reservations::reservation`
0.132 | 0.190 | `<snapback4_core::schema::Schema>::refuse_private`
0.125 | 0.125 | `snapback4_core::engine::sequences::refuse_fields`
0.120 | 0.120 | `<snapback4_core::schema::reservations::WriteReservation as core::default::Default>::default`
0.119 | 0.141 | `<snapback4_core::engine::runner::Runner>::refuse_timeline_write`
0.114 | 0.550 | `<snapback4_core::engine::runner::Runner>::check_constraints`
0.113 | 0.385 | `snapback4_core::partition::partitions`
0.112 | 0.134 | `snapback4_core::schema::contains_system_principal`
0.103 | 0.292 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.102 | 9.246 | `snapback4_core::partition::account_row_change::<true>`
0.102 | 0.865 | `<snapback4_core::engine::runner::Runner>::charge_price`

## first-party: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
92.864 | 0.034 | `<snapback4_core::engine::Engine>::seed_at::<alloc::vec::Vec<(alloc::string::String, snapback4_core::value::Value)>>`
76.405 | 0.011 | `<snapback4_core::engine::runner::Runner>::upsert`
76.394 | 0.050 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>`
73.752 | 0.073 | `<snapback4_core::engine::runner::Runner>::upsert_attempt`
73.752 | 0.000 | `<snapback4_core::engine::runner::Runner>::target_attempt::<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}`
73.752 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert::{closure#0}`
62.434 | 0.078 | `<snapback4_core::engine::runner::Runner>::insert_upsert`
61.967 | 0.188 | `<snapback4_core::engine::runner::Runner>::insert_attempt`
25.964 | 0.000 | `<snapback4_core::engine::runner::Runner>::maintain_scratch::<u64, <snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}>`
25.937 | 0.000 | `<snapback4_core::engine::runner::Runner>::insert_attempt::{closure#10}`
25.937 | 0.000 | `<snapback4_core::engine::authorized_scan::GuardedRows>::put`
25.906 | 0.011 | `<snapback4_core::store::Tx>::put`
12.045 | 0.034 | `snapback4_core::partition::append`
9.246 | 0.102 | `snapback4_core::partition::account_row_change::<true>`
9.052 | 0.000 | `<snapback4_core::engine::runner::Runner>::metered_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::upsert_attempt::{closure#1}>`
9.052 | 0.080 | `<snapback4_core::engine::runner::Runner>::fetch`
9.052 | 0.000 | `<snapback4_core::engine::runner::Runner>::upsert_attempt::{closure#1}`
8.555 | 0.042 | `<snapback4_core::engine::runner::Runner>::live_lookup`
8.321 | 0.022 | `<snapback4_core::engine::authorized_scan::GuardedRows>::scan_metered`
8.276 | 0.000 | `<snapback4_core::engine::authorized_scan::InternalLedger>::with_meter::<core::result::Result<alloc::vec::Vec<(snapback4_core::value::Value, alloc::vec::Vec<u8>)>, snapback4_core::error::RuntimeError>, <snapback4_core::engine::authorized_scan::GuardedRows>::scan_metered::{closure#0}>`
8.276 | 0.063 | `<snapback4_core::store::Tx as snapback4_core::rows::Rows>::scan_metered`
8.276 | 0.000 | `<snapback4_core::engine::authorized_scan::GuardedRows>::scan_metered::{closure#0}`
6.248 | 0.055 | `<snapback4_core::store::Tx>::append_log`
5.108 | 0.067 | `<snapback4_core::engine::runner::Runner>::authorized_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::insert_attempt::{closure#8}>`
5.041 | 0.036 | `<snapback4_core::engine::runner::Runner>::prepaid_scan::<core::option::Option<snapback4_core::value::Value>, <snapback4_core::engine::runner::Runner>::insert_attempt::{closure#8}>`

## first-party-unlocated: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.892 | 4.594 | `snapback4_core::engine::validate::validate_image`
0.361 | 20.765 | `<snapback4_core::engine::runner::Runner>::row_changed`
0.246 | 25.895 | `<snapback4_core::store::Tx>::put_indexed`
0.200 | 0.499 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.097 | 0.097 | `<snapback4_core::engine::runner::Runner>::charge_source_indexes`
0.075 | 0.075 | `<snapback4_core::engine::runner::Runner>::contribution_heap`
0.021 | 0.021 | `<snapback4_core::partition::pending::PendingEvents>::withdraw`

## first-party-unlocated: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
25.895 | 0.246 | `<snapback4_core::store::Tx>::put_indexed`
20.765 | 0.361 | `<snapback4_core::engine::runner::Runner>::row_changed`
4.594 | 0.892 | `snapback4_core::engine::validate::validate_image`
0.499 | 0.200 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.097 | 0.097 | `<snapback4_core::engine::runner::Runner>::charge_source_indexes`
0.075 | 0.075 | `<snapback4_core::engine::runner::Runner>::contribution_heap`
0.021 | 0.021 | `<snapback4_core::partition::pending::PendingEvents>::withdraw`
0.012 | 0.000 | `<snapback4_lang::ast::TableDecl as core::clone::Clone>::clone`

## dependency/std: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
3.205 | 5.449 | `sqlite3VdbeRecordCompareWithSkip`
2.877 | 29.635 | `sqlite3VdbeExec`
2.028 | 8.648 | `sqlite3BtreeIndexMoveto`
1.357 | 1.357 | `<core::hash::sip::Hasher<core::hash::sip::Sip13Rounds> as core::hash::Hasher>::write`
1.322 | 4.486 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Immut, alloc::string::String, snapback4_core::schema::Table, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<str>`
1.111 | 12.243 | `<u8 as core::slice::cmp::SliceOrd>::compare`
0.899 | 0.899 | `<isize as core::cmp::Ord>::cmp`
0.823 | 4.151 | `balance_nonroot`
0.461 | 0.461 | `vdbeRecordCompareInt`
0.436 | 0.514 | `releaseMemArray`
0.415 | 4.108 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (&str, &str, &str), usize, alloc::collections::btree::node::marker::LeafOrInternal>>::find_key_index::<(&str, &str, &str)>`
0.412 | 2.915 | `<rusqlite::statement::Statement>::bind_parameter::<&&dyn rusqlite::types::to_sql::ToSql>`
0.389 | 0.489 | `foldhash::hash_bytes_long`
0.381 | 2.322 | `core::ptr::copy_nonoverlapping::<u8>`
0.376 | 0.594 | `sqlite3VdbeMemGrow`
0.354 | 1.860 | `<alloc::string::String as core::clone::Clone>::clone`
0.325 | 1.887 | `<std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&(alloc::string::String, alloc::string::String)>`
0.306 | 1.135 | `core::ptr::drop_glue::<snapback4_core::value::Value>`
0.305 | 0.469 | `defragmentPage`
0.301 | 0.612 | `vdbeRecordCompareString`
0.300 | 0.300 | `<alloc::raw_vec::RawVecInner>::capacity`
0.300 | 0.300 | `sqlite3DbMallocRawNN`
0.300 | 0.421 | `vdbeUnbind`
0.284 | 1.074 | `serde_json::ser::format_escaped_str::<&mut alloc::vec::Vec<u8>, serde_json::ser::CompactFormatter>`
0.282 | 1.374 | `sqlite3MemSize`

## dependency/std: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
98.546 | 0.000 | `<std::sys::thread::unix::Thread>::new::thread_start`
98.542 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
98.542 | 0.000 | `<fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once`
98.542 | 0.000 | `std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>>`
98.542 | 0.000 | `std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>>`
98.542 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
98.542 | 0.000 | `<born_perf::born_rows_in_one_commit_grow_linearly::{closure#0} as core::ops::function::FnOnce<()>>::call_once`
98.542 | 0.000 | `<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once`
98.542 | 0.000 | `std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()>`
98.542 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>>`
98.542 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}`
98.542 | 0.000 | `std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}`
98.542 | 0.000 | `<alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once`
98.542 | 0.000 | `std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
98.542 | 0.000 | `std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()>`
98.542 | 0.000 | `<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0}`
73.786 | 0.034 | `<core::result::Result<(), snapback4_core::error::RuntimeError>>::and_then::<(), <snapback4_core::engine::runner::Runner>::target_attempt<(), <snapback4_core::engine::runner::Runner>::upsert::{closure#0}>::{closure#0}>`
30.256 | 0.091 | `sqlite3_step`
30.143 | 0.183 | `sqlite3Step`
29.635 | 2.877 | `sqlite3VdbeExec`
27.074 | 0.000 | `<rusqlite::raw_statement::RawStatement>::step`
24.008 | 0.033 | `<rusqlite::statement::Statement>::execute::<&[&dyn rusqlite::types::to_sql::ToSql]>`
22.027 | 0.053 | `<rusqlite::statement::Statement>::execute_with_bound_parameters`
12.243 | 1.111 | `<u8 as core::slice::cmp::SliceOrd>::compare`
12.222 | 0.000 | `<[u8] as core::cmp::Ord>::cmp`

## allocator: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.830 | 0.830 | `0x352b4`
0.504 | 0.504 | `0x3c97c`
0.459 | 0.493 | `__rustc::__rdl_alloc`
0.454 | 0.454 | `_free [Mach-O import stub]`
0.400 | 0.400 | `0x3c8e0`
0.389 | 0.389 | `0x3f4fc`
0.364 | 0.364 | `0x33a20`
0.363 | 0.363 | `0x3c8fc`
0.362 | 0.362 | `0x40110`
0.358 | 0.358 | `0x40148`
0.335 | 0.335 | `0x3a9ec`
0.317 | 0.317 | `0x3c918`
0.314 | 0.314 | `0x3aa04`
0.301 | 0.301 | `0x4015c`
0.290 | 0.290 | `__rustc::__rust_no_alloc_shim_is_unstable_v2`
0.277 | 0.277 | `0x3a9e0`
0.276 | 0.276 | `0x3aa50`
0.263 | 0.263 | `0x3aa94`
0.238 | 0.238 | `0x3c99c`
0.235 | 0.235 | `0x3c8a0`
0.235 | 0.235 | `0x3aa20`
0.230 | 0.230 | `0x387f8`
0.230 | 0.230 | `0x3f51c`
0.229 | 0.229 | `0x3f568`
0.190 | 0.190 | `0x3aac4`

## allocator: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
6.331 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::allocate`
6.331 | 0.011 | `<alloc::alloc::Global>::alloc_impl_runtime`
6.331 | 0.000 | `<alloc::alloc::Global>::alloc_impl`
6.286 | 0.000 | `alloc::alloc::alloc`
5.013 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::deallocate`
5.013 | 0.012 | `alloc::alloc::dealloc_nonnull`
5.013 | 0.000 | `<alloc::alloc::Global>::deallocate_impl`
5.013 | 0.000 | `<alloc::alloc::Global>::deallocate_impl_runtime`
3.613 | 0.010 | `<u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global>`
3.613 | 0.000 | `<[u8]>::to_vec_in::<alloc::alloc::Global>`
1.570 | 0.000 | `<hashbrown::raw::RawTableInner>::reserve_rehash_inner::<alloc::alloc::Global>`
1.570 | 0.000 | `<hashbrown::raw::RawTableInner>::resize_inner::<alloc::alloc::Global>`
1.468 | 0.105 | `<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>`
1.084 | 0.000 | `<alloc::alloc::Global>::grow_impl`
1.084 | 0.000 | `alloc::alloc::realloc_nonnull`
1.084 | 0.000 | `<alloc::alloc::Global as core::alloc::Allocator>::grow`
1.084 | 0.000 | `<alloc::alloc::Global>::grow_impl_runtime`
0.870 | 0.000 | `0x40357`
0.859 | 0.000 | `<hashbrown::raw::RawTableInner>::drop_inner_table::<((alloc::string::String, alloc::string::String), alloc::vec::Vec<usize>), alloc::alloc::Global>`
0.830 | 0.830 | `0x352b4`
0.820 | 0.000 | `0x3fb2b`
0.523 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Owned, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::LeafOrInternal>>::new::<alloc::alloc::Global>`
0.523 | 0.000 | `<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Owned, alloc::string::String, snapback4_core::value::Value, alloc::collections::btree::node::marker::Leaf>>::new_leaf::<alloc::alloc::Global>`
0.523 | 0.000 | `<alloc::collections::btree::node::LeafNode<alloc::string::String, snapback4_core::value::Value>>::new::<alloc::alloc::Global>`
0.513 | 0.021 | `<alloc::collections::btree::node::Handle<alloc::collections::btree::node::NodeRef<alloc::collections::btree::node::marker::Mut, (alloc::string::String, alloc::string::String), alloc::vec::Vec<(alloc::string::String, alloc::string::String, alloc::string::String)>, alloc::collections::btree::node::marker::Leaf>, alloc::collections::btree::node::marker::Edge>>::insert_recursing::<alloc::alloc::Global, <alloc::collections::btree::map::entry::VacantEntry<(alloc::string::String, alloc::string::String), alloc::vec::Vec<(alloc::string::String, alloc::string::String, alloc::string::String)>>>::insert_entry::{closure#0}>`

## fixture: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.046 | 1.978 | `born_perf::seed_rows::{closure#0}`

## fixture: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
98.542 | 0.000 | `born_perf::born_rows_in_one_commit_grow_linearly`
98.542 | 0.000 | `test::run_test::{closure#1}`
98.542 | 0.000 | `test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>>`
98.542 | 0.000 | `test::run_test::{closure#0}`
98.542 | 0.000 | `test::run_test_in_process`
98.542 | 0.000 | `born_perf::born_rows_in_one_commit_grow_linearly::{closure#0}`
98.542 | 0.000 | `test::run_test_in_process::{closure#0}`
98.483 | 0.000 | `born_perf::seed_rows`
3.374 | 0.000 | `born_perf::engine`
1.978 | 0.046 | `born_perf::seed_rows::{closure#0}`
1.452 | 0.000 | `test::test_main_inner::<test::test_main_static::{closure#0}>`
1.452 | 0.000 | `test::test_main_static`
1.452 | 0.000 | `test::console::run_tests_console`
1.131 | 0.000 | `test::run_tests::<test::console::run_tests_console::{closure#2}>`
0.321 | 0.000 | `test::console::on_test_event`
0.321 | 0.000 | `test::console::run_tests_console::{closure#2}`
0.320 | 0.000 | `test::term::stdout`
0.320 | 0.000 | `test::console::get_formatter`
0.213 | 0.000 | `test::term::terminfo::parser::compiled::parse`
0.078 | 0.000 | `test::run_test`
0.040 | 0.000 | `test::term::terminfo::searcher::get_dbpath_for_term`
0.035 | 0.000 | `test::term::terminfo::parser::compiled::read_le_u16`
0.033 | 0.000 | `test::term::terminfo::parser::compiled::parse::{closure#5}`
0.018 | 0.000 | `born_perf::logged`

## system/other: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
11.403 | 11.403 | `_platform_memcmp`
5.563 | 5.563 | `_platform_memmove`
2.431 | 2.431 | `_memcmp [Mach-O import stub]`
0.732 | 0.732 | `semaphore_wait_trap`
0.704 | 0.704 | `mach_absolute_time`
0.536 | 0.536 | `pthread_mutex_lock`
0.510 | 0.510 | `_memcpy [Mach-O import stub]`
0.432 | 0.432 | `pthread_mutex_unlock`
0.394 | 0.394 | `mach_msg2_trap`
0.353 | 0.353 | `_platform_memset`
0.262 | 0.262 | `write`
0.126 | 0.126 | `_pthread_mutex_lock [Mach-O import stub]`
0.115 | 0.115 | `_pthread_mutex_unlock [Mach-O import stub]`
0.099 | 0.099 | `_memmove [Mach-O import stub]`
0.089 | 0.089 | `_bzero [Mach-O import stub]`
0.078 | 0.078 | `__bsdthread_create`
0.065 | 0.065 | `<u64>::_fmt_inner`
0.048 | 0.048 | `lstat`
0.040 | 0.040 | `stat`
0.035 | 0.035 | `read`
0.034 | 0.034 | `close`
0.033 | 0.033 | `__open`
0.029 | 0.029 | `_kernelrpc_mach_vm_map_trap`
0.020 | 0.020 | `__bzero`
0.012 | 0.012 | `getentropy`

## system/other: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
98.546 | 0.000 | `_pthread_start`
11.403 | 11.403 | `_platform_memcmp`
5.563 | 5.563 | `_platform_memmove`
2.431 | 2.431 | `_memcmp [Mach-O import stub]`
1.454 | 0.001 | `start`
1.453 | 0.000 | `main`
0.732 | 0.732 | `semaphore_wait_trap`
0.704 | 0.704 | `mach_absolute_time`
0.536 | 0.536 | `pthread_mutex_lock`
0.510 | 0.510 | `_memcpy [Mach-O import stub]`
0.432 | 0.432 | `pthread_mutex_unlock`
0.405 | 0.000 | `<*const u8>::copy_to_nonoverlapping`
0.394 | 0.000 | `mach_vm_deferred_reclamation_buffer_resize`
0.394 | 0.000 | `mach_msg2_internal`
0.394 | 0.000 | `mach_vm_reclaim_ring_resize`
0.394 | 0.394 | `mach_msg2_trap`
0.353 | 0.353 | `_platform_memset`
0.320 | 0.000 | `<test::term::terminfo::TermInfo>::from_env`
0.320 | 0.000 | `<test::term::terminfo::TermInfo>::from_name`
0.280 | 0.000 | `<test::term::terminfo::TermInfo>::from_name::{closure#1}`
0.280 | 0.000 | `<test::term::terminfo::TermInfo>::_from_path`
0.262 | 0.262 | `write`
0.126 | 0.126 | `_pthread_mutex_lock [Mach-O import stub]`
0.115 | 0.115 | `_pthread_mutex_unlock [Mach-O import stub]`
0.099 | 0.099 | `_memmove [Mach-O import stub]`

## unresolved: top functions by self CPU

self % | inclusive % | function
---: | ---: | ---
0.036 | 0.036 | `0x19a189910`
0.011 | 0.011 | `0xf0c4`
0.001 | 0.001 | `0x359a4`
0.000 | 0.000 | `0x3956c`

## unresolved: top functions by inclusive CPU

inclusive % | self % | function
---: | ---: | ---
0.732 | 0.000 | `0x349b`
0.732 | 0.000 | `0x3b27`
0.036 | 0.036 | `0x19a189910`
0.011 | 0.011 | `0xf0c4`
0.001 | 0.001 | `0x359a4`
0.000 | 0.000 | `0x21bf`
0.000 | 0.000 | `0xb83`
0.000 | 0.000 | `0x24c43`
0.000 | 0.000 | `0x8e37`
0.000 | 0.000 | `0x3956c`
0.000 | 0.000 | `0x3945f`
0.000 | 0.000 | `0x2a32f`

## First-party self CPU source locations (top 50)

self % | source | function
---: | --- | ---
0.285 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>`
0.246 | snapback4/crates/snapback4-core/src/schema/reservations.rs:43 | `snapback4_core::schema::reservations::slots`
0.236 | snapback4/crates/snapback4-core/src/meter.rs:66 | `<snapback4_core::meter::Metered>::slot`
0.227 | snapback4/crates/snapback4-core/src/meter.rs:179 | `<snapback4_core::meter::Meter>::charge`
0.197 | snapback4/crates/snapback4-core/src/value.rs:196 | `<snapback4_core::value::Value>::as_object`
0.191 | snapback4/crates/snapback4-core/src/meter.rs:161 | `<snapback4_core::meter::Meter>::charge`
0.163 | snapback4/crates/snapback4-core/src/meter.rs:None | `<snapback4_core::meter::Ceilings>::of`
0.147 | snapback4/crates/snapback4-core/src/value.rs:251 | `<snapback4_core::value::Value>::field`
0.132 | snapback4/crates/snapback4-core/src/engine/validate.rs:148 | `snapback4_core::engine::validate::fits`
0.120 | snapback4/crates/snapback4-core/src/schema/reservations.rs:18 | `<snapback4_core::schema::reservations::WriteReservation as core::default::Default>::default`
0.103 | snapback4/crates/snapback4-core/src/value.rs:20 | `<snapback4_core::value::Value as core::clone::Clone>::clone`
0.101 | snapback4/crates/snapback4-core/src/engine/rules.rs:427 | `snapback4_core::engine::rules::probe_sites`
0.099 | snapback4/crates/snapback4-core/src/schema/reservations.rs:204 | `<snapback4_core::schema::Schema>::write_reservation`
0.097 | snapback4/crates/snapback4-core/src/engine/timeline_authority.rs:62 | `<snapback4_core::engine::runner::Runner>::refuse_timeline_write`
0.095 | snapback4/crates/snapback4-core/src/schema/reservations.rs:49 | `snapback4_core::schema::reservations::slots`
0.089 | snapback4/crates/snapback4-core/src/engine/authorized_scan.rs:45 | `<snapback4_core::engine::authorized_scan::GuardedRows>::get`
0.087 | snapback4/crates/snapback4-core/src/engine/validate.rs:85 | `snapback4_core::engine::validate::validate_column_minimum`
0.080 | snapback4/crates/snapback4-core/src/engine/validate.rs:134 | `snapback4_core::engine::validate::disallowed_control`
0.077 | snapback4/crates/snapback4-core/src/schema/reservations.rs:203 | `<snapback4_core::schema::Schema>::write_reservation::{closure#4}`
0.075 | snapback4/crates/snapback4-core/src/engine/read.rs:280 | `<snapback4_core::engine::runner::Runner>::check_rule`
0.074 | snapback4/crates/snapback4-core/src/engine/authorized_scan.rs:43 | `<snapback4_core::engine::authorized_scan::GuardedRows>::get`
0.074 | snapback4/crates/snapback4-core/src/engine/validate.rs:84 | `snapback4_core::engine::validate::validate_column_minimum`
0.073 | snapback4/crates/snapback4-core/src/engine/write.rs:421 | `<snapback4_core::engine::runner::Runner>::refuse_engine_owned`
0.072 | snapback4/crates/snapback4-core/src/value.rs:176 | `<snapback4_core::value::Value>::as_str`
0.067 | snapback4/crates/snapback4-core/src/schema/reservations.rs:143 | `snapback4_core::schema::reservations::reservation`
0.067 | snapback4/crates/snapback4-core/src/maintain/row_key.rs:168 | `<snapback4_core::schema::Schema>::is_recount_work`
0.066 | snapback4/crates/snapback4-core/src/engine/validate.rs:94 | `snapback4_core::engine::validate::validate_column_minimum`
0.066 | snapback4/crates/snapback4-core/src/partition.rs:130 | `snapback4_core::partition::partitions`
0.064 | snapback4/crates/snapback4-core/src/engine/write.rs:434 | `<snapback4_core::engine::runner::Runner>::refuse_engine_owned`
0.061 | snapback4/crates/snapback4-core/src/engine/rules.rs:437 | `snapback4_core::engine::rules::probe_sites`
0.058 | snapback4/crates/snapback4-core/src/engine/write.rs:None | `<snapback4_core::engine::runner::Runner>::check_constraints`
0.057 | snapback4/crates/snapback4-core/src/schema.rs:466 | `<snapback4_core::schema::ColumnType>::contains_asset`
0.054 | snapback4/crates/snapback4-core/src/engine/validate.rs:163 | `snapback4_core::engine::validate::fits`
0.053 | snapback4/crates/snapback4-core/src/schema/columns.rs:47 | `<snapback4_core::schema::Schema>::refuse_private`
0.048 | snapback4/crates/snapback4-core/src/engine/word_heap.rs:185 | `snapback4_core::rows::word_heap::encoded`
0.046 | snapback4/crates/snapback4-core/src/engine/mod.rs:237 | `<snapback4_core::engine::Context>::is_system`
0.046 | snapback4/crates/snapback4-core/src/engine/sequences.rs:30 | `snapback4_core::engine::sequences::refuse_fields`
0.045 | snapback4/crates/snapback4-core/src/key.rs:66 | `snapback4_core::key::escape`
0.045 | snapback4/crates/snapback4-core/src/meter.rs:None | `<snapback4_core::meter::Meter>::charge`
0.045 | snapback4/crates/snapback4-core/src/json_codec.rs:78 | `snapback4_core::json_codec::to_text::<snapback4_core::value::Value>`
0.044 | snapback4/crates/snapback4-core/src/engine/columns.rs:45 | `<snapback4_core::engine::runner::Runner>::birth_columns`
0.044 | snapback4/crates/snapback4-core/src/schema/reservations.rs:198 | `<snapback4_core::schema::Schema>::write_reservation`
0.044 | snapback4/crates/snapback4-core/src/engine/write.rs:162 | `<snapback4_core::engine::runner::Runner>::insert_attempt`
0.044 | snapback4/crates/snapback4-core/src/value.rs:400 | `snapback4_core::value::validate_identities`
0.043 | snapback4/crates/snapback4-core/src/schema.rs:199 | `<snapback4_core::schema::Schema>::table`
0.043 | snapback4/crates/snapback4-core/src/engine/field_authority.rs:71 | `<snapback4_core::engine::runner::Runner>::authorize_fields`
0.043 | snapback4/crates/snapback4-core/src/schema/columns.rs:53 | `<snapback4_core::schema::Schema>::refuse_private`
0.043 | snapback4/crates/snapback4-core/src/schema/through.rs:25 | `<snapback4_core::schema::Table>::engine_field`
0.042 | snapback4/crates/snapback4-core/src/store.rs:1122 | `<snapback4_core::store::Tx as snapback4_core::rows::Rows>::holds_assets`
0.041 | snapback4/crates/snapback4-core/src/schema.rs:1438 | `snapback4_core::schema::contains_system_principal`
