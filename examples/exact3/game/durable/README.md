# Whole-blob fault store in K

A Store trait object becomes a direct call to the chosen K store functions.
The implementation here is the hostless fault model. K allocates and
reclaims packed sorted rows in a caller's exclusive byte loan. K owns
stop scheduling, commit, reads and recovery. Hosts implementing real
persistence still own their devices.

| Rust | K | Owner |
|---|---|---|
| MAX_NAME, valid_name | GD_MAX_NAME, gd_valid_name | K checks bytes before storage access |
| Refusal Name, Unavailable, Quota { size }, Fault, code, Display, Error | status 1..4 with u64 quota size, gd_code, gd_display | K formats into caller output |
| refusal::TABLE | gd_table | ROM code and template per status |
| Store put, get, drop, names | gd_put, gd_get, gd_drop, gd_names | K store owns replacements and deletions, caller owns copies |
| Step ParentDirectoryFlush, TemporaryWrite, FileFlush, Rename, DirectoryFlush, TransactionComplete, Drop | GD_ step constants in declaration order | fault schedule |
| FaultStore default / clone, stopping, stopping_on_call, reopen, put_page | gd_store, gd_clone, gd_stopping, gd_stopping_on_call, gd_reopen, gd_put_page | store owns bytes and controls, reopen copies durable image and clears schedule |
| debug Seeded WriteInPlace, DoneAtWrite, CommitButError, seeded | GD_ seed constants and gd_seeded | explicit fault model, preserved across reopen |
