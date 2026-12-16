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

The earlier combined assembly and coverage problems cleared by
aa1a78cb3. No shared declaration edit is required.

## Friction continued

Compiler update 3 supports record imports with explicit targets. The
group still shares private helpers through one joined file. Dependency
sources have different indentation conventions. The example below models
the base 006 digest and the XST
reader in sites.rs.

```
fn digest_word(x: u32) -> u32:
  return x

fn ce_fields_identity(x: u32) -> u32:
	return digest_word(x)
```

The first scratch join reported
`K line 3879: mixed indentation. Use one tab or two spaces per level throughout the file`.
Both joins normalize indentation in scratch and leave the vendored
base 006 digest unchanged. Allowing separate source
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

## Slice length and structured Markdown

On Laser 3214567e a native Slice still represents the element count
with a u32. The compiler generates this check even for a function
that returns only the length.

```rust
let _len_s = u32::try_from(s.len()).map_err(|_| LaserError::OverflowTrap)?;
```

To reproduce on 64-bit Linux from the group directory, use a private
read-only mapping backed by zero pages. This reads neither the bytes
nor an uninitialized slice.

```bash
out=$(mktemp -d "$TMPDIR/length.XXXXXXXX")
"$LASER" build repro/length.lsrk --lean --target=native64 --release --emit-abi "$out" --static-lib "$out/liblength.a"
OUT_DIR="$out" rustc --edition 2021 repro/length.rs -L "$out" -l static=length -o "$out/run"
"$out/run"
```

The observed result was `Ok(4294967295), Err(OverflowTrap)`.
A native slice with a target-sized length and index would allow
larger inputs. The XST and removal adapters now pass pages. Markdown
uses pages for literal words, bold words and complete independent
paragraphs. A single unresolved structure can still exceed one loan.
In particular md_init needs at least 4,096 + 51n words before line
storage and pieces. A single unresolved 85,000,000-byte block can
exceed u32 words even though its source fits a byte slice. Neither
the limit probe nor the comparison allocates such a document.
Full coverage of those sizes also needs a paged pieces reader or
wider indexes in the shared Markdown implementation. No fallback
to the Rust reader is used.


## Combined engine assembly on 03cc742837

The lead assembly of all groups stopped with
`ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk`.
The public record and snapshot owner have the same name. This lane
cannot rename either one. I recorded the conflict in NOTES.md for the
lead. The 95-part fields subset verified and passed its tests. The
error happens in the assembler before invoking Laser. To reproduce
from the core-engine directory, run the following command.

```bash
PYTHONPATH=oracle python3 -B -c 'import combined; combined.assemble(combined.manifest(), [])'
```
