# Web output blockers

## Ownership still outside K

- `web/src/output_measure.rs` needs the exact quality 11, window 22 Brotli
  byte count. No compatible K encoder was available in base. The bundled C
  encoder alone spans over 25,000 lines. No substitute codec or estimate
  preserves the ratchets. K plans distinct jobs, order, worker cap and
  options. The mixed adapter executes workers and uses brotlic for actual
  compression. K accepts completions and aggregates the results.
- `web/src/output.rs` needs a single owner of the image cache, recorded
  receipt and outcome. K now owns the ordered file table. The joined images and records
  modules provide group functions. They do not hand this adapter the
  Rust build's live fingerprint and temp-directory handles. The mixed
  adapter still bridges file buffers, paths, diagnostics, byte counts and
  JSON. It passes each completion to K for the next decision. K owns
  no persistent host handle. That leaves publication partial.
- `web/src/agent_manifest.rs` still enters the Rust build and census,
  materializes a Rust plan and maps diagnostics. Contract agent projection
  and canonical serialization run in K. The shared K map now owns
  the sidecar insertion as well.
- `web/src/delivery.rs` depends on the delivery startup adapter. It still
  uses typed serde decoding, URL validation and typed Rust errors.
  No available K dependency owns the exact field diagnostics. K owns
  canonical encoding, file merging, framing and the outer error text.
  Rust reads files, updates the enclosing digest and converts map rows.
  K now owns both insertions and every HTML splice.
- `web/src/output_tests.rs` has an early bake diagnostic in another group.
  It completes before any output call. `web/tests/delivery.rs` requires a
  local IP server and has two hourly browser cases ignored by Rust.
  Network access and installs are off limits. The upstream tests stay
  unchanged. The adapter also hit an original source lint that seeds
  a change at the Rust style guard. An independent emitted-style assertion
  now uses the guard alongside the actual K rendering path. The rebuilt
  lint and 11 focused web tests all pass together.
- Both Cargo packages exit 101. In the 3214567e check from a clean clone,
  web has 50 failures and routes has 6. The check reruns each one on
  unmodified Rust on the same machine, and all 56 fail there too, by
  exact name (oracle/gate.py). Four of the web failures need an esbuild
  install this machine lacks. In the earlier archived comparison all 46
  failed on stock, with matching normalized output for 45.
  For seeded_text_geometry the archived stock Bun hook timed out at
  60 seconds. This mixed run reached the std_site loopback bind at
  browser_fixture.rs line 288 and received PermissionDenied. The six
  routes failures match the stock panic lines and next diagnostic.
  The network restriction prevents the loopback and browser tests from
  establishing equivalence. See the comparisons and captured failures
  in oracle/. The repository gate also timed out at 60 seconds even
  though all four component checks passed separately. The log is in
  oracle/gate-map.txt.

## Friction

- In sidecar_files.lsrk I tried to append file and asset names into one
  byte arena with offsets in an Arena[u32]. Passing the latter to
  web_output_agent_packet as limits.as_slice() failed on 3214567e49a7.

      [LSR0107] unknown Arena method `as_slice`

  A borrowed Slice[u32] on an arena would express the first attempt.
  The final code walks the file rows directly, then lends the original
  asset slice. It needs only one fixed offset for a colliding file.
- The compiler rejected a symlink for the shared K module. Staging now
  uses a scratch hard link, which requires the same volume. An explicit
  import directory would avoid that constraint. A separate scratch
  symlink named file_map.rs collided with the generated ABI of the same
  name. That build overwrote the lead's Rust converter. I restored the
  converter from the clean checkout and verified no diff under shared.
  The host imports use a Rust path attribute in a distinct module now.
- WebFile rows and the flat encoding use u32 offsets and lengths. A
  single large body or the aggregate can exceed that range. A splice
  keeps both old and new bytes in the draft pool. The current host
  converter uses checked conversions with expect. An oversized site
  needs segmented transport or an explicit size refusal across the
  whole build. The map interface also conflates allocation and decoding
  failure. See NOTES.md for the three requests to the lead.

- For the preload loop of `web/src/output.rs::open_document`, the combined
  builder originally stopped at the following diagnostic.

      Lean certify gate failed on `output` (310 residual site(s)): web_open_document (function 16) failed Lean cutpoint check

  Moving the counted loop into `web_output_preloads` removed the rejection.
  The source pattern was a loop over the final offsets inside an already
  large writer, with `n=web_output_escape(..., pos: n, edit dst:)` in
  the body. I wanted the loop inline and the empty-list fast path. The
  isolated helper verifies. I have no standalone failing compiler case.
- In `web/src/local_delivery.rs`, a token holds the numeric tag and a
  borrowed range. Small private tagged payloads would make the keyword
  and punctuation cases easier to inspect. Arena pushes check failure
  explicitly and discard the private draft on refusal.
- The trust library needs the delivery build recipe. A direct native
  K build lacked the SHA-256 and UTF-8 range functions. I used the
  published lower-k recipe with the two standard Beam modules. I wanted
  one native module import for this library. No compiler edit.
- A joined build initially looked for CliRange in the wrong shared.lsrk.
  Moving the unmodified adapter-only vendor trees under oracle/adapter
  separated that search from the public web imports. A five-group join
  now passes. No new shared record or language request.
- A script of 4 GiB or more cannot cross as one `Slice[u8]`, whose length is
  a `u32`, and its word rows can exceed what one K arena indexes. K could not
  own those rows, so `local_parts.lsrk` (297 lines) is a resumable lexer and
  scope walk. It keeps 20 words of state, takes 16-byte or larger loans and
  asks for rows by index, which the host lends zero-filled. It repeats the
  whole tokenizer of `local_delivery.lsrk` as a state machine, and the sweep
  needed separate vectors for each copy. The K I wrote:

      pub fn web_local_delivery_part(s: Slice[u8], last: bool, edit st: Slice[u64], edit row: Slice[u64], edit dst: Slice[u8]) -> i64

  The K I wished for: `pub fn web_local_delivery_check(script: Slice64[u8], ...)`
  with an `Arena` indexed by `u64`, so one body serves every size.
- A Rust bounds panic has no K counterpart that a host can observe and
  repeat with the same text. K returns -3 minus the word count, and the
  adapter raises `index out of bounds: the len is N but the index is N`
  after the call returns. I wished for a K `panic` with a message that the
  ABI turns into a host panic.

## Update 6 cases

The spans below are entire Rust file sizes counted once, including code
already verified at a lower rung. The K probes use 335a4d45. Host or
dependency gaps are identified separately from compiler defects.

### web/tests/delivery.rs, 993 lines

The missing capability is an authorized local browser server. The signed
test reached the loopback bind at line 360 after the K calls and received
PermissionDenied on both builds. The two ignored cases need real browsers.
The mutation case reads the script from disk. It has no output call.
Running laser check on repro/delivery-host.lsrk gives the following.

    repro/delivery-host.lsrk: K line 2: expected fn or pub fn

A direct extern would still require the host permission. The check leaves
the Rust harness intact and the IP restriction in effect.

### web/src/output.rs, 472 lines

The missing capability is a live staging service shared with the owner
of the Rust Receipt and Fingerprint objects. Its operations include
Receipt::stage, Fingerprint::reuse and installed, tempfile::TempDir and
std::fs::rename. A tag can request a call. It cannot take ownership of
a Rust destructor or borrowed cache. A stored operation probe gives

    repro/receipt.lsrk: K line 3: expected one typed field per line

The driver keeps these resources alive across requests. It also converts
the emitted JSON to the caller's serde_json::Value and projected plan
fields into bytes. K now chooses revisions, stores measurement rows,
formats the publication and IO errors and controls stage cleanup. This
is a host integration gap. Stored callbacks alone would not close it.

### web/src/output_tests.rs, 258 lines

The missing capability is access to the upstream bake rejection in the
publication group. All six tests pass. The bounded list rejection stops
before any output work. The two paths in repro/bake.lsrk run on all
three arms. This is a call-order example. It reproduces no compiler
failure and is not evidence for the original case. The trace of that test
remains absent. Forcing an output call would change the test subject.

### web/src/output_measure.rs, 116 lines

The missing capability is a K-owned quality 11, window 22 Brotli encoder.
The host calls brotlic::CompressorReader and std::io::copy and provides
std::thread::scope and Mutex. The call itself is foreign. K owns the
dispatch cursor, pending job per worker, first failed completion, output
sizes, revision lookup and error text. The codec stream and its failures
still need a full independent comparison. A direct import gives

    repro/measurement.lsrk: K line 2: expected fn or pub fn

No extern extension is proposed. A host completion cannot prove that a
K codec exists or exactly matches this version of brotlic.

### web/src/delivery.rs, 99 lines

The missing capability is a typed DeliveryBootstrap decoder with the
upstream field and origin diagnostics. Place repro/bootstrap.lsrk beside
oracle/adapter/vendor/delivery/startup.lsrk in scratch and run laser test
on the probe. It passes on all three arms. del_bootstrap requests host
operation 1, serde_json::from_slice, followed by 2, validate_origin_url.
The adapter also calls std::fs::read and appends K's frame to the caller's
Sha256. A public record can carry indexes. It does not parse a schema.

### web/src/agent_manifest.rs, 78 lines

The missing capability is a callable K build_for with the publication
owner's live Plan, Recording and Census. The existing host constructs a
Rust census, stages the K Contract projection and calls the Rust build.
The new K packet owns error precedence, overlap checks, repair text,
sidecar key and accepted bytes. A public function parameter probe gives

    [LSR0105] Error line 3:1 (142..200): function parameters require a private function. Export a wrapper with a concrete target

See repro/build-for.lsrk. Static selection works for known private K
targets. It cannot import the live Rust build. The lead's publication and
census groups own this integration.

### Additional friction

The delivery merge first rebound a byte slice between two literals.
LSR1013 requires a non-rebindable let. Both delivery names share a prefix,
so the implementation takes 11 or 13 bytes from one literal. A conditional
expression for a borrowed constant slice would express the same choice.
The result replay initially used a literal as a method receiver. LSR0107
rejected that call target. The generator emits each exact literal now.
