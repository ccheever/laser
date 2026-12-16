# Game Core saves

All [seven assigned rows](coverage.csv) reach rung 3. No row advanced to
complete. Three source files remain partial (2,007 lines). Four test files
are replayed (1,243 lines). No file has a highest rung of 0, 1, 2 or 4.
The independent reviews and fixes are in the [audit response](AUDIT-RESPONSE.md).

## Admission and recovery

I reproduced the audit's Rust admission loop in scratch. It kept the
K call and the slots. All four new [class checks](oracle/adapter/results.py)
rejected it. The [stock fixture](oracle/decisions.rs) also checks
the independent effects of changing the parser, inspection, writer,
rate, input validation, digest and restore results. Scratch growth
now stays within the 32-bit slice limit when the actual request fits.

## Shared providers in all three source files

- [Capability state and boundary](hooks.lsrk) use six closed bodies.
  K preserves registration slots while saving by name, omits empty
  writes, checks bounded reads before checkpoint restore and observes
  the post-rebuild tick in a fresh frozen-store probe. The game still
  owns its private objects, effects and callbacks.
- [Column runs](columns.lsrk) stage initialized scalar bytes, install
  journaled values, pin a capture and release old references after
  restore. A 515-value scene with a hole crosses from 64 to 512 rows
  per page. Store checks live generations and installs native values.
- [Data graphs](graphs.lsrk) keep the saved and current types separate.
  K supplies flat record plans and replays fixed-width resource events.
  [Conversion](transforms.lsrk) applies reorder and retirement after
  registered steps on integer and boolean records of up to eight fields.
  Rust handles defaults, game steps and compound shapes.
- [Adoption diagnostics](fragments.lsrk) retain the sentence, typed
  receipt and site until projection. Rust supplies the development
  text of content errors. Nested receipts and wide offsets still take
  the Rust path.
- [Registration](active.lsrk) checks the active game's tick rate, page
  size, list count, IDs and member counts before emitting a matching
  closed argument shape. Save writes those bytes. Load and migration
  consume the expected shape. Historical shapes and steps remain
  separate. The migration probe checks that skipping this call fails
  and changing its answer refuses only the reported load.
- [Scalar encoding and decoding](scalar.lsrk) now use the registered
  game type for unit, bool, u32, u64, f32 and f64. Typed doors forward
  exact spans, diagnostic labels and float bits. A custom type that
  advertises the same shape retains its own game decoder.
- [Pending events](directories.lsrk) use separate queue and held
  directories. K copies each live prefix into a detached candidate and
  resolves the payload spans within the originating batch. Events
  handles save framing. No directory token goes on the wire.
- [Membership rebuild](active.lsrk) borrows the detached world's
  Links pass. K selects the parented entities. Rust installs only the
  committed InHierarchy cells and aborts on refusal. Tree's private
  frames still supply pose and matrix callbacks.
- [Earlier staging](staging.lsrk) separates current and setup words,
  stages queued arguments and owns ordinary resource byte claims,
  including live empty values.

All three source rows remain partial. [Research](research.md) records the
test history, the earlier normalized-pause fix, the performance baseline
and provider limits. [Notes for the lead](NOTES.md) specify the missing
interfaces.

## Results

The [receipt](evidence.json) uses compiler 3214567e and Exact3 fa6a2bcc
on Linux x86-64. All 20 assigned Rust tests ran unchanged.

| Check | Result |
| --- | --- |
| Native64 and wasm32 Lean | 2,741 of 4,984 approved, 2,243 residual per target |
| Combined 279-source Core library | 8,888 of 16,152 approved, 7,264 residual per target |
| Standalone shared imports | 21 tests passed under native optimization, sanitizers, Pilot and Wasm |
| Stock Rust | 17 fixture tests and seven matching tables |
| Generated comparisons | 37,935,988 across 28 entries, including 1,000,000 for each new entry |
| Three-arm replay | 247 main and 26 diagnostic tests passed |
| Wasm | 2,090 comparisons passed in addition to the 21 import tests |
| Integrated Core and Drift | Core ran 887 stock tests and one adapter boundary test successfully, 19 ignored. Drift passed all 16 |
| Additional save-check tests | 45 passed across eleven files |
| Stock and integrated traces | 122 registration and adoption rows, six candidate traces, 25 diagnostics, 21 large-frame rows, three earlier shared-provider frames and six registration and rebuild observations matched. The two-resource control and all 515 values across page sizes matched |
| Adapter controls | 59 of 59 bypasses refused. 58 returned results or output buffers changed observably. The remaining entry has three header controls, each reaching all eight valid rows among 70 inputs. Three extra class variants and four migration-specific controls also passed |
| Named mutations | All 52 rejected |
| Five changed K files on 3214567e | [200 edits](mutation-detached.tsv), 190 refused and ten explained |
| Earlier providers on 3214567e | [96 edits](mutation-providers.tsv), 91 refused and five equivalent |
| Earlier staging on 3214567e | [40 edits](mutation-shared.tsv), 39 refused and one equivalent |
| Unchanged files on 335a4d45 | [120 edits](mutation-update6.tsv), 118 refused and two equivalent |
| Unchanged files on 91ed8193 | [440 edits](mutation-audit.tsv), 434 refused and six equivalent |

The [equivalence table](mutation-survivors.tsv) records the 24
survivors and the limits of each claim. No mutation timed out.
The [input manifest](mutation-inputs.json) preserves the five samples
with their original pins. There was no change to K or the replay vectors
in this audit response. I tested the verifier on a separate archive with
individual edits to both Events files, plan.lsrk, a vector table, a K test,
the join script, the vendor source, one sample and the explanation table.
Each failed, as did a different compiler pin. The restored control passed.
A focused run exceeded the stock header mutation allocation bound,
with 137 allocations against 128. Stack-backed schema loans reduced
the peak to 127. All 10,000 mutations then passed unchanged.
A build with both Rust source variables unset reproduced the source, archive, bindings and Wasm byte for byte.

The refresh archived 8851c75a9b. All 68,739 file hashes matched afterward.
The default check used fresh build and compiler caches with an archive
of 7ca345af23. Its evidence.json matched the committed receipt byte for
byte. All 68,739 regular file hashes matched afterward. npm run check
also passed. Both group ledger modes agreed on ownership, status and rung for every assigned path.
These totals count newlines. The lead's inventory adds one terminal
line per file.

## Remaining work

- **Save.** Registered games need K resource codecs, capability owners
  and a live World provider. The remaining interfaces include typed
  pending state, open registration and ordered Tree frames. Rust constructs
  the simulation, settles wider or evolving queued values and runs other
  derived callbacks. Affected regions span 417 of 956 lines. The segmented Rust reader handles another 140 lines
  for saves over u32::MAX bytes after K reads the header. Moving those
  reads and supporting large writes need separate section loans with
  a 64-bit cursor. The current writer requires each buffer to fit one
  K slice.
- **Migration.** Rust retains registration storage, typed transforms
  and defaults, compound shape traversal and conversion, and column hooks.
  Registered games must supply their K implementations. Affected
  regions span 409 of 914 lines.
- **Adoption.** The generated runtime binding cannot supply the
  original const as_str method. Rust reports E0015. The affected
  method spans seven of 137 lines. Content development text and
  nested arguments, and offsets beyond u32, still need their host owner. All region sizes include some work K performs.
- **Host checks.** I checked the Python 3.9 grammar and malformed rows
  on Linux. I had no macOS arm64 or Python 3.9 runtime. The optional
  Guide test requires ALSA development metadata. The host reports
  `Package 'alsa', required by 'virtual:world', not found`. Drift is
  the complete dependent.

[The lead requests](NOTES.md) describe the remaining provider needs.
The lane blocker report contains the source ranges and minimal
reproductions, including the successful named-function control.
