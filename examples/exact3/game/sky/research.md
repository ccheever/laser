Vortex validation runs before any parameter publication. The caller passes
eight flattened vec4 rows and retains the allocation. The reference checks
error text against an ordered list before emitting a status. The suite covers
all 32 positions, non-finite inputs, negative and zero parameters, disabled
effects and a deterministic LCG. No GPU path is claimed by this probe.
