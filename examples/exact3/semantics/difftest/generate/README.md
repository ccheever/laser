# Generating a case

Run `./check.sh` here for the Rust comparison and K replays or
`../check.sh generate` for the joined build and Cargo integration too.
The full crate gate also runs every other group.

`dt_gen_choice` takes one editable SplitMix state, a choice site and
context bits. It replaces all 20 weighted decisions across Gen, including
the refusal of an unavailable action or event. Bit order follows
oracle/spec.py. K computes the weights, skips disabled arms and advances
the stream exactly once. `dt_gen_names` returns the ordered read spans
for an action or derive. The caller owns a buffer of one word per input
byte. The invalid UTF-8 result is all ones. The Rust input is a str.

The public Size and case interface remains partial. Rust constructs
declarations, renders expressions and events, maintains read sets and
retries on the compiler diagnostic. The private oracle runs both call
settings on the stock generation paths and compares each selection and
subsequent stream position. It keeps one witness per observed site,
context and outcome for replay. Cargo runs the untouched case tests
against the integrated library. The local oracle does not call the
compiler or replace the Cargo tests.

Scaffolding comprises 8 lines of names adapter, 86 lines of Rust
instrumentation and fixtures, 126 lines of extraction, replacement and
replay rules, 11 shell lines and 91 lines in the shared group runner.
