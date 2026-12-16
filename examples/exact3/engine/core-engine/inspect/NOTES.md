## For the lead

In types.lsrk change the work_items field of CeCanonicalCore from u32 to
u64. A plan with 65,536 slots and quadratic_rescan_seed already exceeds
u32. Until then use result[1] of ce_canonical directly. The shared type
file is unchanged.
