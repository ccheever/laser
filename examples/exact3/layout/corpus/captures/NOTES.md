## For the lead

In shared/captures.lsrk change the digest length check from
`if mode==1 and count!=64: return false` to
`if mode==1 and count!=32: return false` for corpus captures.
captures.rs uses the first 16 SHA-256 bytes as 32 lowercase hex digits.
Update the corresponding shared test. This group uses a flat LcCapture
index with 32-byte spans at the ABI until the shared helper accepts them.

Add shared/frames.lsrk, shared/messages.lsrk, shared/captures.lsrk,
shared/session.lsrk, shared/files.lsrk and shared/declarations.lsrk
to oracle/check.py SOURCES after shared/keys.lsrk. The group imports
these upstream files directly. The integrated_code path only reads
SOURCES and group manifests. A group manifest cannot name a parent.
The separate joined check already includes the shared directory.

The two assigned modules use browser boxes. The Rust Draw tuples
are in controls/drawn_flex.rs, outside this group. Keep lc_message_draw
and LcDraw with the owner of the actual draw request. No draw tuple
exists on the browser.rs wire in this pin.
