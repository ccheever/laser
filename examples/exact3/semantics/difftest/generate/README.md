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
declarations, renders expressions and events, maintains send and action tables and
retries on the compiler diagnostic. The private oracle runs both call
settings on the stock generation paths and compares each selection and
subsequent stream position. It keeps one witness per observed site,
context and outcome for replay. Cargo runs the untouched case tests
against the integrated library. The local oracle does not call the
compiler or replace the Cargo tests.

## Read tracking

The scratch adapter replaces the whole of `gen/reads.rs`. Its three
byte buffers contain no Rust strings or map entries. K chooses what to
append and when to publish. A branch saves an opaque buffer. A join
reads the other arm in insertion order. A definition reads the previous
version of itself before replacing that entry. Only the published
prefix survives a short write. The snapshot drain clears on success.

The private comparison builds two copies of the generator, runs the
same 5,668 programs through both and compares emitted source, events
and the call flag. It also compares 1,000,000 identifier scans and
1,000,000 generated sequences, including every entry of the read map.
Only the test oracle unpacks the backing. Twelve recorded state traces
cover replacement, empty and Unicode roots, test bypasses, field paths
and repeated drains. K retries each short capacity before exact fit.
The twelve skipped binding tests execute the same adapters as the
comparison. The Cargo overlay uses the same replacement and logs calls.

## Navigation

K emits the route table and derives. Each successful `dt_gen_nav_derive`
returns a declaration with the type and spans of its name and expression.
The adapter passes those spans to the existing K read tracker. The caller
starts with a zero cursor. A short write keeps the cursor and RNG at the
prior declaration, so the caller can retry with a larger loan.

For a statement, lend eight zero words to `dt_gen_nav_step` and keep the
same RNG throughout. A nonzero request gives the argument slot in the
upper bits. Its low byte selects a numeric literal, a numeric expression
or a string expression. The surrounding generator supplies those existing
operations. K chooses the argument order and draws the final verb after
both arguments. At zero, call `dt_gen_nav_render` with the returned job,
the readable router name, indentation and replies. A short output loan
returns 0xffffffff. Retry rendering with the same job. The router table
is read from `dt_gen_nav_table`. No original navigation body remains
in the adapted copy.

The private comparison includes a million navigation statements and
checks the final stream position and saved snapshot names. The portable
replay includes the route table, 16 declaration sequences and 512
statement traces with the RNG state on both sides of each request.
A private test covers computed dot-only arguments.

The installed read and navigation adapters have 129 Rust lines.
Another 374 Rust lines supply test instrumentation. The extraction
and replay builder has 230 Python lines and the stateful K replay
helpers have 211 lines. The production implementation remains
independent of these files and of the Rust tree.
