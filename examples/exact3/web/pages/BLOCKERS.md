# Web pages blockers

## What prevents integration

* **head.rs** needs the facts owner's engine boot and settled snapshot,
  effective children, view properties and route address validation. The
  caller still allocates URL storage, owns the document queue and edits
  the typed route table, including 404 rows. URL dependencies come from
  the Rust scoped reader. Head script emission and checked admissions
  can be tested without a bootable engine.
* **native_route.rs** needs the same snapshot with root evaluation,
  view-to-site lookup, slot values, navigation probe execution and
  source locations. The routespec web_url_inputs_read implementation
  is absent. The active and URL readers still supply opcode facts.
  The adapter retains traversal, ordered proof phases and reason storage.
* **static_pages.rs** needs the plan's complete checked route and
  static-argument tables, writable slots, region selection and markup
  services. The route K protocol accepts serialized requests. Rust still
  packs the typed plan, orders expansion, owns the output collections
  and formats some errors. The K records writer handles refusal data.
* **pages.rs** calls engine and location directly in four cases. They
  include a cancellation and a 216-URL comparison. No pages body is on
  those call paths. Replacing those packages is outside this group.
  The one ignored web case passed when explicitly run against both
  implementations.
* **root-static.rs** fails at line 251 in both builds. The reported
  assertion is `index.html.brotli=3055/3054`. No byte budget or
  recorded fixture was changed. Every case in this file reached K.
* **Crate and dependent** fail on the stock pin. Examples include
  `missing bin/esbuild` in four library tests, differing recorded
  keys, script and size assertions, and `Failed to start server. Is
  port 0 in use?` under the no-network rule. The offline restriction
  includes loopback. Installing tools or changing fixtures is outside
  the brief. See [failure excerpts](oracle/failures) for each target.
  Identical failure names do not satisfy the integration gate.

The remaining three test files are replayed. Their integrated credit
also depends on the crate and dependent passing through a thin bridge.
There is no unresolved compiler defect known to stop this group.

## Friction

* Rust KnownUrls::insert couples set membership and credit. The shared
  ABI provides synchronous scalar and slice calls. The implementation
  uses `web_pages_admit(url:, edit bytes:, edit ends:, edit state:)`
  with an uncommitted last offset. A fallible owned UTF-8 table with
  atomic append and a retained handle across boots would replace the
  host vectors. This is an interface and ownership gap.
* K named arguments must follow declaration order. The attempted call
  `web_pages_candidate(selected: true, router: true, build: true, pattern: b"/", pages: b"")`
  produced `[LSR0109] named argument \`selected:\` does not match parameter \`router\` of \`web_pages_candidate\` (possible swapped arguments!)`.
  Reordering router before selected works. Accepting reordered labels
  would let the replay follow the Rust observer's field order.
* I used offsets, two ordinal arrays, stable merge and a first-conflict
  scan for BTreeSet and HashSet insertion. A fallible shared ordered set
  over WebSpan rows with an insert result would simplify both the
  publication and known-URL paths.
* The nested timer frontier was slow to verify. Moving the gate and key
  read checks to web_pages_timer_reachable kept the same fixed point
  and reduced time spent on the combined verification run.
* The first native test link reported `ld64.lld: error: could not load
  TAPI file .../libSystem.tbd: malformed file` followed by
  `error: unknown target` for arm64e.x1-macos. Selecting installed SDK
  26 only for the test linker works without changing K. This was a host
  tool mismatch. A bare library search path also allowed Cargo to reuse
  an old bridge. A local path dependency now tracks the three archives.
