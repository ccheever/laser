# Inline expansion study

## Names

The primary workload for this first boundary is 100,000 owned UTF-8
strings from lifted("viewport", i), i from 0 through 99,999. Run eight
alternating paired samples and retain all elapsed nanoseconds and byte
totals. Both drivers materialize and drop each String. K borrows a
zeroed buffer with eleven spare bytes. Include the generated binding
and Rust output validation. The allocation sizes and host conversions
differ, so these samples describe the boundary and cannot establish
shipping parity. Timing does not gate further work.

The 44 name cases passed all three test builds and Wasm. Each call
checked exact and spare capacity and an unchanged short destination.
The device fixture comes from the gated viewport test. The two
delimiter faults failed 40 and four tests respectively. The paired
samples are in oracle/bench.csv. Each side produced 1,388,890 bytes.
The K entry uses no heap and needs at most 19 caller bytes for these
inputs. Rust owns each returned allocation. The machine was shared.

## Normalized input and route expansion

The private generation borrows the landed normalize/store and objects
functions. Each object holds type, tag, length, capacity and payload
offset. Null is internal zero. The caller must discard the work slice
on a poisoned cursor. Moving the field schedule out of the iterative
shape constructor cleared a Lean cutpoint failure on cs_in_zero and
its caller. The initial failing log is recorded in the lane blockers.
The adapter ABI needs only one edit loan and three argument IDs.
Nested expressions, lists and style children can therefore be shared
between a route use and a pending frame without aliasing two loans.

The initial native driver matched 88 AST queries. With visit selection,
outlets, gates and slots it matched 170. The tests compare logical
fields, order, type IDs, tags, spans and floating payloads across
different layouts. The initial and expanded scratch adapters each
passed all 167 syntax tests and one validation test. This does not
establish standalone expansion. Each call currently marshals a new
document and can allocate far more memory than the Rust walk.
