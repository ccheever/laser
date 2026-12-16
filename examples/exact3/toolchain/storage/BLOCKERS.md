# Storage blockers

No NT execution environment on this Darwin arm64 machine. The Rust
Windows tests require real private NT files, lock streams, junctions and
a Windows x86_64 process. No remote execution allowed by the brief.

## Remaining files after Update 7

Line counts are the source files still withheld from complete or
replayed credit. They include work already verified at rung 2.

| Rust file under toolchain | Lines | Capability needed | Minimal K |
|---|---:|---|---|
| src/local.rs | 583 | Windows working root and held-relative opens for seeded_windows_working_paths_are_distinct_from_confined_names | repro/local.lsrk |
| src/cache.rs | 385 | A joined Manifest decoder publishing the validated ordered file table for admission | repro/cache.lsrk |
| src/local_windows.rs | 142 | Real NT directory handles and identity after clone and child descent | repro/local_windows.lsrk |
| src/cache_windows.rs | 130 | Handle-relative private NT creation and bounded reads | repro/cache_windows.lsrk |
| src/cache_windows_tests.rs | 162 | A live Windows volume supporting alternate-stream lock contention and reparse points | repro/cache_windows_tests.lsrk |
| tests/support/junction.rs | 11 | cmd.exe with mklink /j under the test user's account | repro/junction.lsrk |
| tests/windows_cache.rs | 281 | Native x86_64 Windows launch of Cargo's exact-bootstrap.exe | repro/windows_cache.lsrk |

The six NT files reduce the first missing host observation to an ABI
predicate. Each passed laser check with zero diagnostics on 3214567e.
The predicates cannot produce those observations themselves. rustc -vV
reports aarch64-apple-darwin and cmd.exe is absent. The filesystem
coverage row for directory_windows.rs is untouched. No native driver
or test pass is inferred from modeled replies.

For the cache probe copy toolchain/types.lsrk next to cache.lsrk in
scratch and run laser check cache.lsrk. The requested XtcManifest is a
proposed lead declaration. The existing xtc_archive_manifest consumes
decoded fields. The missing decoder is a group interface issue. The
checker correctly reports the missing type.

```
cache.lsrk:   [LSR0101] Error line 5:1 (185..234): unknown type `XtcManifest`
```

## Friction

A kind-2 exact-fit read asks for one extra byte to detect EOF.
I wanted `var buf: FixedArray[u8,1048577]=fixed_new()` for this test.
The compiler reported `[LSR0102] FixedArray[T, N] requires positive
integer length N <= 1048576`. The replay lends 1,048,576 bytes and
calls xtc_storage_read for the final capacity-only request after checking
its offset and size. The native test exercises the real grow and read
with both file sizes. The isolated Wasm test links with a 2 MiB stack.
Production sources are unchanged.

The first joint edit signature for the chain used
`edit row, ids: Slice[u64]`. The compiler reported

```
[LSR1003] Error line 1992:2 (76290..76327): cannot write to read-only slice parameter `ids`
```

Each parameter now repeats edit. The first projection named its
output position out, yielding `[LSR0002] expected binding name`.
Renaming that position cursor fixed the parse. Neither issue needs a
compiler change. Update 7 accepted a locally constructed array of the
imported XtcSpan and passed an exclusive loan to the range builder.


Adding a verified binary search loop to the test using FixedArray
locals failed with "xtc_marker_trial (function 123) failed Lean cutpoint
check" and errors in all calling cases. I wanted to call
`xtc_complete_find(row: view,buf: buf.as_slice(),stamps: rows.as_slice(),order: order.as_slice(),name: key)`
inside the loop after validating the row. I wrote xtc_storage_index
in storage/oracle/replay.lsrk with plain slice arguments, an explicit
length guard and the same loop. It verifies without disabling checks.

The link-bound test lends `var ids: FixedArray[u64,8194]=fixed_new()`
to xtc_entered_step to test its 4,096-pair limit. I wanted the same
test frame to fit on both targets. The Wasm build reported
"error: stack frame size (65792) exceeds limit (65536) in
'laser_test_xtc_storage_edges' [-Werror,-Wframe-larger-than]".
The documented --wasm-ld-arg=-zstack-size=131072 applies to that
test build and kmutate only. No production stack change is required.

## Unmodified dependent

The stock CLI failed every_cli_id_is_produced_by_its_fixture at
cli/tests/fixtures.rs:237. The actual push.evolution-refused message
starts with "The candidate failed the compatibility check" and the
expected text has "the persisted-state compatibility check". The fixture
and CLI are outside storage. This prevents a clean rung 3 dependent
result. The socket limit in the first scratch path is independent.

## Integration boundaries

The archive API has no joined Manifest decoder returning the borrowed
rows that admission needs. The current driver still uses serde_json and
calls the other owner's validation. Shared places evidence has a different
host string from this machine. The probe runs with --mutate to avoid
writing lead-owned files. See storage/NOTES.md for the lead actions.

## Shared imports and remaining rows

The lead assembler's sibling list omits xtc_parent.lsrk,
xtc_index.lsrk and xtc_complete.lsrk. Storage imports them from
the published sources using storage/imports.lsrk and
storage/oracle/graph.py. This preserves the plan order. The full
graph verifies through that wrapper. The lead needs to add those
three imports and stage the shared files, lease and paths when
storage is selected. No copy or alternate declaration remains.

local.rs now selects both file cells with the shared lease and checks
parent and place records. It still needs NT support for delegation
and retains host PathBufs for syscall results and Rust error adapters.
cache.rs needs the Manifest deserializer and release reader contract,
and retains Rust conversion of public maps and the mkdir syscall.
local_windows.rs and cache_windows.rs, plus the three tests, need
the native Windows driver and execution environment described above.
No combination of portable completion traces can verify actual
filesystem effects on this host.
