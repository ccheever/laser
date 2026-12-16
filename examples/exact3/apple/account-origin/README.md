# Apple account origin

Experimental port. See the [audit response](AUDIT-RESPONSE.md). The table defines the target interface. See
[coverage.csv](coverage.csv) for implemented scope. K names omit the
`ao_` prefix. The crate root groups these entries, with origin C
entries restricted to Apple. The ABI passes text as borrowed UTF-8 and
uses u32 offsets, u64 counts and explicit presence tags.

| Rust public item | K operation or boundary | State owner |
|---|---|---|
| wait_ns, AccountOrigin::wait_ns | delay, wait | Rust compares Instants and supplies duration components. K selects idle or elapsed and wraps to u64 nanoseconds |
| Request { id, method, url, headers, body }, Debug | issue, token, host debug | K numbers work, host carries owned payloads and redacts values |
| Answer::Response { status, headers, body }, Failed { kind, message } | response, token_result | K selects completion, host transfers buffers |
| TOKEN_WAIT, SheetDone, SendDone | timeout, gate, inbox, land | K controls cancellation and debt, host retains callbacks until consumed |
| Carrier::{authorize,send,cancel} | dispatch requests, gate | host performs sheet and HTTP operations under gate |
| encode_headers, decode_headers | encode, decode | K frames bytes and publishes validated spans in order |
| SESSION, SILENT, RECORD | session, silent, field | K launch policy and field order |
| read_record, write_record | record, grants, explain, write | K owns offsets, error order, splitting and grant selection. OAuth validates configuration |
| Launch { config, product, directories }, Launch::native, Measure | opening, launch, host measure and entropy | K selects product options. Host lends platform, plan and directory objects |
| Startup::{Active,Prewarming}, Prepared { envelope,backend,auth }, Launcher | start, install | K gates launch, host carries backend and one-shot closure |
| AccountOrigin::{new,begin,starting,prepared,refused,activate,active} | start, install, activate, open | one origin frame controls consumption of the launch |
| AccountOrigin::{protected_data_available,pump} | unlock, loaded, pump, resume, batch, follow | K orders startup, retry and door requests. Host executes workers and door calls |
| AccountOrigin::{mount,engine_for,engine,snapshot,phase,generation,partition,store} | follow, engine, door projections | K assigns nonzero mounts. Door owns engine data, store outlives door |
| AccountOrigin::{settled,outstanding,deadline,stale,cancelled}, Drop | settled, inbox, wait, retire, scan, cancel | K accounts debt and orders retirement. Host retains opaque tickets |
| AccountOrigin::{failure,begin_failure,refusal} | failure, door projections | origin retains launch error, door retains refusal |
| Answers { refused, reads }, prime | lease, read, wrote, lookup, erase | K controls key positions and recording. Host holds typed lease and answer values |
| Trying::{new,primed,inner,prime,trying}, TypedBackend, LeasedBackend | trying, scope, lease, read, wrote | K chooses serve, record or through, host executes synchronized backend calls |
| SERVICE, ExactAccountHost | service, host ABI | host retains Swift context through final wake and releases it once |
| exact_account_origin_{begin,pump,mount,view,refused,protected_data,deadline_ns,body_ceiling,free} | prepare, lossy and host ABI over origin operations | host owns pointers, file read, Keychain and callback lifetimes |
| exact_account_origin_{authorized,answered} | sheet, response, header_error, lossy | K classifies completions before host consumes each callback |
| AccountOrigin::view, exact_account_view_{open,free,error} | engine, view_text, message, view ABI | view borrows one mount and holds last error and returned text |
| exact_account_view_{live_clock,deadline,wake} | base, due, leeway, wake | K translates time, host lends clock |
| exact_account_view_{resize,run,take,take_haptics,identifiers,acknowledge,refuse} | verdict, after, view ABI | K judges results, engine owns revisions and callbacks |
| exact_account_view_{scrolled,press,text,field_edit_queued,scroll_quiet,scroll_interactive,take_renewed} | verdict, after, view ABI | engine takes input for displayed target. Last two are inert |

## Measurement plan

Measure the public wait function on mixed settled, missing, due and
future deadlines. Compare the same prebuilt Instant pairs in optimized
Rust and across the K ABI with a Rust repeat control. Alternate order,
record nanoseconds per batch, paired ratios and peak process RSS. Require
the entire paired 95% interval below 1 and integrated evidence before
considering adoption. Keep shipping Rust for all unresolved costs.

## Reproduce

Set RUST_TREE to the pinned Exact3 workspace, with LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN, LASER_CACHE_DIR and CARGO_TARGET_DIR
from the port environment. The full run requires a 64-bit host with room
for a 4 GiB test input, offline Cargo dependencies, kmutate and Node. Run `./check.sh` to compare the committed vectors,
`./check.sh replay` for K alone, or `./check.sh bench` for the wait workload.
The benchmark prints Rust, K and Rust repeat per line in nanoseconds for
512,000 calls. Lines marked codecs measure 1,024 combined round trips
of a two-header block and a sign-in record with three grants. It discards
three warmups. Run `./check.sh bench-release` for the workspace release
profile including thin LTO. Capture both streams and run
`python3 -B oracle/measure.py LOG` for the 21 pairs and intervals.

## Current boundary

Six source rows have differential evidence for part of their behavior.
The Rust reexport module and all four test files have no rung. The
lifecycle tests and their fixtures are `replayed`: 32 of the 34 cases
entered K in the unmodified integrated suite. The other two are law
controls that call no crate body. Rung 3 needs a Cargo dependent, and
there is none at the pin. The
Rust tests and Apple ABI remain in the scratch overlay. A name in the
table above reserves the intended interface. Public constants, including
`SERVICE`, `TOKEN_WAIT`, `RECORD`, `SILENT` and `SESSION`, still exist in
Rust for public callers. K supplies the runtime token timeout and product
defaults. K writes field, OAuth and grant refusal messages.

* The pump lends a 12-word origin frame, a flat flight table and ten
  request slots. K edits the frame and table and selects the order of
  the typed operations. Only a successful dispatch consumes the next
  number. Rust retains the callbacks, typed tickets, indexed answer values,
  launch objects, C pointers and engine. The door is dropped before its
  backing store. The carrier invokes callbacks outside the inbox lock.
* K header and record code accepts borrowed bytes. Validate the enclosing
  K record before passing its spans into validation and grant selection.
  Treat all buffers as private until success. The host materializes the
  public strings and vectors. Each K loan must fit u32. Rust keeps
  the original codecs as wide_* functions for header fields longer than
  u32::MAX minus four, header lists over u32::MAX bytes, records over
  u32::MAX minus 128 bytes on read, URL scratch exceeding a single loan
  and writes whose data plus field count exceed u32::MAX. The limit on
  record reads reserves room for an invalid grant in the error text.
  These wider inputs receive no K credit. A trap invalidates pending
  output.
* Callback and view strings cross the ABI in pages of at most 1 MiB.
  K defers a partial trailing scalar on nonfinal pages. A view error
  carries a u64 global byte index. Rust revalidates the admitted bytes
  to lend a safe str. Scope spans are checked in place with oa_field,
  so OAuth scratch scales with URL fields only.
* The linked K dependencies are vendored unchanged from grants, secrets,
  apple/auth, auth/oauth and base 006. [Join order](oracle/join.py) selects
  the declarations used and normalizes indentation. K calls the OAuth
  validator, grant-name policy and sheet conversion. No local dependency
  stand-ins. The adapter still calls the Rust door, controller, backend,
  plan, session, engine, scene and file host for typed operations.
  The integration uses Keychain doubles and loopback fixtures.
* The reference has zero Cargo dependents. The Swift harness provides its
  own entries. Neither a named worker nor the header and link checks count
  as evidence of calls from another crate. See [results](evidence.json)
  for the per-test runtime trace and [research](research.md) for limits.

## Audit

The default check builds K without consulting Rust, stages a separate
workspace in CARGO_TARGET_DIR, compares Rust outputs, tests the K and
runs the original suite both ways. On macOS it also runs the three
ignored Swift tests through a serialized xcrun queue. It requires each
seeded implementation fault to cause a runtime mismatch and checks a
scratch build that returns early from every generated origin binding.
Each required post-call marker is also removed in isolation from the
observed set. The check must reject the missing entry. This trace audit
does not measure the behavioral effect of every individual bypass.
The portable probe additionally runs five real adapter paths against
the baseline library and a second K library with changed outputs. The
test requires the answers to change and tries the two discard mutations
in a separate scratch copy. Non-Apple hosts use the recorded Apple
completion vectors and run the same portable probe. The seeded
generator compares header and record reads and writes, lossy callback
conversion and view text diagnostics on a million inputs each.
See the saved counts of original Rust lines still present in the mixed
overlay. The comparison ignores blank lines, full-line comments and the
unit test sections and matches remaining stripped lines in order.

The full check runs kmutate on each K file whose text changed since its
last sweep. `oracle/measured.json` keeps each file's hash and the
compiler its sweep ran under. The other files keep their recorded rows,
as COMPILER.md update 6 asks. Set `AO_KMUTATE_ALL=1` to sweep all seven.
Each copy joins the implementation with its dependencies, committed Rust
answers and private tests. The check also runs nine fresh changes
against the whole replay. To repeat only the mutation campaign, run the
commands below. The second command merges the measured rows, checks
source identity and verifies each survivor explanation. Each command
writes its own data under CARGO_TARGET_DIR or in the crate's oracle
directory.

```sh
./oracle/mutate.sh carrier ffi host launch startup view wait
python3 -B oracle/audit.py carrier ffi host launch startup view wait
```

The handwritten K implementation is 710 lines. Test scaffolding includes
894 Rust lines in the top-level oracle files, 759 Rust lines and 229
Python lines in the adapter, plus the runners, generated vectors and
private K tests. None is counted as a ported Rust source line.
