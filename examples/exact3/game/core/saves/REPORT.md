# Game Core saves

All [seven assigned rows](coverage.csv) reach rung 3. No row advanced to
complete. Three source files remain partial (2,007 lines). Four test files
are replayed (1,243 lines). No file has a highest rung of 0, 1, 2 or 4.
The two reviews and earlier fixes are in the [audit response](AUDIT-RESPONSE.md).

## Shared providers in save.rs

[Staging](staging.lsrk) uses the lead's argument and payload modules.
The [standalone consumer](oracle/imports.lsrk) imports the original
records and functions. The combined build includes each provider once.

- For fixed integer and boolean arguments up to eight bytes, K encodes current and setup
  separately, checks insertion order, extracts the pause flag and
  reads the initialized queue prefix into the detached load candidate.
- For ordinary fixed records and byte sequences, K stages the claim,
  distinguishes absence from a live empty value, and encodes presence
  and sequence length. Content retains the separate digest path.
- The [public API probe](oracle/closed.rs) includes both argument
  versions, equal-tick pause and resume, an absent resource, a live
  empty record, a byte vector and a computed resource. It compares all
  bytes before load, after load and after one tick. Changing a returned
  queued word alters exactly one bit in the last frame. All four new
  output changes produced the expected bit differences.

Rust still provides the registration, game codecs and live simulation.
[Research](research.md) records the limits, failed attempts, prior
performance baseline and compiler change during this round.

## Results

The [receipt](evidence.json) uses compiler 3214567e and Exact3 fa6a2bcc
on Linux x86-64. All 20 assigned Rust tests ran unchanged.

| Check | Result |
| --- | --- |
| Native64 and wasm32 Lean | 1,546 of 2,679 approved, 1,133 residual per target |
| Combined 230-source Core library | 7,252 of 13,036 approved, 5,784 residual per target |
| Standalone shared imports | Five tests passed under native optimization, sanitizers, Pilot and Wasm |
| Stock Rust | 17 fixture tests and seven matching tables |
| Generated comparisons | 24,935,988 across 15 entries, including 1,000,000 each for words, queue, value and unpack |
| Three-arm replay | 231 main and 26 diagnostic tests passed |
| Wasm | 2,090 comparisons passed in addition to the five import tests |
| Integrated Core and Drift | Core 887 passed, 19 ignored. Drift 16 passed |
| Additional save-check tests | 45 passed across eleven files |
| Stock and integrated traces | 122 registration and adoption rows, six candidate traces, 25 diagnostics, 21 large-frame rows and three shared-provider frames matched |
| Adapter controls | 46 of 46 bypasses refused. Nine successful-result edits detected. Changing each of three header fields reached all eight valid rows among 70 inputs |
| Named mutations | All 39 rejected |
| Changed K file on 3214567e | [40 edits](mutation-shared.tsv), 39 refused and one equivalent |
| Unchanged files on 335a4d45 | [120 edits](mutation-update6.tsv), 118 refused and two equivalent |
| Unchanged files on 91ed8193 | [440 edits](mutation-audit.tsv), 434 refused and six equivalent |

The [equivalence table](mutation-survivors.tsv) records why the nine
survivors do not affect a reachable result. No mutation timed out.
Only staging.lsrk was swept again. A build with both Rust source variables
unset reproduced the source, archive, bindings and Wasm byte for byte.

The default check ran from a clean archive of ef203cdaad with fresh
build and compiler caches. Its receipt was byte-identical to the
committed receipt. All 60,606 regular file hashes matched afterward.
Both group ledger modes agreed on the seven paths and their statuses.
The report counts newlines, while the lead's inventory adds one
terminal line per file.

The initial Core run failed the normalized pause case at
`input_current.rs:158`. The loader now passes the game's decoded,
canonical value to K for pause extraction and keeps the original
pending bytes intact. The test passed both alone in its eight-test
file and in the full rerun. [Research](research.md) records the
original mismatched hashes.

## Remaining work

- **Save.** Registered games need K resource codecs, capability owners
  and a live World provider. Rust constructs the simulation, settles
  wider or evolving queued values and rebuilds derived state. Affected regions span
  417 of 956 lines. The segmented Rust reader handles another 140 lines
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
