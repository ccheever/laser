# Expansion study

The first slice used the four action names from the numbering regression,
seven boundaries and 24 seeded names. The 35 prefix lengths agree on
three builds. Flipping the separator test failed the replay. A zero-residual
native build omits the residual field entirely. The first harness also
searched for the Wasm LEAN spelling in the native log and exited early.
The corrected check reads the native CheckIr line.

[Paired samples](oracle/bench.csv) include a repeated Rust control.
Both paths borrow the same 321 bytes and allocate no per-call heap
storage by inspection. Median elapsed times for 350,000 calls were
934458 ns in Rust and 687042 ns in K. The control varies widely on
this shared machine. No shipping or parity conclusion follows.

## Expressions

The checked document loans support iterative scope entry and scratch
rollback. Substitution uses an explicit binder log, with free-name
queries on demand. The call predicate can observe every evaluation.
K asks for individual decisions and can recompute from the immutable
input and the replies. This avoids storing a host callback. It also
repeats work at the boundary and makes long lists expensive.

The first integrated substitution run passed 167 syntax tests and the
validation regression. Its initial projection failed to compile with
E0283 on a range endpoint and E0609 on the old items field. The codec
now uses typed u32 endpoints and the shared edges array. The combined
expression replay matched 30 substitution and 15 sharing vectors, plus
the 35 prefix cases on all arms and Wasm. Predicate decisions and call
count are recorded alongside the tree. The replay compares the shape
and cells of the result, preserving source coordinates.

## Derive resolution

The graph uses six words per declaration and one word per ordered pair,
plus depth-first scratch. Direct aliases are chased in a loop. A
placement frame reserves all mandatory lets before evaluating any of
their values. A strictness bit and a count saturated at two distinguish
exclusive branches from short circuits. The 57-tree replay and a
separate 168-case adapter run passed. The adapter constructs component
projections, while K decides which of the supplied fields count as reads.
The graph remains quadratic even for long sparse chains.

## Call expansion

The local pass reads a snapshot of the original actions, selecting the
first declaration on duplicate names. The lifted pass follows the marked
call path, tracking captures, curried reads and the outermost occurrence
of a repeated action. The collection search maintains separate block
and callee stacks. Both stages return their diagnostic list in first
encounter order. The host translates known static IDs and constructs
Cow, user-visible vectors and maps.

The four-file scratch replacement passed the syntax suite and validation
regression. A second run tapped eight group boundaries on both the stock
and adapted copies, leaving the tests unchanged. The 32,177 records
matched byte for byte. With calls to write during debug formatting the
stock unit tests took 174 seconds and the adapter unit tests took 117
seconds on this machine. The harness now formats a record in memory
before writing. These times measure tracing overhead and shared load.
