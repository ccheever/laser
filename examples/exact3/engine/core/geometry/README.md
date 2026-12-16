# Geometry and mini-plans

Run `./geometry/check.sh` from the core directory using the environment
in the [crate README](../README.md). The optional `vectors` argument
stops after harvesting Rust observations. The `mutate` argument runs
kmutate on the group implementations. Only a full run writes evidence.

## Layout

- `kind.lsrk` reads the control and button sizes from the fonts snapshot.
  It classifies all 35 wire kinds and checks the parent-child relation.
- `env.lsrk` validates the fold, regions, safe area and keyboard report.
  Float words preserve negative zero and fractional hinge widths.
  Validation and quantization have different domains. A finite negative
  region edge passes validation and fails conversion to layout units.
- `points.lsrk` accumulates a line grid or a sequence of UTF-8 fragments
  split at scalar boundaries. A declined host receipt writes no units.
  The caller keeps the original points, measured runs and optional frame.
- `driver.lsrk` checks the owner rectangle, band overlap and scroll
  travel. `refusal.lsrk` resolves keys and chooses the repair message.
  The Rust host still lends text, invokes the platform shaper, owns
  driver objects and exposes static diagnostic strings.
- `bindings.lsrk` keeps a sorted name index during inspection. K
  distinguishes a repeated static declaration from one involving a
  computed value, and orders the diagnostics within each binding.
  `box_style.lsrk` holds each box's style as the crate's published
  computed row (`../shared/style.lsrk`). It applies the declarations
  as `ComputedStyle::apply_box` does and derives the 13 facts each box
  gives the passes. It also answers the viewport and sized-image
  predicates and makes the border-grid check. `eligibility.lsrk` owns
  the four passes over these facts. The parent column belongs to the selected tree. Tree checks
  memoize depth and colour even for children listed before parents.
  Solver diagnostics precede the grid bounds reported in node order.

## Plans

The builder retains a pool of unique text. `intern.lsrk` uses open
addressing with byte comparison on collisions. Rehashing preserves
the first occurrence's ID. The adapter supplies the growing storage.
`compile.lsrk` writes pool records and code, chooses one layout version
for the whole plan and encodes each layout record with the shared K
codec. The host frames each record and supplies the style bytes.

`loader.lsrk` validates the section sizes, UTF-8, opcodes and operands.
`layout.lsrk` reads typed layout records. It validates later records
before checking child compatibility to preserve error priority. The
first four output words are three section offsets and the number of
constants. Each constant takes three words. Text spans borrow the plan.
Each layout row takes six words including its style span. Partial tables
are scratch until the complete load succeeds.

`dispatch.lsrk` uses a five-word continuation and separate value and
return stacks. A storage request leaves the instruction and budget
untouched. An emission consumes a step and the text value before
returning control to the caller. The caller either resumes or returns
the emitter's error. It releases both stacks after a terminal result.
`admission.lsrk` orders keys and counts used and missing constructs.
The Rust interface exposes mutable maps directly. In the adapter the
maps retain the public representation while K updates the totals.

## Evidence boundaries

The private copy of Rust has runtime replacements only. The control
size accessors and vertical split predicate are ordinary functions in
that copy because a const function cannot call the native ABI. Original
tests and dependents remain unchanged. The text size example must hit
both the K loader and dispatch loop. The original boot, session
publication, and revision take remain Rust. The font tests cover range,
measurement and signed em limits. Turn-level producer and page cost
tests still need the session owner.

The portable suite projects the same tests and implementations excluding
the codec cases that need Arena. A separate generated comparison checks
the Rust and K loaders and execution traces under both opcode tables. A second stream checks the length of collapsed text after each UTF-8 fragment.
The profile gate counts actual calls in each suite. Some group functions
are exercised only by their differential vectors.

`box_style.bin` replays 1,500 parent and child pairs through Rust's
public `BoxStyle`. Each pair gets declaration sequences over the box
properties: values of the property's own kind half the time, and
otherwise any value, including the wrong kind, a NaN, negative zero, a
width past the layout grid and a hairline. For each pair the record
holds both boxes' predicates and what the solver, paint, caption and
tree passes report of the pair. It also replays 1,500 inspected boxes:
the border-grid gap, metadata display and predicates. K applies the
same words to its rows, builds the facts and runs its own passes.

The crate's tests read `BoxStyle::style` as a `ComputedStyle`. The
adapter rebuilds it from K's row after each change, and no Rust logic
reads it. A field that no pass or predicate reads, such as grow or
overflow, is checked only by that conversion, the table test over every
property and value kind, and the crate's tests. No suite calls
`sized_image`. The replay and the hand tests are its only evidence.
