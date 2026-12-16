# Game Core saves

All [seven assigned rows](coverage.csv) reach rung 3. No row advanced to
complete. Three source files remain partial (2,007 lines). Four test files
are replayed (1,243 lines). No file has a highest rung of 0, 1, 2 or 4.
The two reviews and earlier fixes are in the [audit response](AUDIT-RESPONSE.md).

## Shared providers in save.rs and save/migration.rs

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

Both source rows remain partial. [Research](research.md) records the
test history, the earlier normalized-pause fix, the performance baseline
and provider limits. [Notes for the lead](NOTES.md) specify the missing
interfaces.

## Results

The [receipt](evidence.json) uses compiler 3214567e and Exact3 fa6a2bcc
on Linux x86-64. All 20 assigned Rust tests ran unchanged.

| Check | Result |
| --- | --- |
| Native64 and wasm32 Lean | 1,632 of 2,839 approved, 1,207 residual per target |
| Combined 246-source Core library | 7,447 of 13,401 approved, 5,954 residual per target |
| Standalone shared imports | Eleven tests passed under native optimization, sanitizers, Pilot and Wasm |
| Stock Rust | 17 fixture tests and seven matching tables |
| Generated comparisons | 29,935,988 across 20 entries, including 1,000,000 each for registration, membership, scalar encoding, scalar decoding and events |
| Three-arm replay | 237 main and 26 diagnostic tests passed |
| Wasm | 2,090 comparisons passed in addition to the eleven import tests |
| Integrated Core and Drift | Core 887 passed, 19 ignored. Drift 16 passed |
| Additional save-check tests | 45 passed across eleven files |
| Stock and integrated traces | 122 registration and adoption rows, six candidate traces, 25 diagnostics, 21 large-frame rows, three earlier shared-provider frames and six registration and rebuild observations matched |
| Adapter controls | 51 of 51 bypasses refused. Fourteen successful-result edits detected, plus two migration-specific controls. Changing each of three header fields reached all eight valid rows among 70 inputs |
| Named mutations | All 44 rejected |
| Three changed K files on 3214567e | [96 edits](mutation-providers.tsv), 91 refused and five equivalent |
| Earlier staging on 3214567e | [40 edits](mutation-shared.tsv), 39 refused and one equivalent |
| Unchanged files on 335a4d45 | [120 edits](mutation-update6.tsv), 118 refused and two equivalent |
| Unchanged files on 91ed8193 | [440 edits](mutation-audit.tsv), 434 refused and six equivalent |

The [equivalence table](mutation-survivors.tsv) records why the fourteen
survivors do not affect a reachable result. No mutation timed out.
Only active.lsrk, scalar.lsrk and directories.lsrk were swept again.
A build with both Rust source variables unset reproduced the source, archive, bindings and Wasm byte for byte.

The default check from a clean archive of eb74a39aed used fresh build
and compiler caches. The new receipt was byte-identical to the committed
one. All 63,237 regular file hashes matched afterward. Both group ledger
modes agreed on ownership, status and rung for every assigned path.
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
  and defaults, recursive shape traversal, conversion and column hooks.
  Registered games must supply their K implementations. Affected
  regions span 409 of 914 lines.
- **Adoption.** The generated runtime binding cannot supply the
  original const as_str method. Rust reports E0015. The affected
  method spans seven of 137 lines. All region sizes include some work K performs.
- **Host checks.** I checked the Python 3.9 grammar and malformed rows
  on Linux. I had no macOS arm64 or Python 3.9 runtime. The optional
  Guide test requires ALSA development metadata. The host reports
  `Package 'alsa', required by 'virtual:world', not found`. Drift is
  the complete dependent.

[The lead requests](NOTES.md) describe the remaining provider needs.
The lane blocker report contains the source ranges and minimal
reproductions, including the successful named-function control.
