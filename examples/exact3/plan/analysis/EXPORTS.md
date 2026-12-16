# Stable K exports for plan analysis

| Rust item | File to vendor | Stable K signature | Consumer |
|---|---|---|---|
| `TIMER_FIRE_LIMIT` | [shared/timer.lsrk](shared/timer.lsrk) | `pub fn pa_timer_fire_limit() -> u32` | `semantics/difftest` due loop in `observe.rs` |

Copy the file unchanged beside the caller and import the function.

```lsrk
from "timer.lsrk" import pa_timer_fire_limit
```

One advance step allows 4,096 timer fires. Initialize the held input's
remaining allowance with `pa_timer_fire_limit()`. For a count of completed
fires, check `fires>=pa_timer_fire_limit()` before firing again. The caller
owns the count. The module has no imports, storage or host requirements.

[The import test](shared/timer_tests.lsrk) checks the last permitted
count and the first exhausted count. Run it with
`"$LASER" test shared/timer_tests.lsrk --json`.
