## For the lead

The joined manifest includes the three native owners. The line inventory
now accepts physical counts. The earlier inventory assertion on bidi is
resolved by the merge at 2eb275736a.

### src/edit.rs

K consumes the shared flow, column, level, run, safety, break, stack,
placement, shape ticket, lease and cache APIs. It keeps both break
histories and the canonical stack in each saved restart. Shape requests
and their completions are counted in the cache. Public text and line
loans still need typed projections.

* Please expose a retained TePreparedCore handle from prepare and a
  te_preparation_step entry that accepts the edited Items, settings,
  styles and restart and returns the owner and table IDs or LayoutRefusal.
  te_core_acquire and te_core_drop count holds but cannot read the
  provider's clusters, contexts, checkpoint values, runs or safe words.
  The current boundary copies them once for each Prepared.
* Please expose selection's te_line_job_next and te_balanced_lines_next
  with prepared handle, block, continuation, offer and budget and a
  reply containing the selected TeLine and child spans. The shared
  placement span omits typed glyphs, decorations and selection-extension
  payloads. ParagraphState::lines must lend a contiguous &[Line].
* BalancePolicy::select and Exclusions are inside the selection job,
  outside edit's owned files. Publish request and reply IDs for the
  candidate pair, force counts, greedy and terminal indices and the
  available intervals, width and tab-dependent measurement. Only the
  selection provider sees them today. te_pair_begin, te_pair_ready,
  te_choice_valid and te_band_probe cannot consume the existing
  balanced or next calls, which return finished Lines.
* Layout owns VerticalAlign::Length(AuthoredPercent). Please expose a
  stable equality handle or the three private words of AuthoredPercentage
  for restart comparison. The adapter supplies equality IDs today.
* The generated owner API tests a slice against i32::MAX. For bigger
  paragraphs we need byte and line page access by u64 offset, including
  source offsets beyond TeSourcePiece's u32 end. The same issue limits
  the maximum length of the initial styled source.

### tests/inline_edits.rs

At 2eb275736a groups.joined raised
`ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']`.
Please add buffer.lsrk to itemize/native.txt. In this group's check only,
the native file list also includes the existing itemize owner. The lead's
inventory, name resolution and duplicate checks run on the enlarged list.

### src/edit/source.rs

Styled input uses the flow alignment codec from the merged collector.
The K session owns raw tags, payloads and u64 style IDs. Only private
AuthoredPercentage values need an opaque layout handle. The shared
TeItem and TeSourcePiece store a local style ID. Zero remains the
default for a replacement into empty text.

The signed length guard is in both generated native owner bindings,
including collect(text, flat). Like the lead's scan rows, both source
files remain partial for R12. Please expose u64 source positions or
a page index plus offset in TeSourcePiece, TeEditReceipt and the
source columns before accepting larger paragraphs.

### Update 7 cache follow-up

The scratch layout binding now has two word conversions beside
AuthoredPercentage's private fields, matching layout's own adapter.
The paragraph uses the actual vendored LaVerticalAlign, LaLengthValue
and LaAuthoredPercentage declarations. K holds all alignment data
and checks its own restart equality. A production integration still
needs access to these words through a public layout conversion.

The remaining paragraph request is owner-scoped borrowing, including
an entire published Line span and the prepared tables behind its IDs.
The adapter no longer holds a lazy String cache or an alignment lookup
table. The projection is now materialized whenever K publishes.

The lead's fast_replay.compile_observer may need matching generated
symbols for each changed owner. A source change altered the symbol
hash on this pin. The local fast stage builds a matching development
binding and checks just the owner protocol. The shared engine group
check stages the current base snapshot under flow. The isolated edit
check reads those exact files when staged via groups.check.
