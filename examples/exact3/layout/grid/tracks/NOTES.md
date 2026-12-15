## For the lead

Use SOURCES after grid shared.lsrk and the layout snapshot. Include
vendor/layout/api/lengths/percentage.lsrk once after layout unit. It is
unchanged from layout/api/lengths. The local resolver in lengths.lsrk
accepts the seven-word calculation table and a comparisons flag.
No shared schema changes requested.

gd_track_new takes index, explicit count, explicit GdTrackIndex, implicit
LaSpan, basis LaOptionalUnit, calc Slice[u32], comparisons bool and sizes
Arena[LaGridTrackSize]. Resolve the repeated slot to its absolute table
index before calling. gd_counting_breadth takes a LaGridTrackSize then
the same final four arguments. The results carry a unit diagnostic (zero
on success), track and cyclic flag, or raw i64. Use GD_STAGE_MINIMUM to
GD_STAGE_MAX_LIMIT, ending at GD_STAGE_END. Weight operations accept GdWide.
