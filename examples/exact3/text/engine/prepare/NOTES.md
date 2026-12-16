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
