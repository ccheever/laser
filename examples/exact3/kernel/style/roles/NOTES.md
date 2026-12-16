# Role integration

## For the lead

At integration revision 2eb275736a, the published `shared/vendor.py`
stops in `oracle/groups.py:25` with `AssertionError: storage`.
The storage ledger is header-only and GROUPS.tsv assigns it 12 paths.
Please reconcile these in the lead checkout. The group check reads
the same manifest entries with group_paths and uses the lead's
production and shared/vendor.module functions to generate a scratch
api.lsrk. It checks duplicate and unresolved names. Whole-crate ledger
validation stays with the lead. I renamed the local diagnostic helper
to ks_role_site_flags to free ks_roles_unbound for role_sheet.

The published paint and role_sheet callbacks now handle the live
rendering, theme, fallback and scoped resolution paths. The remaining
platform seam needs a foreign Arc lease preserving allocation identity
on clone and a lock-scoped publication token. KsPlatformColor and
KsSpan can address a handle but cannot create or retain the public Arc.
For KsLiveProperties and KsAccentScope the missing operation is a
thread-local guard with a destructor. The shared report generation
still needs an acquire/release atomic publication primitive.

The shared wire parser returns a tagged platform span without the
three original field ranges and fallback channels. We use it for
admission and ask ks_parse_platform to project those fields. Please
expose that parse result to avoid scanning the accepted text twice.
The shared parse_light_dark operation includes theme substitution,
unlike the legacy pair-only fallback in parse_platform. The latter
still uses the existing strict K pair parser. The typed theme and
metrics entry points are available to callers. Neither a theme map
nor the metrics lookup is owned by the assigned Rust files.

For roles/session.rs the new KsRolesScope and KsInstalled rows carry
thread and borrowed handle identity, but lack operations to clone a
public Rc, downgrade, test or upgrade Weak, and release it on thread
exit or guard drop. Please expose a thread-bound strong and weak
handle service plus a thread-exit hook. The ticket still needs a
process-wide fetch_add with AcqRel ordering.

KsWideMark, KsHolder and KsKeep describe the snapshot and its slots.
The missing operation is a wide-table registration taking the slots,
returning an opaque keep handle and unregistering it at final release.
The Rust table's Holder is private. The K publication ticket identifies
a snapshot and cannot select that private registration. Keep::of and
WideMark::slot still perform the host registration before publication.
The shared diagnostic functions now choose the action and write both
messages. We still need caller file, line and column, process mutex
poisoning, a diagnostic sink and a debug assertion callback.

## Joining

Include shared/color.lsrk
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
  Pass the first kept wide IDs to ks_roles_mark, register its slots,
  reserve the atomic ticket and call ks_roles_commit. Release the
  displaced snapshot after publication. A new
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
published report. Feed that scratch to ks_roles_publish with the
current KsReportedTable and rows. Publish new rows only on a generation
change. The legacy column operations above remain direct K entries.
The overlay renders a KsPaintRow table with ks_roles_render and
ks_roles_theme_css. Append reports through ks_roles_composite before
calling ks_roles_sample.

### Session edits and diagnostics

Use ks_roles_apply for initial admission and subsequent edits. Each
KsRoleChange carries a u32 ID and an imported KsPackedColor. Creation
requires empty old columns. For an edit, lend the three live columns
directly. The three input scratch loans and key scratch have exactly
old.len plus changes.len entries. The remaining staging and output
loans take that many entries or more. The resulting KsRoles controls
keep acquisition and ticket publication as for ks_roles_set above.

ks_roles_scope uses the thread's slot identity and an optional
KsRolesScope. The guard retains the displaced reference when previous
is one. Slot two selects the incoming or saved reference. On a thread
mismatch the result has previous equal to UINT32_MAX. ks_roles_order
returns KsInstalled indices into the current list plus the new handle.

For an ambiguous selection pass ks_roles_diagnostic the locked site
keys, cumulative filename ends and bytes. Lend an extra key and end,
space for the incoming file and two outputs of file length plus 192.
Use its returned counts as the next live lengths. UINT32_MAX sites
refuses the loans. A new site requests a message once across threads
and columns. Debug builds request the assertion every time, even
on lock failure. Release the lock before either callback. ks_roles_log
remains a tested entry for callers with the previous log layout.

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
