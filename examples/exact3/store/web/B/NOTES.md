## For the lead

The two existing join paths and signatures stay in place. No shared type
change is needed. STEER now requires wc -l. B reports 392, 452 and 175
lines. Please change the parent oracle/run.py inventory to count
p.read_bytes().count(b"\n") for B in place of len(p.read_bytes().split(b"\n")),
and reduce 44,322 by three for B. Recompute the aggregate once the
other groups move. The previous parent check assumes one extra empty
field per file. This group cannot edit it.

Group B supplies a rows-only overlay and independent evidence. The
aggregate overlay can adopt B/oracle/adapter/rows.rs verbatim for the
additional K calls. Preserve the independent B/evidence.json when
generating the parent summary. B/check.sh writes all new results
under CARGO_TARGET_DIR/rows-check.

For the existing `sw_rows_order` signature, pass the old put bytes,
key histogram length and physical page count in stats[0..3]. Allocate
the requested new pages in addition to the current ones. The output
words give cumulative bytes, required histogram length and new moves.
The existing zeroed three-word loan works on the first batch. Adopt
the B adapter when testing a second order or ordering after apply.
