# Selection ownership and verification

The update 6 and 7 record and function facilities did not expose an
unported production type in the two outstanding test files. Those
files are unmodified Rust clients. The shared link record is already
imported. The remaining visitor accepts an arbitrary caller predicate
with captures. K owns the traversal and early termination. A closed
set of named predicates would exclude callers supported by Rust.

## Runtime changes in selection.rs

* A K entry now combines a descendant walk and publication of its
  ordered node IDs. The public Rust result has type BTreeSet. Three
  internal consumers take the published vector directly. The walk's
  stack becomes the output after its last use.
* K combines symbol membership across byte windows, suppresses
  duplicates and publishes catalogue order. The binding takes a u32
  length. The adapter advances by 1 MiB less 30 bytes so a symbol up
  to 31 bytes is wholly visible on one side of a split. Neither input
  nor page boundary requires UTF-8 decoding. For the separate native
  kind equality query, a prefix of u32::MAX bytes is already longer
  than every known name.
* The promotion dictionary runs in K on every request. OnceLock owns
  the stable backing addresses required by the Rust static references.
  K must supply the text on every invocation, including repeated
  labels, constructors, arguments and openers. All bytes are checked.
  No lookup of an old value can skip the K computation.

## Differential and fault checks

The original plan generator now compares successive windows at small
widths as well as a single contiguous query. The adapter test puts
the longest spelling across three actual 1 MiB page boundaries and
splits a UTF-8 scalar at a later boundary. This exercises chunking
without constructing a multi-gigabyte string.

The numeric generator builds scale bindings with all 64 input bits
intact. It samples arbitrary bit patterns, values around the f32
rounding boundaries of one, both zero signs, infinities, subnormals
and NaNs. The result is a Boolean. No assigned public API returns a
float or uses platform min or max. No checked arithmetic mode is
selected from debug assertions.

The wire generator starts with the pinned Plan encoder and admitted
collection fixtures. It varies resource names, string length, control
bytes, malformed UTF-8, truncation, suffixes, account wrappers and
every tag byte. It compares lists, flags, both registry strings, origin
selection and all exposed errors against unmodified Rust. Failure
reports include the input and turn. The receipt counts completed
iterations, page calls and accepted inputs per query.

The adapter audit first compares the full record stream and traces
the actual FFI calls. It suppresses one forwarding path per process.
It also perturbs an initialized answer after a successful call and
requires a different JSON record. An additional process per entry
replaces that publication with the corresponding unmodified Rust
record. A check that observes only that K was called cannot distinguish
these processes. The witnesses name the first affected row and hash
both answers. This is a substitution at the observable result. Private
K helpers need no invented Rust counterpart. One instrumented build
selects each entry independently at runtime. Production bindings are
unchanged.

The independent handoff sweep builds only the two new entries, their
transitive providers and focused assertions. Each trial stops at the
first bad Wasm result. Compiler refusals are separate. The sole
equivalence is documented in mutation-survivors.tsv. The unchanged
selection sweep key covers the original joined K, dependencies, tests,
recorded vectors, generated comparison program and toolchain. Both
the native comparison control and new handoff tests run even when
the mutation records are reused. A stale key rejects reuse.
