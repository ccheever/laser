# In-memory directory registry in K

The concrete functions below replace StoreDirectory, Store and StoreRead
trait objects. The K registry owns the directory index, values, leases,
read pins, epoch changes and reclamation within caller-supplied storage.
Use one registry for all handles on the same directories. Close each
handle once, including on cancellation. Discarding the entire registry
releases the backing loan. No host file I/O is involved.

| Rust | K | Owner |
|---|---|---|
| Directories default, with_opened_durable | sm_registry, sm_with_opened_durable | registry records simulated durability, copied at open |
| Memory, StoreDirectory::Handle | SmHandle | K lease from successful open until sm_close |
| open, open_next, open_next_when | sm_open, sm_open_next, sm_begin / sm_finish | registry rechecks absence after empty admission, holds exclusive lease for existing store, caller supplies decision |
| close, drop, destroy | sm_close, sm_destroy | caller explicitly closes, registry refuses destruction while held |
| opened_durable, get, get_many, StoreRead read / read_many | sm_opened_durable, sm_get, sm_get_many | reader owns returned copies, directory keeps originals |
| range, StoreRead visit | sm_range, sm_next, sm_end | reader pins committed rows through early stop or exhaustion and can issue nested reads |
| commit, maintain, space | sm_commit, sm_maintain, sm_space | directory checks epoch, applies a whole batch before publication, owes no maintenance and reports default space |
