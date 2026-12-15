# Checks

`./check.sh` reharvests Rust's answers, runs K on native release, ASan
and UBSan, Pilot and Wasm, and compares the stock and scratch builds
of contract-types and contract-analyze. `./check.sh build` needs no Rust
source tree. `bench` measures checked and refused MIDI calls and the
whole checker. `audit` runs kmutate on each file with a separate copy
of the probes. All K declarations have the prefix `ct_ck_` or
`ct_checks_` except the static strings and unchanged providers.
This group publishes no new public Rust API.

## Contracts

| Original behavior | K entry | Runtime data and result |
|---|---|---|
| can_unify | ct_checks_accept | Two type trees, directional bounds and vocabulary membership |
| roster_accepts and roster_spelling | ct_checks_roster | Stdlib tag, spec string and optional type yield acceptance or a display spelling |
| call_arity | ct_checks_arity | Split 64-bit count and parameter strings yield the complete signature diagnostic |
| unknown_type, unknown_field and unknown_props | ct_checks_unknown | Name ranges in declaration order yield a diagnostic with a unique spelling hint |
| option_field_error and option_compare_error | ct_checks_option | The field set or a pair of type loans yields a diagnostic |
| check_function_cycles and check_shape_cycles | ct_checks_cycles | Declaration names and ordered syntax visits yield the cycle path, span selector or resolver fault |
| check_command | ct_checks_command | Expression rows, action owner and host vocabulary select a command provider or check its arguments |
| glass_group_value and style_value | ct_checks_value | Expression rows request inference, a binding, or the two branches, then select a type or disagreement |
| check_surface and check_attr | ct_checks_attr | Named arguments and scope metadata yield inference requests, ordered surface types, or a diagnostic |
| collect_owner_scopes and check_view | ct_checks_visit | A sibling list yields a visit order. Child calls borrow their own scopes. Completion and option-match results choose remaining visits |
| owned_scopes and infer_owned_state_initializers | ct_checks_owners | Region and declaration rows select scope frames, state visits, publication order and the first error |

## Storage and errors

The private ABI takes a word slice, four text slices and mutable word
and byte buffers. The high result word supplies a status or expression
selector. The low word counts output bytes. All ones asks the caller
to discard this attempt and grow the buffers. K owns cursors, the
cycle index and stack, spelling selection, output construction, MIDI
packet validation, audio ranges and the order of calls to providers.
The ABI borrows well-formed expression, type and component rows from
the adapter. Rust strings already have valid UTF-8. Numeric expressions
retain their binary64 bits. A row's index refers back to the original
expression and span. The projection never serializes a Rust pointer.
The caller holds the loan until the result has been consumed.

Each inference request names an expression that has no type reply yet.
The adapter calls the existing sibling provider and appends its answer
or propagates its error. The same mechanism serves frame, popover, range,
media, route, locale, attribute, expression-arm and action providers.
In the joined build, landed siblings use their K implementations.
A shape resolution error is retained by index until the traversal
selects that field. Function calls follow the syntax provider's walk
order. Region visits borrow Scope and Sink from their owning modules.
K emits one byte per step for those provider calls. No binding map,
inferred slot, or published type is retained in the K call after return.

The expression projection uses six header words and sixteen words per
expression. Direct children occupy contiguous ranges. Type replies
reference display text and an optional list item or record schema.
In command and attribute diagnostics, site zero selects the invocation
or attribute. Positive sites select expression index plus one. The
initial high bit of a request distinguishes it from a diagnostic.
Program order matters for surface arguments, failures in nested regions,
and state initializers that read earlier slots.

## Comparisons

The fixed oracle retains the unmodified list-maximum test and its 18
directional comparisons. Wasm replays both prefilled and incremental
command and attribute requests. The application comparison also covers
ordered errors in 12 views and the final slots and visible names of
360 initializer runs. The generated checker uses the original and
adapted providers in one executable and exercises all eleven entry
points. The grammar accepts Rust strings, typed nodes and numeric MIDI
octets. Byte inputs include all 256 values. The haptic spelling check
enumerates every ASCII edit of the Plan table to check ambiguity.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1683 |
| Rust projections | 493 |
| Rust adapter | 762 |
| Rust benchmarks | 110 |
| Python | 442 |
| K private probes | 307 |
| Shell | 24 |
