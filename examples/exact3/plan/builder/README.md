# Building a plan

The [public map](../README.md#srcbuilderrs) names the K operation for
each method. The caller owns a private candidate for its entire lifetime.
The shared PlanBuilder tracks indexed types, pending design values and
the finish boundary. Mutable stores are sibling arenas in the same scope
as the candidate, passed only to operations that use them.

| State | Owner and operations |
|---|---|
| Header, tables and cells | plan_builder_new initializes the identities and eight generic stacks. plan_builder_from_plan takes an owned plan. A borrowed plan must first be detached. Table appends preserve order and row IDs when relocating a run. |
| Pool, spans and text | plan_builder_str appends a copy on the first occurrence. The index refers to IDs. On resume the last ID of equal text wins. |
| Code and assembled bodies | plan_builder_code takes a completed body from plan_asm_finish, including Return. It compares all bytes before sharing an offset. Only bodies added during this construction participate. |
| Data | plan_builder_data appends an encoded value even on repetition. plan_builder_no_data returns the current empty tail. |
| Type index | Structural equality includes the range start, range length and maximum. Resume includes duplicate rows. Choose the lowest matching ID after a kind change. |
| Design values | Queue copied strings with the target row and table. plan_builder_finish interns them in insertion order, writes the IDs, validates and consumes the builder. |
| Publication | plan_builder_plan provides a read-only view during construction. Discard the private candidate on capacity refusal. Only a successful finish transfers its stores. Release indices and temporary stores on either outcome. |

String and body indices use powers of two. At bucket i the word at
2i is the chain head. At row j the word at 2j+1 is the next older
entry. Zero terminates a chain and positive words encode ID plus one.
Rebuilding visits IDs in insertion order. Strings and bodies can
therefore share collision handling without retaining duplicate keys.

## Reproduction

Run `./builder/check.sh` with the lane environment. Cargo builds the
unmodified library. The Rust probe compares four pool calls per input
against the native K entry and supplies a compact batch for laser test.
The builder fixture harvest runs the pinned tests with all assertions.
The replay entry receives the operation, arguments and input plan. Rust
compares its output ID, length and every byte of the new plan against
the saved results. Each call resumes from an owned copy of its input.
The fixtures have no unchanged code or constant images. The separate
pool test keeps a live cache for repeated code. One observation for
each of the twelve operations also runs on all three laser test arms.

The temporary table capacities start at the incoming row counts and
double on relocation. The type index checks all six key fields on
collision. A change from record to string unlinks the previous key
before linking the new key. Lookup chooses the smallest matching ID
even if a more recent link appears at the front of the chain.

The combined scenario applies an ordered sequence to a new builder.
Its Rust and K versions use the same inputs and compare the entire
candidate before validation. Some cross-references deliberately point
at incompatible declarations. The tests of publication use separate
inputs. The harness covers all 92 public methods, including reading
the candidate before publication and resuming it.

The declaration helpers accept optional IDs as PLAN_NONE and distinguish
optional codes with explicit presence flags. Input text spans refer to
the accompanying data slice. Locale and fetch header spans alternate
keys and values. The range of arm IDs returned by region is contiguous.
Handler argument and look binding ranges select the input arenas and
are rebased on append. set_looks preserves order among equal states.

The differential harness has 1,125 lines of Rust, Python and K and a
five-line launcher. Generated ABI bindings are scratch outputs.

## Persistent session

The integration gate replaces the scratch builder module, including
its HashMaps, with an owner session. The Rust forwarders reuse only
the public signatures. The K argument projections receive primitive
arrays, string spans, values and completed bodies. Rust caches an
immutable projection while a caller holds plan(). Each subsequent
edit drops that projection. The owner supplies the arena sizes for
validation, resolves pending values and decides whether to publish.

The negative build inserts an early return in each of 94 generated
session bindings in turn. Its unchanged scenario must still reproduce
the stock bytes before the negative cases run. The adapter templates
and generator have 690 lines, excluding generated methods and ABI.

At 0c2125d90 all 22 three-arm tests passed and the eight targeted
K edits failed. The persistent session build approved 2,258 of
3,570 sites. All 94 omissions were detected. Debug exposes the plan
and omits the original private index state. That revision collapsed an invalid
optional ID with all bits set into absence.

plan_builder_default creates a blank candidate without generic
stacks. PlanConstruction.blank dispatches that entry. Tests cover a
nested list, zero stacks, slot flags before edits and failures at row
and buffer boundaries. The hash bucket now combines both halves of
a key. This avoids placing every list maximum for one element type
into a single chain. The bound helper added in 6086cb15f has a
separate test for overflow of the cell count.

## Invalid optional IDs

In a candidate, an explicit all-ones ID and an absent option both
have a low word of PLAN_NONE. The former carries a one in the high
word of its owned cell. The wire format is unchanged. The owner
preserves the flag during relocation and snapshots. On resume it
restores the flag from the same presence vector used by the codec.
The first four positions belong to the header. Each further position
corresponds to one optional field in table order, then row order,
then declaration order. The regular validator rejects the invalid ID
at the original field. Only a validated plan can be published.

When constructing a typed row with a present all-ones ID, call
plan_builder_present with its table, row and field after append.
plan_builder_finish_present accepts the four header presence bits.
Use plan_builder_finish for wire inputs without those bits. The font
stack argument reserves bit eight of the low word for family presence.
Type lookup distinguishes a marked element from a missing one even
when the low IDs and all other key fields agree.

At d9c44a719 the complete session replay passed on 9d7587d8. All 23
three-arm tests passed and the eleven targeted edits failed. The
persistent session approved 2,289 of 3,611 sites with 1,322 checks
remaining. The 94 binding omissions were detected. Both stock and
substituted runs passed the same 164 tests with three ignored. Nine
publications were observed in the substituted suite and one in the
18 dependent tests. Debug still omits the private indices.
