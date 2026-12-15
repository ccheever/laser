# Session waits

## Friction

In observed.rs the direct K transcription of the root loop
`while todo.len!=0:` with a nested instruction reader
`while r.pos<data.len:` and three arenas failed verification with
`suite.function 161 failed Lean cutpoint check` (ses_wait_paths).
I wanted to keep both loops in the traversal. Split the single-body
walk from the work list so each proof covers one loop.
Splitting off the instruction loop alone still gave
`suite.function 162 failed Lean cutpoint check`. Binding the output
length alone also failed. Moving the root initialization and publication
into their own helpers passed. All loops remain checked.

### App read

The operation in condition.rs is
`std::fs::read_to_string(&path).map_err(|e| e.to_string())?`.
I wanted to express a fallible read of a borrowed snapshot at the start
of compilation. Running `laser verify wait_host.lsrk --lean` on

```text
extern fn read_app(edit dst: Slice[u8]) -> u64
pub fn ses_wait_source(edit dst: Slice[u8]) -> u64:
	return read_app(edit dst:)
```

reports `wait_host.lsrk: K line 1: expected fn or pub fn`.
Workarounds item 17 describes the split. The host currently reads the
file and lends it to K. In observed.rs, ses_wait_next returns a request
for each typed operation and success advances a synchronous cursor.
The bridge still owns the handles. No compiler edits.

## Integration blockers

* condition.rs still needs a complete K implementation of the Contract
  parser and compile_path_source returning an executable Plan together
  with native diagnostics. The current syntax and compiler CLI groups
  explicitly retain Rust. The wait port handles the local lexer,
  admission and augmentation operations. Rust retains the Until object.
* observed.rs still takes a Rust-decoded Plan. The K Plan instruction
  reader works on projected rows. The route and evaluator adapter
  representations are incompatible. The evaluator bridge needs the
  concrete names, redirects, queries and typed_params from Routes.
  The published K route adapter retains different private fields.
  The Rust owner of the decoded Plan, Rc steps and scope stays visible.
* The dedicated iOS simulator in the last ignored wait_conditions test
  is unavailable on this Linux host. The engine and web versions run.
* Unfiltered Cargo tests fail at the Rust pin. The control failed eleven
  tests across six targets. See the waits report for output. No change
  to unrelated session assertions or reference fixtures is in scope.
