# Theme importers

Run `./themes/check.sh` with the tools and inputs described in the
[Forma README](../README.md). The check replaces the Astryx, shadcn
and Tailwind import modules together. Each exposes the same public
Rust calls as the source crate. Tailwind's short form supplies the
default vocabulary to its longer form.

## Data and decisions

The exchange reader supplies the JSON tape, CSS declarations,
selector expansion and comments. A declaration has a variable, a
value and an ordered list of targets. A target carries an optional
theme and a dark bit. The theme importer assigns those targets. The
exchange engine computes the winning declaration on each side,
resolves references and reports a fate per declaration.

K owns the tables for each request. The adapter loans scratch and
decodes response records into the public types. Packet offsets and
lengths are little-endian u32. Zero denotes an absent offset. A short
buffer discards the partial result and the caller lends a larger
buffer. The underlying JSON, CSS and design stay borrowed throughout
the call. The only retained results are the public import, diagnostics
and the shared exchange cache of checker replies.

* Astryx reads the light, dark and local objects in the source's map
  order. K chooses the names, paired values, checks to request, text
  style components and report for each collision. A source chain
  carries each accepted value through subsequent folding and landing.
* shadcn checks the theme axis against the design's tuple limit,
  then classifies declarations. Its per-name table tracks the last
  declaration for reference lookup, whether winning values agree on
  kind, and the source order of mapped values. Typed values use the
  same sparse winners as colours. K selects both sides, requests
  substitutions, emits differing theme values and proposes derived
  radius sizes. A derived item has no source declaration to count.
* Tailwind indexes surviving keys by name and insertion slot.
  Overrides reuse a slot. Resets remove it, and redeclaration opens
  a fresh one. A wildcard reset consumes its queue in insertion order.
  Each queue exists only for a reset namespace present in the input.
  An exact reset leaves a tombstone in any enclosing queues. K then
  walks the reverse references from redefined inline keys, finds
  dark declarations and places all surviving theme declarations at
  the first theme block.
* For typed Tailwind keys K groups subkeys by token and base variable.
  The expansion stack has 17 frames for depths zero through sixteen.
  Results of references, including failures, are memoized by key and
  depth. Even a cached substitution consumes the import's byte budget.
  K stops storing a value after the first byte past 64 KiB while
  continuing to check the remaining substitutions for higher-priority
  errors. The aggregate budget is 16 MiB. A leading expression can
  request a separate numeric fold before K assembles the type value.

K pairs folding replies with the source groups. The exchange landing
and reconciliation code then processes the remaining proposals.
Astryx and shadcn add role offers, checking variation along design
axes, existing tokens and dial references. K balances the source,
mapped and reported counts before publishing an import.

## Checks

`oracle/prepare.py` builds a scratch copy for observing private
intermediate results. It extracts and instruments the original Rust
blocks. The generated rows include exact strings, diagnostic order,
requested inputs, groups, checker replies, carried sources and counts.
The K replay also checks buffer capacity and private limits.

The unmodified suites exercise the full public import flow. The
additional transcript in `oracle/cases.py` compares every call in
`import.rs` and `scale_css.rs` with the original library. It observes
each distinct input size once in the timing helpers. The original
suites run their unchanged adaptive timing loops. DTCG imports and
dial marks also occur in these two files. Their implementation rows
belong to the separate DTCG and export groups.

The generated comparison links both libraries in one process and
prints the first differing case, input and outputs. The four public
entries take Rust strings. Invalid UTF-8 cannot reach them. Control
characters, Unicode, incomplete documents, quoted text, comments,
resets, nested rules, and the length and depth boundaries occur in
the seeded inputs. The separate skip check returns early from one
compiled binding at a time, including the shared winner selection.

The independent audit can be run with `./themes/check.sh audit`.
It retains every theme function and the transitive lower-level
functions used by the group and its tests. The normal check uses
the full join for the three native arms, targeted changes, Lean,
WebAssembly and integrated suites.

## Source directories

The Astryx carry operation and the two CSS reviews now hand their
source groups to [shared/origins.lsrk](../shared/origins.lsrk).
K identifies the end of each group list before the adapter returns
immediate reports. While a checker callback runs, the backing bytes
stay live. The adapter supplies the two lists in separate slices.
K joins the typed list followed by the colour list into one directory
for the existing exchange settlement operation. It reads the resulting
decisions in order, emits retained token indices, and copies the first
three fields of each moved report before replacing token and reason.

The Rust example observes both landing and settlement over the same
input, varying the split between the lists and the number of tokens.
The included sources repeat a name, include a derived entry and use
an old token that must be overwritten. The replay lends a short
directory, action stream and lookup table in addition to the exact
answer and the one-byte-short output. The skip check also corrupts
the returned movement count after a real settlement call.

Each targeted fault is one Pilot test calling all affected replay
chunks up to the first disagreement. Some faults reach the long
reference chain only after earlier chunks agree. The normal replay
uses Pilot's default per-test fuel. The joined fault runners use
50,000,000 steps per test and reject any fuel exhaustion. All three
arms must still find a disagreement for every change.

## Sheet state and callback replies

Use the four additional modules in [EXPORTS.md](../EXPORTS.md)
for CSS sheet commands, shadcn literal fallback, draft callbacks
and theme axis construction. The adapter returns the classifier's
response for each block. K updates the count and first-theme ordinal,
chooses the command and retains its payload offsets. A missing colour
can cause one HSL retry. A failed bare-value reply ends that group.
The owning declaration for the radius pass is read from the K reply
table. A final axis always retains the import's ownership name.

A separate guard example includes a non-radius length before radius.
The former sample failed to detect an owner lookup returning index
zero because radius happened to be first. The integrated fault check
also changes a successful value through the returned pair offsets.
Changing the input copy alone had no effect.

The [source group evidence](oracle/origin-evidence.json) covers the
Astryx row at commit 1346aa0c7f, before the sheet and shadcn changes.
The full check writes a fresh themes/evidence.json for the current
group. The earlier results have no bearing on the new callbacks.

The injected errors `bare_success` and `axis_data` deliberately
misalign variable-length fields. Pilot can trap before the Boolean
wrapper reports a disagreement. The [standalone list](oracle/standalone.txt)
runs each literal single change through the entire test program, with
the same fuel and completion requirements. The check requires test
failures and rejects a failed build, timeout or fuel exhaustion.
