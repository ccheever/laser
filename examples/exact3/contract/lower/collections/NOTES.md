## For the lead

Use `sources.txt` in order after the frozen records, foundation and
locales. Include the number module in `base.txt` once. The equivalent
standalone join is `python3 -B collections/oracle/join.py`. With
`--body` it writes just this group's thirteen production files. The flow
reader uses cl_intersect_margin and cl_locales_space from locales.
It does not use a private copy of ClStore or change the shared schema.

* cl_check_collection_port accepts zero, one or two rows. A row is the
  served bit and the five ClDiagnostic span words. Pass both UTF-8 names,
  a byte loan and a nine-word row. Only status 1 publishes the refusal.
  cl_origin_new returns 0 for ordinary, 1 for selected, 2 for duplicate
  origin, 3 for mixed or served duplicates and 5 for malformed rows.
* cl_declare_origin consumes pairs of event and span index. Tags in
  order from zero are action, open choice, next arm, close choice,
  enter call, leave call and command. Supply three stack words per
  open frame and 3 + 2n output words for n writes. Sort the write table
  by the four authored coordinates used for equality. Its two other
  words are syntax operation and named bit. Keep the actual Span handle
  for diagnostics. Do not equate bound result names by spelling.
* Keep the nine Work counters for the entire job. cl_col_schema,
  cl_col_slot and cl_origin_status use separate buffers. cl_col_arguments
  produces four planes for expression assembly. Keep the cache prefix
  at word zero for cl_col_draft. On a new key the high word is 1 and
  the low word is the assigned TypesId. Drop the private cache if
  building that type fails.
* cl_check_collection reads four words per attribute in authored order.
  cl_col_attr, cl_col_string and cl_col_points supply the ordinals and
  numeric flags. The result packs the attribute ordinal above the
  refusal code. See oracle/adapter/check.inc for code-to-diagnostic
  mapping. Supply class rows after inline for flow and before inline for
  nested bounds. Use cl_col_mode once per mode and reset first per host.
* cl_col_finalize owns three u64 words for phase, generation and serial.
  On status 3 entry should issue op 7 exactly once, retain the unpublished
  candidate, and resume with the matching completion. Cancellation waits
  for that completion. The synchronous bridge uses one private generation.
  cl_origin_encode publishes authority, frame choice, order length and
  up to five order bytes. Its result is input to Plan admission.

### Consumers at 3dfd1fda9d

* Collection uses occurrences, classes, functions, theme, bindings and
  typed bodies from shared/. The standalone join stages the parent
  services in scratch. The parent aggregation already resolves these
  declarations. The expression sibling keeps the two emitters and
  the functions and types they transitively need. Staging its full
  independent base prefix as well conflicts on base_Decimal.
* For collection.rs please expose a stable checked File, Attr and Expr
  pool with the active Scope and Ty handles. Class expansion needs the
  inherited-row partition, conditional arm pairing and shorthand
  expansion as callable operations. The kept/omitted ranges alone have
  no expanded ternary values. The name service selects a declaration
  and a shared body. Constant-template evaluation still needs the
  function parameters and expression bodies in that same pool.
* For window margins, provide a bound kernel style table for every
  host and mode, a Column handle, math substitution, scale evaluation
  and the StyleValue to Dimension resolver. The shared tuple service
  supplies text IDs and mode fallbacks. The remaining typed diagnostic
  arguments need a type display and authored-span provider.
* The checked emitter consumes five-word postorder rows. Please supply
  the scope-aware projector for calls, branches, static data, component
  props, shared expressions and nested inference, plus builder admission
  of completed bytes and an appendable binding range. The host currently
  borrows a single scope and constructs a fresh arena per invocation.
  Keep each ClOccurrence and ClTypedBody arena on the entry job across
  callbacks once the shared job can own them. The diagnostic/binding
  projections use scoped IDs, never addresses.

* For origin.rs the shared occurrences now resolve each write argument
  to a checked field under its write. cl_col_write_visits takes the
  ordered cl_col_arguments planes, schema start and TypesId words. Keep
  the expression span of the returned argument for diagnostics. Feed
  checked leaf instructions into the same live Asm before ID coercion
  and carrier checks. Only complete bodies pass through cl_col_commit.
  The shared emitter still needs the checked Scope, Ty and Expr
  projector above, the builder's intern table and a live Asm cursor for
  branches, nested locals, labels and tagged ID coercion. Publish the
  job's read index, write bindings, draft types and generation with its
  typed Plan. Account finalization, admission and the paging codec
  still need their owner callbacks and the checked Plan handle.

* Lend cl_col_symbols one UTF-8 pool and the cumulative end of each
  name. CL_NONE skips an unnamed argument without consuming bytes.
  Allocate one ID per end and discard the result on any error. K
  assigns dense zero-based IDs in first-use order. For cl_col_order_field
  append the query last and provide the schema base and default key.
* cl_col_slot_owner returns zero for the collection and a one-based
  write for named results. cl_col_binding looks up the two status IDs
  in one call. Keep both inverse planes from cl_declare_origin.
* Use cl_col_refusal with the flow result, axis, name, tag, rendered
  type and key kinds. It returns a byte length or CL_NONE. Code 17
  belongs to vocabulary. The hosted overlay uses the contract-types
  checks named in oracle/frontend.py. The parent production assembly
  should take only sources.txt from this group.

### Changes after the independent audit

* cl_col_read_index takes the four-word read spans and a writable index
  of 2n + 1 words for n spans. Keep both immutable together for every
  cl_origin_subject call. The index stores one-based span ordinals.
* cl_col_draft has an additional writable index argument. Supply a
  zeroed buffer of at least four words on the first call. Its first
  two words track arena usage and entry count, followed by offsets.
  Keep the arena and index together. On u64::MAX - 1 keep the arena,
  double the number of buckets, zero the new index and retry the key.
  u64::MAX means malformed storage or short arena. Ensure room for
  two words plus the field numbers after the current arena prefix.
* cl_col_point_flags folds all ternary leaves for the same property.
  Supply matching slices of kind tags and f64 bits. cl_col_inset_order
  takes the inset side mask and whether expansion succeeded. Read the
  two one-based indices from the low bytes in order, or validate the
  original expression when the result is zero.

* Pass 2n order words for cl_col_paths and 2n + 1 words for
  cl_col_mapping. With a fresh field interner, field IDs are dense,
  starting at zero. The first map plane retains the last pointer for
  each field, the second the first authored diagnostic span index.
* cl_col_input returns a write request and record choice. Provide
  eight bytes to cl_origin_status for the additional failure-type bit
  in byte seven. Only the returned prefix contains bytecode.
* cl_col_nesting reads preorder triples of depth, cumulative attribute
  word count and virtualized bit. cl_col_measure and cl_col_alias select
  the next kernel call. cl_col_normalize distinguishes an unchanged
  dimension from the f32 bits of a plain point length.
* The two Work bounds now return u32. Interpret 0 and 1 as the
  predicate and 5 as an arithmetic refusal. A filter count that exceeds
  u32 returns u64::MAX. Restore the panic at a checked Rust boundary.
* The work trial job is five words for mode, expected controls, passes
  left, last request and rescan seed. Reply with the last request ID,
  actual site count and success. The success state is 8 and failure
  is 9. The host retains typed dependency results between calls.

### Parent integration

The current join needs the thirteen files in sources.txt, including
the imports from shared/. The parent installer can invoke install.py
through runpy. It stages the additional lower fields, Asm append
operation and Plan builder byte entry in the disposable overlay.
The parent copied those four files byte-for-byte as in the standalone
overlay in a scratch projection check.

At 3dfd1fda9d and e8e8008207 the parent assemble() stopped before our
group with `unreviewed vendor difference` for controls/vendor/color/common.lsrk
and vendor/color/common.lsrk. Please reconcile that pair in the parent
vendor manifest. The earlier parent result at b6a8643bd7 covered the
previous nine files. The standalone join now uses snapshot 007.
