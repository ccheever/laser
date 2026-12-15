# Fields

## Friction

I reran the three sources under repro/ with 378c10b8. The literal
loop failed the Lean cutpoint check at line 1. Mixed indentation was
rejected at line 5. Rust 1.100.1 rejected the generated box argument at
keyword.rs line 50 and two later uses. The workarounds below cover
all affected lines. These diagnostic sources are outside join.list.

The host Clang needs a versioned linker name. The first wasm32 build
reported `clang: error: unable to execute command: posix_spawn failed: No such file or directory`.
A scratch symlink to the pinned toolchain's rust-lld fixes this. The
K source is unchanged. A compiler diagnostic naming the missing linker
would help.

### Iterating over a literal

The prefix copy for publication_helpers.rs fault hit this issue.

```
fn ce_fields_message(name: Slice[u8], edit dst: Slice[u8]) -> u32:
	let prefix=b"published scene: "
	if dst.len<prefix.len or dst.len-prefix.len<name.len: return 0
	for j in 0..<prefix.len: dst[j]=prefix[j]
	for k in 0..<name.len: dst[prefix.len+k]=name[k]
	return prefix.len+name.len
```

`laser verify publication_helpers.lsrk --lean` reported
`publication_helpers.ce_fields_message (function 14), declared on K line 157: Lean cutpoint check failed. Function not proved.`
A local length in the original nested loop also failed. Passing the
literal as a slice parameter works. I'd like the direct literal above
and a diagnostic that identifies the failing loop.

### Rust binding keywords

```
@export_abi
pub fn ce_separator_role(box: bool) -> bool:
	return box
```

For carried.rs separator_role, the first generated fields.rs failed
with “expected expression, found reserved keyword `box`”.
I used `is_box`. The Rust emitter could use raw identifiers.

## Stock integration

`cargo test --offline --locked -p exact-core-engine --test contract`
fails in the untouched pin with exit 101.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

This is outside fields. Keep the unmodified fixture and withhold rung 3.

The same failure occurred through the K overlay with
`cargo test --offline --locked -p exact-core-engine`. Full command results
are in evidence.json. No contract tests or shared fixtures were changed.

## Production interfaces

No lines in the four assigned paths remain blocked on K syntax. The
two external Rust test dependencies keep all 1,777 lines below rung 3.
The contract error is reproduced by the unmodified Cargo command
above, before any test can call K. A minimal K program cannot exhibit
either the missing Rust field or the absent Lake executable.

At origin/port/exact3 57ddbe47c the root assembly stops with
`FileNotFoundError` for vendor/base/002/text.lsrk, the first entry
in windows/join.list. Without windows, it reports
`ValueError: NumDecimal declared in snapshot/oracle (selected dependencies) and snapshot/vendor/num/records.lsrk`.
See oracle/combined.log. Both paths belong to other writers. Fields
uses the lead's current dependency projection. State supplies its
two selected libm functions. No change to shared types is needed.

## Friction continued

The group join cannot use native record imports for explicit native64
and wasm32 targets. One source still has to contain the implementations
for these targets. The dependency snapshots also use different indentation.
For example, the combination below models base 004 digest and the XST
reader in sites.rs.

```
fn digest_word(x: u32) -> u32:
  return x

fn ce_fields_identity(x: u32) -> u32:
	return digest_word(x)
```

The first scratch join reported
`K line 3879: mixed indentation. Use one tab or two spaces per level throughout the file`.
The standalone join normalizes indentation in scratch. The lead join
uses the unchanged tab-indented base 003 digest. Allowing separate source
units per target with one indentation convention per source would remove
this issue. Importing a record layout alone does not remove the need to
join private functions.

## Coverage handoff

The lead table still includes the four fields paths with stale claims at
57ddbe47c. For R6, use only the fields table for these paths and
remove the duplicates from the lead table. That last edit belongs to
the lead. The group instructions restrict our edits to fields/.

## Rust oracle needs Lake

Four failures in tests/oracle.rs originate in the same external build
at core-difftest/tests/subject.rs:392. The log reports
`lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)`.
The reference pins Lean 4.36.0. Its test helper checks the elan default
and PATH. Neither has lake here. The lane forbids installation. The
pinned Laser Lean checker is present and passed both targets. See
evidence.json for the four names and original panic output. The
remaining nine targets were run separately and passed.
