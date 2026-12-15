# Fetch port observations

## What runs

The native adapter replaces the seven source modules in a scratch copy.
It retains each original test file and the inline test module verbatim.
It calls two K static libraries at run time. The selection library uses
a word arena and byte arena lent as slices. The diagnostic library uses
owned Arena values. No HTTP request leaves the harness. The fixture
seals are test values.

The selection is a stack machine. Path prefixes share a trie. A repeated
key clears its entire mapped subtree. List frames record their old
cursor, skipped rows, prefix and shift state. While validating each list
K records positional sharing for the places query. Only a remap needs
a further identity walk. K returns held handles so Rust can clone the
right allocation. A change to the original traversal that examines
all the rows again still fails the upstream comparison law.

Space refusal discards unpublished state. The adapter can enlarge the
loan and retry. The seven reader counters now include aborted attempts.
The normal list preflight uses space proportional to input size, even
if the projected list is small. A non-list call starts with 8,192
words and 8,192 bytes beyond its inputs. Values, frames and alignment
make those sizes poor estimates for arbitrary schemas. Repeated selected
members can leave inaccessible values in the loan until return. The
original hostile suite checks the observed peak on a 256 KiB stack.

## Borrowed dependencies and limits

* Base 003 supplies UTF-8, radix, number and JSON helpers. The core-http
  K reader emits bounded string runs and controls consumption. The
  base_quad forwarding function maps its older helper name to base_hex4.
  The lexical grammar belongs to the fetch crate. Its conversion uses
  base_power10 and the same bounded decimal prefix strategy as the
  JSON parser. K num writes JavaScript numbers.
* The local fields.lsrk implements the needed subset of plan collection
  pointer parsing. The envelope generator in plan does not expose a
  callable parser. Types and field spans are a private transport in
  types.lsrk. Frozen plan and core declarations are vendored unchanged.
  Rust supplies validated shapes, list bounds and names, converts
  exported data to Value, and provides callback and reference identity
  plumbing. The adapter still asks Shape::from_plan for argument errors.
  It packs a request's variables record and reifies final landing records.
  core-data's failure constructor writes a different serialized format.
  Rust's Failure::new and page_limit are still the external ABI boundary.
* js/value supplies native JSON projection and GraphQL diagnostics.
  Freestanding Wasm lacks LaserArena. A one-element reproducer fails
  with clang's "use of undeclared identifier 'LaserArena'". The main
  library builds on Wasm and the replay module runs under Node. No
  claim for the separate diagnostic library on Wasm.
* link.lsrk and url.lsrk implement a local HTTP(S) URL subset. Grants
  provides IPv4, IPv6 and label encoding. Domain scratch for international
  names is limited to 2,048 bytes. This lacks full IDNA mapping and
  normalization, unusual URL preprocessing and all non-HTTP schemes
  except the FTP comparison case. Never treat this subset as a general
  URL validator. Large URL outputs rely on caller-supplied capacity.
* Private policy tests use a test-only Rust probe to select K modes for
  conversion, spelling, ignored numbers and repeated GraphQL scans.
  This covers the test policies at this pin. Arbitrary future traits
  would require a new adapter. The test-only identity hook examines the
  returned Rust references. Held values in the wire are a tree, so two
  separately packed paths to one allocation can lose alias information.

## Evidence and misses

The Rust control runs the original crate. The URL oracle also links
that crate directly. A second Cargo workspace adds observers to test
callers, preserving original implementation bodies. The private page
observer also reads rows before a refused token. Thus those row values
are supplementary to the public failure. Request vectors include
header order, JSON, GraphQL, test seals, line breaks and refusal text.
A fixed LCG seeded at 41 augments the upstream examples.

There are 464 selection frames, 415 distinct packed frames and 352
distinct compact cases under laser test. The larger cases run in native
and Wasm and through the original suites. Pilot's five-million-step
ceiling rules out the million-number array and other giant inputs.
The three-arm filter is conservative. Duplicate rows and large bodies
do not each have a separate Pilot execution. The comparator checks raw
float bits, value order, spellings, reader counters, credit and failures.
Listed calls have no public Counts, so the upstream traversal law and
the landing values carry that evidence. The test harness regenerates
the large binary cases from the pin. The committed index binds their
inputs and outputs with hashes.

The mutation harness clones each changed K function and only the
callers that reach it, with a suffix per seed. The other functions are
shared. Each clone gets the original Rust answer. Only explicit false
results on all three arms qualify. A compile error, timeout, trap or
unrelated failed test earns nothing. A digit mutation initially survived
the 01 example. The 1. case tests that particular branch. The first
batch included a second fetch_u32 definition and failed compilation.
The generator now splits functions at the next top-level declaration.
Mutation coverage remains sampled, especially for URLs, rare decimal
rounding, nested constraints, invalid plans and memory pressure.

Early adapter failures included the following output.

```text
test result: FAILED. 15 passed; 15 failed
100 rows project
left: (None, None)
test result: FAILED. 27 passed; 3 failed
left: Some("it failed")
right: Some("read: offline")
```

A closing envelope had overwritten its selected child. Restricting
publication to the target fixed this. K now produces request refusals
and page error records. An early Wasm comparison found eleven
differences. Resetting GraphQL pass state and observing pre-refusal
rows and page status independently fixed them. The initial paired
workspace run hit E0463 in an origin doctest while a second workspace
used the same Cargo target. Integration now has a separate target.

Two additional dependent experiments remain unsuccessful at this pin.

* exact-core-plan ran 457 successful cases and failed its census.
  The pinned reference gives the same failure. Both generated ledgers
  are byte-identical with 83 apps versus the checked-in 80.
* exact-core-link fails to build the style, calls, branch and panel
  example fixtures. Running only tests hits the same error in unread.
  Neither experiment is part of the passing engine-origin gate.

```text
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/tests/fixtures/products/unread.expr:1:1
```

## Timing and memory

Both trials use eight alternating pairs and compare every result.
Allocation is cumulative bytes from the Rust allocator, including the
lender's output Vec. It excludes stack space and does not measure RSS.
The original ASCII baseline in oracle/bench.csv used 24,500 operations
per arm. Rust took 12.77–13.38 ms and allocated 1,045,000 bytes. K took
3.73–3.81 ms and allocated 713,500 bytes. This predates wider escaping.

The current workload in oracle/bench-wide.csv adds numeric addresses,
IPv6, escaped text and international names for 30,500 operations.
Median elapsed time was 20.82 ms in Rust and 6.97 ms in K. The larger
K output reservation increased cumulative allocation to 2,921,000 bytes
versus 1,493,000 in Rust. This is a memory regression. The workload
exercises a restricted URL subset on a shared machine and says little
about projection or overall runtime speed.

## Authoring

Joining in a fixed order is necessary for helpers with record arguments.
The current record importer supports scalar declarations only. The reader
needs mutable records and boolean fields. Repeating edit before each
slice avoids inferring a read-only parameter. A nonzero-start for loop
following edits to its lower bound failed the Lean cutpoint check. A
fresh while cursor passed. The compiler can also accept a duplicate
name until C emission, so joined helper names need particular care.

## Reproduction notes

The gate has 503 main three-arm tests. These cover 352 compact frames,
61 URL normalizations, 35 requests, 54 continuation checks and one
private capacity and retry test. The diagnostic suite includes five
page errors, eight failure callbacks and two vendored js/value checks.
The seed suite checks 36 main and four diagnostic changes. Counts for
each integrated test executable are in evidence.json.

Coverage line counts follow BRIEF.md exactly. Its convention includes
the empty line after a terminal newline, so each of the twelve files
has one more line there than in wc -l. All five standalone test files
in the integrated copy compare byte-for-byte equal to the pin.
