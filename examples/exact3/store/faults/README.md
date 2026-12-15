# Crash exploration

Experimental interface for exact-store-faults. Coverage tracks implementation separately.
K owns the disk, pending operations, enumeration and progress. Borrowed inputs live
through the call. Published results belong to the caller. Unpublished scratch is
released on return. The Rust oracle is test scaffolding.

| Rust | K interface and owner |
|---|---|
| UNIT, Image | SF_UNIT, sfFile records and byte storage owned by the disk |
| Call Write, Truncate, Flush, InsideFlush | sf call codes, recorded before publication |
| Files default, clone, from_image, create, remove, fail_at, crash | sfDisk, one mutable owner shared by lexical loan, sf_step and sf_crash |
| FileInventory present, kept and FileLayer len, read, write, truncate, flush | sf_step, disk owns live and durable extents, fault and call counters |
| Crash states, resolve, flipped | sf_states, sf_resolve, sf_flipped, snapshot owns base and operations |
| States exhaustive, images, histories | sfStates, search owns distinct images, first paths and attempted count |
| Rows, Edit Put, Delete, Durability Strict, Relaxed | sf row spans and edit stream owned by script |
| Step Commit, Refuse, Takeover, Stale, Corrupt, CorruptAfterFlush | sf script tags, explorer owns cursor |
| OpenError CannotRecover, File, Repair | sf status and refusal detail produced by Subject |
| Subject open, commit, entries | sf subject operations, each writer owns epoch and rows |
| Rule Strict, WholePrefix, Refusal, Fence, Input | sf verdict codes chosen by explorer |
| Limits exhaustive, samples | sf search parameters supplied by caller |
| Coverage exhaustive, sampled | sf point and state pairs accumulated by search |
| Report exhaustive_points, sampled_points, exhaustive_states, sampled_states, script, recovery | sf_report totals, split by phase |
| Finding line, rule, report and Display | sf finding bytes and verdict, published by explorer |
| generated, explore, replay | sf_generated, sf_explore, sf_replay, K owns RNG, script execution and path selection |
| NativeOp Create, Write, Truncate, Sync, Rename, Unlink, Mkdir, Rmdir, Directory, Read, Exists, Claim and changes | sf native operation stream and sf_changes |
| NativeCut default, existing, folder, previous_owner, lose_directory, step, lose | sf native disk, owns inode mapping, names, pending and stuck changes |
| NativeCut images, masked, sampled | sf native projections and cumulative counters |
| masks | sf_masks, K owns sorted unique sector subsets |
