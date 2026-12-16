# Exact Studio

The board follows Exact3 LLP 1172.020 E2. See coverage.csv for the evidence reached so far.

| Rust public item | K counterpart | State and lifetime |
|---|---|---|
| api (exact_studio_api) | vendor/studio/api, st_op and st_said schema | Clients lend typed operations and receive owned results. |
| Copy | Studio copy slot, studio_worker | Host holds the opaque trait object until K asks for Close or studio_publication transfers it to the live slot. |
| Hosts | studio_call carrier and launch requests | Caller supplies opaque launcher callbacks. K chooses when to invoke each one. |
| Board | studio_new and private board storage | One board owns declaration order, scenarios, previews, bounds, revision, failures, generations, launch ids and pending workers. |
| Board::new | studio_new | Request a revision before publishing an empty board or returning the failure with its fix. App and scratch paths are opaque host handles. |
| Studio for Board, Studio::call | studio_call | One operation at a time. K chooses declaration, selection, input, edit, tick, read and deselection effects and publishes ordered results. |
| Drop for Board, Drop::drop | studio_call shutdown | Close live slots, drain refreshes, then remove scratch. A worker owns its copy until it closes or transfers it. |

K directs replay, matching work in release order against the first answering
fixture, and preview reads. The host executes requests for files, Contract
edits, launcher and copy calls, threads and channel operations. Stale work
releases its credit even when K discards its result. The current revision
and the entry generation both matter for publication. Storage is private
to the board and each worker. A trap invalidates the unpublished operation.

## Call protocol

A host keeps the two mutable loans private. It starts a fresh board with
studio_size(0) words and studio_new. Word zero of either block names the
outstanding request. A terminal result accepts the next operation. The
remaining inputs are completions of the last request. The host may neither
invent a completion nor replay it. There is one producer per worker. A
transport trap loses the unpublished call and its exact charge. Stop and
release the backing resources on that path.

The board reserves permanent slot indices in declaration order. Within a
slot it alone writes the generation, active refresh, liveness, preview
presence, refusal identity and edit disposition. The physical loan grows
only on request 107, preserving its prefix. A worker receives a copy of
the scenario and the immutable slot index. It owns any launched copy
until it requests Close or transfers the copy to the board. Caller-owned
inputs and the names in carriers are UTF-8 Rust strings. The private
revision parser accepts only the sixteen lowercase hex digits that the
session digest can produce. A different cache key remains visible and stale.

| Board reply | Action performed by the carrier |
|---|---|
| 0–3 | Publish Board, Edited, Ticked or shutdown completion |
| 10 | Project the indexed card using the mask K returned |
| 11–14 | Lend names, query launcher, install one scenario or lend the named target |
| 15–19 | Close, launch, interact, append a live name or install preview and copy |
| 20–24 | Enter Contract, send a token, accept or refuse publication, read the resulting revision |
| 25–29 | Close a refusal, preview, close on read failure, publish, append the applied value |
| 30–34 | Poll, spawn, drain, wait or drain after waiting |
| 35–39 | Store preview or failure, close, wait during shutdown or remove the scratch tree |
| 40–42 | Apply the stale test fault, discard stale work or append the finished name |
| 101–106 | Return Unknown, Declared, NoHost, LiveBound, the worker refusal or Edit |
| 107 | Grow to the requested word count and retry before a visible effect |
| 108 | Refuse an unrepresentable batch before publishing a slot |

Worker modes cover launch, refresh, input and borrowed preview. The
worker requests launch, Open, Requests, a fixture comparison, a response
or network failure, input, About, Url and individual observations. It
asks explicitly for close and for publication of observations. A failed
input preserves the live copy. A failed replay closes the acquired copy.
A refused edit can leave hosts changed if the external transaction itself
fails. The board publishes a new revision only after the final read.

## Limits and refusal order

The board uses 18 header words and eight per declaration. The u32
slice limit allows 536,870,909 rows. The size query returns zero for
a larger count. K checks the remaining row budget before addition.
It asks for growth before checking names. For representable inputs,
declaration visits scenarios in order, rejects a duplicate before
checking the launcher and publishes the batch only after all checks.
Lookup precedes admission. A selected copy remains usable at the bound.
A host diagnostic or rejected verdict takes precedence over the check
for the expected reply kind.

For a name or fixture field larger than a u32 loan, studio_compare_window
compares lengths and requests matching ranges of at most 16 MiB. K keeps
the running hash across design and contract ranges. A cache label other
than 16 bytes cannot equal the digest. The public object retains the
original label. When a diagnostic and its overhead exceed a loan,
studio_text emits a small template and studio_piece selects the next
literal or borrowed field. Control bytes in the data stay literal.

The Session Host parser still takes app.json as one u32 slice. An
oversized manifest gets a size error. The probes use u64 lengths above
2^32 and allocate a pair of 16 MiB plus one byte fields. They do not
allocate a multi-gigabyte host object or a maximum-size board.
The Rust
source has no explicit public panic for a valid Board operation.
Its selected and live assertions depend on internal ownership.
Panicking callbacks, allocation failure and forged completions are
outside this protocol.

## External boundary

Rust supplies storage for K's numbered slots and borrows. It holds the
foreign API values including immutable descriptors, Made, the original
revision string, errors, capability values, boxed Host and Arc callbacks.
K selects standalone Verdict labels from the vendored model table.
Rust Debug renders foreign Record and Answered values, including
their nested fields. Rust allocates the public return objects, executes the requested filesystem, channel, thread and timer
operations and supplies the external Contract transaction. The native
ABI binds each operation at run time. No original Studio implementation
is linked into the replacement library. The root Rust workspace is a
reference. Only a scratch copy gets an adapter.

## Supplemental development server comparison

The [server package](server/coverage.csv) maintains the sole coverage
row for studio/server/src/main.rs. Its implementation is independent.
The comparison here adds no Rust lines or rungs to this port.
The original dependent still runs unchanged against the K board.
A separate copy of the binary substitutes these private functions.
K borrows each UTF-8 input for one call and the caller owns the output.

| Rust function | K counterpart |
|---|---|
| parse_content_length | studio_length, studio_http_status, studio_http_error |
| strip_http_crlf | studio_line, studio_http_status, studio_http_error |
| trim_http_ows | studio_ows |
| is_header_token | studio_token |
| is_safe_segment | studio_segment |
| allowed_host, allowed_origin | studio_endpoint |
| reason | studio_reason |
| decode | studio_decode |

The original request reader limits a line to 8 KiB. Length parsing
validates the whole field before classifying 64-bit overflow or the
4 MiB body limit. The path decoder uses two caller buffers and matches
Rust's lossy UTF-8 replacement spans. Rust still handles CLI arguments,
I/O, deadlines, request and authentication logic, JSON, board routing,
the scheduler and serving site files. The binary has partial coverage.

## Reproduction

Supply LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the Rust toolchain from the port
environment. Point RUST_TREE at the pinned Exact3 source checkout.
Use the locked, prepopulated Cargo registry, Clang, a Wasm linker,
Python 3.9+, Node, Bun and a local Chrome or Chromium executable.
The web and server tests use loopback. The test wrapper redirects the
two scratch path prefixes and isolates the lease directory.
Its test modules are loaded directly from the reference copy.

* `./check.sh build` assembles the native library with Lean without
  loading any Rust sources. RUST_TREE can be unset.
* `./check.sh replay` checks committed cases with the native runner.
  The replay-server mode selects just the K server cases.
  For the carrier alone, run `python3 -EB oracle/loan_replay.py`.
  The [sweep records](oracle/kmutate-pins.tsv) give each command and pin.
* `./check.sh` refreshes evidence under `$CARGO_TARGET_DIR/studio`.
  Leave that directory private to one run. The checked-in evidence and
  timing files are snapshots. The runner compares committed
  vectors without updating any checked-in file. It checks vendor/base
  byte for byte against the latest published base snapshot. A detached
  replay copy without the siblings checks the recorded SHA-256 digests.
* `./check.sh bench` compares two already-live copies and a refused third
  selection. It verifies each response, alternates order after warmup and
  runs a second Rust control each round. Times include the boundary.

On a loaded host the browser can miss the session's 15-second deadline.
The optional launcher keeps the carrier's original arguments and uses
software rendering with fewer background processes. To reproduce the
browser environment used in the passing archive run, export STUDIO_HEADLESS
with the absolute path of the Chromium headless shell and run these
commands from Studio with a private target directory.

```sh
mkdir -p "$CARGO_TARGET_DIR"
export CHROME="$CARGO_TARGET_DIR/launch-headless"
clang oracle/launch-headless.c -o "$CHROME"
./check.sh
```

## Scope and test data

The eight implementation files contain 839 physical lines. The handwritten
Rust carrier is 1,021 lines including build.rs and the 97-line server adapter.
Other harness code comprises 1,142 Rust lines, 872 Python lines,
44 JavaScript lines, four shell lines, 28 C lines and 412 K lines of
helpers and private tests. These counts exclude
generated bindings, vector data and unchanged vendor files. The two
host interfaces use many different Rust variants. Their conversions make
the carrier larger than the original source. The replacement keeps the
entire original library out of the linked implementation.

The script oracle stores public answers and effects in oracle/answers.txt.
The original board tests produced oracle/board-cases.tsv. Tick and Read
are observations of a particular schedule. The remaining rows must match
both builds byte for byte. The two packed suites cases.lsrk and
integrated.lsrk retain distinct private K transitions from those
comparisons. The runner checks fresh integration traces in addition to
the saved ones. The canvas vectors exercise four predicates over the
actual static-web fixtures and observations. Those seven tests contain
no Studio calls. Their coverage is separate from integration of Board.

The typed client checks the committed answers against stock Rust,
the normal adapter and a copy that forces the windowed paths on small
values. The nine server helpers have 91 fixed probes and one million
generated inputs. The original five dependent tests exercise eight of
the nine. Their POST targets omit the path parameter needed for decode.

The runner challenges eleven board paths and nine server helpers.
For each, a stub must break comparison. In a second control the binding
executes K and alters its actual output before Rust consumes it.
The harness requires proof that the alteration ran and that it changed
the answer. A separate negative control then hides the altered result
behind the stock Rust transcript or the original private helper's reply.
The dependence test must detect that substitution. Only these test
executables contain both implementations. The operation counters count
returned calls to the constructor, board, worker and writer. Private
word replays check the protocol separately.

Use one writer per target directory. For Chrome, set CHROME to a local
executable or expose chrome-headless-shell on PATH. The runner also
looks for installed Playwright headless shells. A short target path
leaves room for the session's temporary Unix socket suffix.

## Evidence at this pin

The [full check](evidence.json) passed on macOS arm64 with compiler
3214567e. The library and board tests account for 1,723 lines at
rung 3. The independent canvas fixtures account for 423 at rung 2.
Both board builds passed 9 tests. The dependent server and the
separate helper replacement each passed 5. Canvas passed 7.

Each native, sanitizer, Pilot and WebAssembly run passed 318 saved
checks (253 suite and 65 archive). The three Laser runs each passed
65 fresh checks too. The [study](research.md) records the generated
cases, controls, browser failure in the baseline and the earlier
benchmark. See the [mutation records](oracle/kmutate-pins.tsv) for
the specific input sets. Linux was not run here.
