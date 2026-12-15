# Fields

## Friction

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
with `error: expected expression, found reserved keyword `box``.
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

* In carried.rs the missing connection is the projection and session
  reader. Number-to-slot mappings, ordered strings, the plan's binding
  and handler tables, modal state and the common typed scene payload pool
  are not available together as a K reader. K computes on borrowed rows.
  Rust supplies those objects and still performs the session and scene
  operations. The default build excludes parts of the native and AppKit
  presentation code.
* In publication_helpers.rs the declaration cache calls for
  Site::with_styles and Sites::kind, and header_flags requests the result
  of Site::section_header. The projection implementation and corresponding
  plan traversal are outside this group's files. The K cache, map and
  flag operations work on supplied inputs. Other Rust owners still read
  the original Keyed fields directly. The adapter leaves those maps and
  the integrated cache in place.
* At origin/port/exact3 95645d51d, assembling every landed group produces
  130 diagnostics in state, windows and native. The saved compiler output
  in oracle/combined.log begins with unknown EaReplyEpoch, EaConstruction
  and CeWriter. The lead's paint and engine groups plus fields type-check.
  No edit to other groups or the shared types is required by fields.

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

## Rust oracle needs Lake

Four failures in tests/oracle.rs originate in the same external build
at core-difftest/tests/subject.rs:392. The log reports
`lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)`.
The reference pins Lean 4.36.0. Its test helper checks the elan default
and PATH. Neither has lake here. The lane forbids installation. The
pinned Laser Lean checker is present and passed both targets. See
evidence.json for the four names and original panic output. The
remaining nine targets were run separately and passed.
