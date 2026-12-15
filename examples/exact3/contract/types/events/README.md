# Event types and commands

This group uses the parent schema and text provider and the algebra
group's byte writers. K publishes the field layout. Rust decodes the
completed descriptor into the enclosing checker's existing shape map.
The vocabulary in declarations.lsrk is a committed snapshot of the
fixed record definitions. Fields are compared in the order in which
the source declares them. A second replay starts with occupied names.
The two host records must preserve authored definitions.

Run `./check.sh` from this directory to check the replaced modules
listed in coverage.csv. `./check.sh build` only needs the compiler
and the parent K files. `./check.sh audit` seeds independent faults.
The selector generator compares the public error ID, message and span
with the original checker. The byte interface also rejects malformed
UTF-8. The group replaces all eleven modules in its disposable checkout.

## Public interfaces

| Rust | K provider | Owner |
|---|---|---|
| HANDLERS | CT_EV_HANDLERS | immutable roster |
| is_handler, handler_payload, handler_parameters | ct_ev_handler | K term and control selection |
| handler_arity, handler_accepts, handler_signature | ct_ev_handler | K count range, record check and text |
| handler_arity_message | ct_ev_message | K declaration and diagnostic text |
| event_record | ct_ev_record | immutable record names |
| activity_option_type | ct_ev_command | type tag in caller's result |
| Scope::status_ref and StatusRef | ct_ev_status and CtStatusRef | borrowed resource, collection or mutation identity |
| Shapes::page_cursor, Scope::page_args, Scope::page_next, page_status | ct_ev_pages | cursor decision, binding rows and opcode |

command_input.rs borrows syntax and records answers to requests from
K. The driver provides type inference and enum admission. The K
validator orders the requests. message_input.rs exposes syntax roots,
member paths and complete displays from the type owner. The checker
holds the file and scope live until it copies a result out. Word and
byte buffers are private to the query. An output shortage discards
the attempt and retries. The diagnostic sink remains external.

The event names and static result vocabulary live in roster.lsrk.
The adapter exposes them as static Rust strings. The choice of result
at each call belongs to K. The partition check uses plan_account_field
from the unchanged Plan semantics snapshot. The message renderer uses
cs_typed_event from the syntax provider and the same escape and number
formatters as algebra. The payload module's original capture test is
appended unchanged to the disposable replacement.

resource_input.rs projects the types and field names of borrowed declarations.
Page parameters and refresh targets retain their source indices.
The status checker can request a lookup and a foreign result query.
The driver supplies the scope and collection owners. K selects each
query and chooses the returned diagnostic, span source and error tag.
The host releases all per-call buffers when it materializes the answer.

## Scaffolding

| Local component | Lines |
|---|---:|
| Rust oracle | 1,133 |
| Shared Rust input projection | 199 |
| Benchmark | 53 |
| Rust adapter | 678 |
| Python runners | 325 |
| K replay and private tests | 128 |
| Shell entry | 24 |

The parent supplies the runner, allocator meter, integrated workload
and Wasm launcher. Generated bindings and vectors are excluded. Run
`./check.sh bench` for the optimized paired samples and allocation trace.
