# Game core saves audit response

Both independent reviews confirmed the [seven assigned rows](coverage.csv).
Rung 3 covers all 3,250 Rust lines by file, with 2,007 lines in three
partial source files and 1,243 in four replayed test files. No file has
a highest rung of 0, 1, 2 or 4. All 20 assigned Rust tests ran unchanged.

The [response](AUDIT-RESPONSE.md) maps each finding to its regression.
K now resolves migration resource slots and orders migrated entries
stably through Data. Tests detect the three missed writer and restore
mutations and a Rust adapter that discards K's successful header.
The release adapter compiles. The replay validates row widths before
using Python 3.9's zip. Four dynamic byte comparisons now use an
explicit loop. The check compares a new receipt with the committed one.

## Results on Update 5

The [receipt](evidence.json) names compiler 91ed8193, Rust 1.100.1
and Exact3 fa6a2bcc. The comparison ran on Linux x86-64.

| Check | Result |
| --- | --- |
| Native64 and wasm32 Lean | 1,419 of 2,415 approved, 996 residual per target |
| Combined 200-source Core library | 6,813 of 12,412 Lean sites approved on both targets |
| Stock Rust | 17 fixture tests and seven matching tables |
| Generated comparisons | 2,655,998 trials for each of six entries and 1,000,000 complete rewrites |
| Three-arm replay | 218 main and 26 diagnostic tests passed |
| Wasm | 2,090 comparisons passed |
| Integrated Core and Drift | Core 887 passed, 19 ignored. Drift 16 passed |
| Additional save-check tests | 45 passed across eleven files |
| Stock and integrated traces | 122 registration and adoption rows, six candidate traces, 25 diagnostics and 21 large-frame rows matched |
| Adapter controls | 41 of 41 bypasses refused. Changes to each of three header fields reached all eight valid rows among 70 inputs |
| Mutation tests | All 31 named faults refused. Two [440-edit sweeps](mutation-audit.tsv) agreed on 434 refusals and [six equivalent edits](mutation-survivors.tsv), with zero timeouts |

The unedited default check passed from an archive of df76d39244 with
fresh build and compiler caches. Its receipt matched the committed file
byte for byte. All 51,205 archived file hashes matched afterward.
The group ledger passed. Each assigned path occurs once across Exact3.

The standalone build with both Rust source variables unset reproduced
the joined K, bindings, native archive and Wasm byte for byte. The
[identity benchmark](bench-update5.csv) measured medians of 26.06 ms
for Rust, 9.64 ms for K and 26.63 ms for the Rust control across batches
of 500,000 calls. Peak process RSS was 11,520 KiB. Concurrent builds
and the small fixed header limit the scope of this measurement.

## Remaining work

- **Save.** Registered games need K resource codecs, capability owners
  and a live World provider. Rust constructs the simulation, settles
  queued values and rebuilds derived state. Affected regions span
  432 of 956 lines. The segmented Rust reader handles another 140 lines
  for saves over u32::MAX bytes after K reads the header. Moving those
  reads and supporting large writes need separate section loans with
  a 64-bit cursor. The current writer requires each buffer to fit one
  K slice.
- **Migration.** Rust retains registration storage, typed transforms
  and defaults, recursive shape traversal, conversion and column hooks.
  Registered games must supply their K implementations. Affected
  regions span 409 of 914 lines.
- **Adoption.** Rust provides typed description encoding and interns
  emitted labels. The generated runtime binding cannot supply the
  original const as_str method. Rust reports E0015. These regions
  span 12 of 137 lines. All region sizes include some work K performs.
- **Host checks.** I checked the Python 3.9 grammar and malformed rows
  on Linux. I had no macOS arm64 or Python 3.9 runtime. The optional
  Guide test requires ALSA development metadata. The host reports
  `Package 'alsa', required by 'virtual:world', not found`. Drift is
  the complete dependent.

[Research](research.md) records the failed tests and probes, including
the earlier large-frame refusal and a receipt reader that raised
`KeyError: 'profile'` on a Cargo warning. The reader now inspects
release artifact records. See [the lead requests](NOTES.md) for the
remaining game-provider interfaces.
