# Warning, scope and recursion inputs

Run `./check.sh` here after sourcing the lane environment.
The [observer](../corpus_cases/README.md) runs each body in an
isolated process. The table counts the original non-ignored tests.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/scope_review.rs | 62 | 230 | 0 |
| it/stack_depth.rs | 14 | 51 | 0 |
| it/warnings.rs | 32 | 257 | 0 |
| it/warnings_role_keys.rs | 6 | 45 | 0 |
| it/warnings_screens.rs | 12 | 53 | 0 |
| it/warnings_time.rs | 6 | 50 | 0 |
| Total | 132 | 686 | 0 |

One additional run invokes the original ignored stack probe.
It exercises the parse pass on a view with 24 levels and a
2,048 KiB worker stack. This is the independent probe in the
evidence. The unmodified suite retains its ignore attribute.

Both ABI drivers scan all 687 sources, including the full raw
and logical token streams. The three-way check compares 660
ordinary frames and 27 large ones. For the latter the generator
verifies the Rust spans are contiguous and checks line and column
increments. It encodes long runs of spaces with their exact lengths.
K reconstructs all bytes and checks each raw token against the Rust
kind, byte length, position, line and column. The plan codec and
diagnostic checks use the same replies as the ordinary cases.
Rust still runs the compiler, the stack probes and the assertions.
