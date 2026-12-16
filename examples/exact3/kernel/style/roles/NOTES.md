# Role integration

## For the lead

No changes to frozen records are required. Include shared/color.lsrk
and the schema and shapes providers once, before the files named in
SOURCES.txt. The focused script removes resolved imports like the
combined driver. The shared ColorValue payload is KsPackedColor, tags
0 through 6. An optional color uses tag 7 for absence. The Rust overlay
now replaces the roles module except public types, the process column,
reexports and the original tests. It replaces the entire session body.

## Lookup and publication

* ks_role accepts UTF-8 and returns 256 for no role. ks_role_flags
  consumes name, iOS and macOS. Its five low bits denote CSS system,
  web accent, iOS accent, macOS accent and any tint prefix. The row
  offset from ks_style_roles_role_of is private to the schema ROM.
* ks_role_pair packs light low and dark high. Use
  ks_style_roles_role_pair for a tagged value. ks_theme_property gives
  required bytes. The other CSS writers return -1 for invalid data or
  -2 minus required bytes for a short loan. Retry on fresh storage.
* ks_platform_literal takes validated input and a cursor initially
  zero. Low and high words give start and exclusive end. Zero stops.
  ks_parse_platform returns three optional (offset,length) pairs in
  iOS, macOS, web order relative to the original bytes, followed by
  the pair bit and two RGBA words. The other output is canonical CSS.
  ks_platform_probe takes the locked length column. On bit 31, lend
  the indicated text and resume at its index plus one. UINT32_MAX
  chooses fallback. A slot equal to the live count requests append.
* ks_roles_set consumes old entries followed by changes and a split.
  For creation pass the input length. Lend one slot per input in each
  staging buffer. A first field of UINT32_MAX refuses the batch.
  Each published key packs (target << 8) | id, with target 256 for
  non-role values. A key's index selects the color table entry.
  Acquire the first kept wide IDs, reserve the atomic ticket, then
  publish ks_roles_new and release the displaced snapshot. A new
  binding guard holds the displaced strong reference. Installation
  takes identities and liveness borrowed from the thread, and returns
  a permutation. The incoming reference has index equal to input length.
  A live result from ks_style_roles_session_bound is one-based. Bit 32
  selects the strong binding and bit 33 requests a diagnostic.
* ks_role_report_word admits a locked platform count, then packs
  reference above bit 32, dark in bit 32 and RGBA below it. A platform
  reference starts at 256. UINT64_MAX drops a report.
  ks_style_roles_set_reported borrows the current key and color
  columns plus old and new scratch words. The result has count low
  and status high. Zero means unchanged, one requests replacement
  and an atomic advance under the lock, two requests more space.
  UINT64_MAX rejects inconsistent loans. The old state remains live
  until a complete replacement.
* For reference text, ks_role_reference_plan returns the terminal
  color and an optional one-based live property ID. Lend its external
  gradient text or platform fields to ks_style_roles_reference_css.
  For a theme, start ks_role_theme_next at zero and return its low
  word as the next cursor. The high word indexes the color for
  gradient::color_css. Pass its output to ks_style_roles_theme_css.
  Cursor zero finishes the sheet. Class indices are one-based,
  with zero reserved for writing the suffix.

### Registry publication

ks_roles_intern takes equal-length initialized loans of KsPlatformColor,
canonical lengths and the two shared color columns. The current number
of immutable Arc handles supplies count. A result tagged 8 borrows the
spelling at bits and resumes at bits plus one. A platform result equal
to count requests publication of the corresponding host handle before
unlocking. Tags 0 and 1 give the fallback at saturation. Tag 7 refuses
a malformed loan. A row's text field selects the handle, its three
optional byte counts identify present fields, and fallback selects the
color table. ks_roles_reference_next walks schema and available registry
entries. Advance by one from the returned key and end at UINT32_MAX.

Initialize 2,560 scratch words to UINT64_MAX. ks_roles_collect_report
can then consume arbitrarily many iterator entries before locking the
published report. Feed that scratch to ks_style_roles_set_reported.

### Session edits and diagnostics

Use ks_roles_apply for initial admission and subsequent edits. Each
KsRoleChange carries a u32 ID and an imported KsPackedColor. Creation
requires empty old columns. For an edit, lend the three live columns
directly. The three input scratch loans and key scratch have exactly
old.len plus changes.len entries. The remaining staging and output
loans take that many entries or more. The resulting KsRoles controls
keep acquisition and ticket publication as for ks_roles_set above.

ks_roles_log takes initialized site and byte loans, their live lengths,
the incoming file and line, and lock and assertion flags. On bit zero,
publish one additional site and the incoming number of bytes. On bit one,
perform the debug assertion even for an already seen site. An unavailable
lock suppresses insertion. A zero return refuses the supplied loans.

### Name loans

The adapter passes UTF-8 name windows up to 65,536 bytes to
ks_roles_property_chunk. Split only after the length of AccentColor
so an exact alias is always recognized as a single window. Lend the
original first byte on every call and allow eight bytes plus twice
the input length for output. A multi-window native name borrows its
first six and last five bytes on every call to ks_roles_native_chunk.
An ASCII suffix may cross windows. A non-ASCII byte anywhere rejects
a native name. For flags the longest exact spelling is 11 bytes. The
adapter can lend the first 16 bytes rounded down to a UTF-8 boundary.
