## For the lead

No edit to shared.lsrk requested. Please include shared/retirement,
shared/prepared_refs and shared/shape_wait from the seam list when
linking native.txt. The JS replay runner must refresh its Uint8Array
after every call that can grow Wasm memory. The local runner does.
The section runner uses a supplemental stock/adapted view trace because
the default Rust tests never call Prepared::set_filter directly.

The remaining integration needs an agreed session-wide mapping between
typed layout objects and K IDs. In particular the pinned shaper, shared
Rc identity, Items::drop and PreparedRef consumers must migrate together.
The current selection group lacks the complete te_settings_admit entry.

The K session now additionally consumes shared/breaks.lsrk and
shared/checkpoints.lsrk. It uses the core ID in the lease row as a
table index. TePrepared.core is the corresponding lease slot. One
session must keep that mapping stable until the final child release.
The next integration needs te_settings_admit, te_itemize_steps and
te_isolated_steps, plus the typed payload mapping. The bidi and CSS
entry points are already available. The current session test consumes
completed TeBreakEntry rows. Its owned arrays do not cross the Rust ABI.

TePrepareScan, TePrepareMeasure and TePrepareOutput are local to
widths.lsrk. The adapter passes at most 32 initialized rows at once.
The loan ends on return. An outer job can keep the scan by value.
The K reverse pass consumes the leading flags in contiguous suffixes.
No new shared declarations are needed for that scan.

The native readers use TeBreakPoint rows from shared.lsrk. The
TePrepareBound cursor requests one sorted end key at a time while
the glyph payloads remain in Rust. The replay cross-checks the same
hyphens with te_hyphen_add and te_hyphen_find in shared/discretionary.
The final joined caller can lend those arenas directly once all
consumers share the paragraph session.

The separate groups.inventory() check currently stops at src/bidi.rs.
The bidi ledger uses physical counts 1014, 171, 697 for src/bidi.rs,
src/bidi/sequence.rs and src/linebreak/css.rs. The shared inventory
expects 1015, 172, 698 because it includes a terminal empty entry.
Please reconcile that convention with the bidi owner. The four prepare
rows match the shared inventory. Both joined targets build using the
GROUPS.tsv order.
