# TOML limitations and compiler history

No open compiler issue blocks the reader. The remaining partial API
rows involve Rust-specific visitors, serialization and macro expansion.
See [the report](REPORT.md) for the current verification scope.

## Friction

The first native link of position.lsrk plus text failed under Xcode 27.
Even a scalar test using printf needs the system stubs.

    ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libSystem.tbd: malformed file
    /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libSystem.tbd:4:20: error: unknown architecture
    ld64.lld: error: undefined symbol: printf

The scratch clang launcher drops -fuse-ld=lld on Darwin. A selectable native
linker would remove it. No changes to K, compiler or SDK.

Calling bt_bad(edit p:, at: p.pos) failed with
`[LSR1003] Error line 1332:5 (310858..310896): aliasing conflict on `p`: cannot acquire Shared access while Exclusive lock (from 321005..321037) is active (Law 1)`.
The local pos=p.pos before the call works. Reading a scalar field before
starting the exclusive loan would make the direct spelling possible.

A nested dependency import using

    from "vendor/base/text.lsrk" import base_validate

reports `K line 1: expected a sibling .lsrk filename. Native K modules cannot import scripts`.
A symlink to vendor reported `K line 2: expected a unique sibling file for number.lsrk`.
The check stages real siblings in scratch for native imports. Explicit targets
join the staged files. I would use a relative dependency path on both targets.

## Scope of the adapter

No open compiler blocker for this reader. The crates.io archive declares
autotests=false and ships no tests/ directory. The test-data dependency
supplies the corpus separately. The Rust overlay exercises packaged units
and docs and the real dependent. An upstream checkout's unpublished test
directory is unavailable under the network fence.

## Checked 64-bit multiplication on wasm32

Reproduced during audit follow-up with compiler 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe.
Save this as mul.lsrk and run
`"$LASER" build mul.lsrk --target=wasm32 --lean --release -o mul.wasm`.

```
@export_abi
pub fn mul(x, y: u64) -> u64:
	return x*y
```

Observed exit status 1 (scratch path elided).

    wasm32 clang failed (exit status: 1):
    wasm-ld: error: …/--628c66.o: undefined symbol: __multi3
    clang: error: linker command failed with exit code 1 (use -v to see invocation)

The reader detects overflow before updating its accumulator and uses
wrapping arithmetic for the discarded bits. Checked multiplication would
trap on the new 0x10000000000000000 vector and depends on the missing
linker symbol on Wasm. No change to the compiler or vendor modules.

## Follow-up on compiler 2f0700f0

The checked multiplication reproducer above now builds a 920-byte
wasm32 module with the original command. The accumulator still needs
to check the TOML range before allowing arithmetic to wrap.

### Friction with subslice returns

Save this as subslice.lsrk and run `"$LASER" test subslice.lsrk --json`.

```
fn bp_label(d: Slice[u8], field: u32) -> Slice[u8]:
	return d.tail(field)
pub fn test_label() -> bool:
	return bp_label(d: b"ab", field: 1).len==1
```

    [LSR1002] function `bp_label` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)

Changing the first parameter to `project d: Slice[u8]` produces
`K line 1: expected parameter or edit parameter`. Inlining the windows
works. I would like the suggested parameter syntax to parse in K.

### Module names

Put a function in project.lsrk and try the import
`from "project.lsrk" import base_toml_project`. The import check
reported `[LSR0002] expected module path; found project`.
Renaming the file to projection.lsrk fixed this. The check exercises the real imports across both assemblies.

### Lean replay

A replay helper that checked error bytes and walked typed rows failed
the wasm32 release build with `bp_verify ... Lean cutpoint check failed.
Function not proved. See loops on K lines 3388, 3395, 3416.`
The helper is reproducible by joining bp_match back into bp_verify
in oracle/project_tests.lsrk and using the replay build from check.sh.
Splitting the two loops into separate functions works. The verifier
also accepted the split production implementation. No outstanding
compiler issue prevents the checked port from building.

The encoder replay exhibited the same Lean failure when one helper
unpacked scalar words and compared two different outputs. The build
reported `be_verify ... Lean cutpoint check failed ... See loops on K
lines 2879, 2884, 2892.` The input in commit 7e18a6382 can be rebuilt
by concatenating the encoder sources from oracle/encoders.py and the
three K helper and vector files there. Splitting manifest comparison
into be_manifest avoids the combined function.

## Compiler update 6

No compiler issue blocks the snapshot 007 reader. An initial debug Wasm
replay with the new 300-key vector reported `RuntimeError: memory access
out of bounds` in `laser_bt_compare`. The replay allocated 1,024 entries
in each of two scratch arrays despite a 301-event input limit. Reducing
both to 301 let all 219 reader tests run on debug Wasm. An explicit
diagnostic for exhausted Wasm stack space would help distinguish this
case from a bad event offset.

Shared numeric records and direct callbacks can carry K data between
modules. They cannot instantiate arbitrary Rust serde visitors, implement
a Rust procedural or declarative macro, or replace the concrete BTreeMap
and Vec values required by the Rust Table ABI. The K reader already owns
its table logic, numeric conversion, sorted links and error decisions.
The integration overlay now carries K numeric bits directly. Remaining
Rust roles are listed in [coverage.csv](coverage.csv).
