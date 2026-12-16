# Surface group

## Ibex and terminal providers

The missing capability for each row is a live host import that
preserves the VM's root stack across allocation and reentry. K can
issue requests for the host to perform. A K native owner can retain
numeric root IDs but cannot call the VM itself.

| Row | Direct host lines held back | Minimal import | Required host effects |
| --- | ---: | --- | --- |
| surface_js.rs | 127 of 766 | [surface_js.lsrk](repro/surface_js.lsrk) | Ibex call_value, typed array borrowing, external native registration, terminal SurfaceStore publication and wake |
| wire.rs | 38 of 276 | [wire.lsrk](repro/wire.lsrk) | Ibex push_root, root_at, array operations and heap_string_to_rust |

These conservative counts include each source line containing a
direct VM or store member access, wake invocation or array operation
once. They exclude indirect helpers and surrounding unported glue.
Reproduce with the following expression on each source file.

    grep -Ec '\bvm\.|\bstore\.|\bwake\(|\barray_(push|get|len|delete)\('

Running laser check on either minimal import reports
`K line 1: expected fn or pub fn`. A terminal frame also needs its
backing store to remain valid for the last reader. SurfaceStore
retains an Arc to that storage. The group keeps the host operations
and reports both rows partial.

## Dependent

The pinned package has no reverse Cargo dependency. The integrated gate
requires one. No synthetic consumer gets rung 3 credit.

## Friction

The native owners now join the published executable modules from
shared in scratch. The scalar driver keeps the published six-file
order. A private implementation at the end of conversion.lsrk is
used by both the wire session and the replay tests. An owner build
that accepts executable siblings directly would simplify that join.

The K formatter and the scalar archive both export base and Plan
helpers. The linker reported `duplicate symbol: laser_base_validate`
and other duplicates. The scratch build localizes helpers on ELF.
Mach-O nm prints an extra leading underscore. LLVM 18 reported
`llvm-objcopy: error: option is not supported for MachO` for
`--keep-global-symbol`. The bridge preserves the raw ABI names
and renames helpers per archive there. A compiler export allowlist
would avoid these tool-specific steps.

The generated scalar wrapper rejects a 2^32-byte loan with
`OverflowTrap`. The owner methods reject lengths above i32::MAX.
The old adapter reproduced the panic in wire.rs on a zero-filled
mapping even though Rust consumed just nine bytes. Now K reads
one field at a time for large inputs and emits string lengths
separately. Rust still holds the wide offsets, preorder index,
page directory and final output buffer. A segmented K slice with
wide offsets could own those too. See [wide.lsrk](repro/wide.lsrk).

    pub fn byte_at(raw: Slice[u8], i: u64) -> u8:
        return raw[i]

    check wide.lsrk: FAILED (0.31 ms, 1 diags, 0/1 checks deleted)
      [LSR0105] Error line 2:2 (47..60): storage index or extent: expected `u32`, found `u64`

The installation test initially used `if r>>48!=as_u64(effects[i])`.
The compiler reported `[LSR0010] mixing operator precedence classes
requires explicit parentheses (...)`. Wrote `if (r>>48)!=as_u64(effects[i])`.
A documented precedence rule for shift versus comparison would let
the direct spelling work.

Ibex register_named_external_native retains a static module key.
Passing a short loan built from K's property buffer produced
`error[E0597]: bytes does not live long enough` and
`argument requires that bytes is borrowed for 'static`. The bridge
uses the exact static name after asserting equality with K. A generated
Rust constant for exported K literals would eliminate that duplication.

## Native owner imports

The direct sibling test rejected unused imported operations with
LSR0202. Import only the operations used by that consumer. A native
owner can import declaration-only siblings. The native driver joins
the executable shared modules in scratch and the sibling tests keep
the original imports. The lead has refreshed the terminal vendors.
The outstanding requests for shared lifetimes are in NOTES.md.
