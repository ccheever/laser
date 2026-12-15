# Panel Monitor audit response

## G2 · selective fallback

Each generated stats and unknown-call comparison now observes a successful return from the foreign `panel_call` symbol inside that adapter invocation. The negative control answers unknown names with the Rust implementation. It must agree on the refusal and then fail specifically for a missing K call. The [generated harness](oracle/generated.rs) and [scratch bindings](oracle/controls.py) leave the measured code unchanged.

## G3 and P4 · first memory key

A bare `MemAvailable:` consumes the first matching line even when a later duplicate has a value. The Rust fixture with 2048 kB total and a later 1024 kB available reports 2 MB used and a full fraction of 1. The replay checks lengths 12, 13 and 14 and the corresponding total-memory prefix. The generator now varies bare, partial, indented and repeated keys. The full check changes each inclusive length comparison to a strict one.

## G4 and P9 · CPU line starts

A model name containing a space followed by `processor` adds no core. With one real processor and load 1, the Rust fixture reports one core and a busy fraction of 1. The replay distinguishes line starts, spaces and tabs and checks eight-, nine- and ten-byte prefixes. The generated cases vary these positions. The full check seeds the extra match after a space.

## Other replay gaps

`test_panel_sign_and_separators` checks signed zero and a negative value (P1), form feed and vertical tab (P3), and all-whitespace and nonempty refusal text (P11). These cases now run directly in K. [The hand mutations](oracle/mutations.json) include all three.

## Host and scope

The CLI comparison uses the same machine fixture for both processes and compares every byte. Live-root invocations also run. Linux readings may change between processes. A live Wayland display remains untested. All six [rows](coverage.csv) stay at rung 2 because no dependent exists. See the [mutation sample](oracle/kmutate.tsv) and [equivalence arguments](mutation-survivors.tsv).
