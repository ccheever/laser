# game/derive audit response

The independent audit of 9103dc16d5 reproduced two wrong macro
results and a clean-check failure. Both macro results were reproduced
locally with the new [consumer cases](oracle/adapter/boundaries.py)
before changing the overlay. The five source rows remain partial.
The two original test files remain replayed. All seven rows are at
rung 3 pending independent review.

## F1. Clean checkout

Refreshed [records.lsrk](vendor/records.lsrk) from game/data/shared.
Both byte comparisons remain in place. The other four game/data inputs
matched, and regenerating the derived K modules produced no changes.
The base check matched the newest text.lsrk in snapshot 007. The
default check takes the build tools and pinned trees from the environment.
The Rust-free replay uses committed K and observations.

## F2. The first path

The default join already included the ownership cases through
`meta.small()`. Its old binding fixture began with saved columns, so
skipping path zero never changed a duplicate-track result. The check
now requires the names from every `own_*.lsrk` in the completed test
report. [test_first_track](oracle/own_bindings.lsrk) starts with a
track at zero, then compares distinct and equal spellings and a look
followed by a track. The default seed changes the earlier-row loop to
start at one and requires a test failure. A separate seeded replay reported 45 passes, one failure in
test_first_track on all three arms, and zero entry errors.

## F3. Shadowed handles

[The reported consumer](oracle/adapter/custom.rs) returned Picture(7)
with the stock macro and Picture(9854720244099822870) with the old
overlay. Both now return Picture(7). K chooses a candidate and computes
its built-in value. The [generated constant](oracle/adapter/assets.rs)
uses a local wrapper specialized on the concrete built-in type. Rust
selects its inherent constant only for that type. The fallback calls
the declared type's named constructor. An invalid built-in rectangle
path cannot reject a custom Rectangle.

[The second consumer](oracle/adapter/shadows.rs) covers all five
unqualified shadows with a different struct layout, an alias, and
qualified built-ins. The comparison includes repeated separators and
non-ASCII text. Return perturbations independently challenge kind
selection, asset metadata and the streamed handle.

## F4. Overflow in the proc macro

Previously the overlay unconditionally passed true, panicking with
`tag overflow` even when Rust wrapped. The [rustc wrapper](oracle/adapter/mode.py)
reads the proc macro's codegen arguments. Explicit overflow settings
override debug assertions. With no override, rustc's default applies.
Both the Cargo workspace wrapper and direct macro compilations supply
the setting to gdr_slot. A checked refusal reports
`attempt to add with overflow`.

The [field case](oracle/adapter/tag.rs) now prints `[1, 2]` unchecked.
The [variant case](oracle/adapter/tag_enum.rs) prints `[6, 0, 0, 0]`
unchecked, exercising the eager successor even with an explicit next tag.
Both cases compare the checked panic text as well, with debug assertions
independently on and off. The 16 direct slot comparisons also check
that failure leaves the destination unpublished.

## Other audit observations

* **Deadline.** Removed source rewriting and the synthetic second
  reducer. The original max-to-min test selects the other ordering
  in the same K loop. The default check separately reverses the actual
  maximum comparison and requires a K failure. A runtime control also
  detects ignoring the K deadline.
* **Slice length.** [The transport](oracle/adapter/pieces.rs) splits
  text before the ABI call. Package chunks end on scalar boundaries.
  K carries decimal state, full hashes, the prefix at the last separator
  and the suffix hash. A large aggregate component spelling pool uses
  ordinal keys after exact chunk comparisons in K. Fixed vocabulary
  probes preserve a mismatching length for overlong tokens. The stress
  tests force six-byte chunks over a million paths, package names and
  digests each. No four-GiB source was allocated. Row counts and the
  separate structural codec still use the documented u32 ABI.
* **Scale.** [The list probe](oracle/adapter/large.rs) times actual
  parsing and expansion for 3,072 paths with 2,048 unique looks. It
  compares the entire emitted string with stock Rust. Timings are under
  `rung3.counts.components` in [evidence.json](evidence.json).
  The 1,291,866-byte expansions matched. This sample took 61,736 µs
  for stock and 64,041 µs for the overlay. Duplicate search is quadratic.
* **Sweep evidence.** Replaced historical tables and stale offsets
  with [canonical](oracle/mutations.tsv) and [shared](oracle/shared-mutations.tsv)
  samples. Each command runs the focused fixed-vector stage first, with
  two workers and at most 40 faults per file. Added distinct-look,
  truncated-float and invalid-sequence-count cases for surviving edits.
  Of 466 sampled faults, 462 were refused and four were
  [equivalent](mutation-survivors.tsv). None timed out. The default
  and replay checks recompute [both manifest keys](oracle/sweep_key.py),
  compare line text and TSV digests, and require a reason for each survivor.
  The separate twelve named mutations require actual failing tests.
* **Ownership.** [coverage.csv](coverage.csv) names the Rust parts.
  In particular, syn and quote handle syntax, rustc handles resolution
  and compile-time includes, and arbitrary field traits and registration
  callbacks stay with their defining Rust crates. The structural K codec
  remains a separate differential comparison. The adapter control
  enumerates the seven macro and three runtime entries and challenges
  their use of K after the call.

## Verification

An unedited local sparse clone of 4c3b824922 passed `./check.sh` in
247 seconds on macOS arm64. Only the two evidence files changed.
`env -u RUST_TREE ./check.sh replay` passed separately. Compiler
3214567e approved 951 of 1,990 sites in the standalone library.
The 1,039 residual sites retain runtime checks. The importing consumer
had 1,268 approvals out of 2,467 on both native and Wasm.

* 46 main and 59 shared tests passed on native O3, ASan/UBSan,
  Pilot and Wasm. The importer matched 33 layouts for 30 names.
* Rust comparisons covered 1,000,906 codec cases and identity migrations,
  one million inputs per string operation and asset constructor, 7,814
  missing-separator refusals, and the original fixed observations.
* Cargo passed six derive and 60 asset tests, with one and two ignored
  doctests respectively. The three core checks passed 5, 4 and 5 cases.
  The ordinary and forced-split macro consumers each reproduced 817
  record observations and 11 declarations. Both omission probes and
  all ten substitution controls worked, with 26 expansion challenges.
* `npm run check` passed all four repository checks. The Rust build
  emitted warnings for the three adapter-specific cfg names.

See [main evidence](evidence.json) and [shared evidence](oracle/shared-evidence.json).
