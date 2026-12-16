# What the native group still needs

Run `python3 repro/check.py` after setting the lane environment. It stages
the same K dependencies as the native oracle under CARGO_TARGET_DIR.

Only native.lsrk is expected to fail compilation on 3214567e. Rust's
public android_write_permissions takes a runtime predicate, including
closures over a caller's own state. LSR0105 limits a named function
parameter to a private function. Exposing a wrapper with a known body
would narrow this public API. A request and resume implementation can
handle the caller in a future joined port.

The other four files compile and run. They isolate missing provider
results without inventing compiler failures.

| File | Missing input | What the example demonstrates |
|---|---|---|
| packages.lsrk | Direct and carried origin from package_views | The same two hits are ambiguous only in the direct set. |
| slot.lsrk | Resolved export of the installed package | A missing declared main refuses. A package without a declaration instead contributes a directory watch. |
| windows_shortcuts.lsrk | Path compiler result on a warning-enabled build | The call accepts the read and rejects an absent plan at stage 11. |
| window_commands.lsrk | Runnable plan from text lowering | Stage 19 cannot supply an absent plan to Runner. |

The probes are separate from coverage totals and the group's vector
count. The provider rows still belong to their original groups.
