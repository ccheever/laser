# Numbered file interface in K

Each trait object becomes a request and response exchanged synchronously
with a concrete provider. The host retains actual storage, native names
and I/O. K chooses each request, including the order and stopping point
for publication and retirement. A provider must complete the current
request before asking for the next one.

| Rust | K | Owner |
|---|---|---|
| FileNumber | u32 | provider |
| Refusal NotFound, ShortRead, NoSpace, Host, AccessDenied | SfReply with status, optional validated UTF-8 reason loan, length for successful len | provider retains reason during response |
| FileLayer len, read, write, truncate, flush | sf_len, sf_read, sf_write, sf_truncate, sf_flush returning SfRequest with file and u64 position or length | caller lends read destination or write source for that request, provider executes |
| FileRequests needed, finished | two borrowed Slice[u32] lists, sf_needed, sf_finished | store, host opens or removes between calls |
| FileInventory present, kept | sf_present copies list, sf_kept default false or provider override | host inventory, caller owns copy |
| NativeNames Name, Error | opaque u64 tokens | host |
| NativeNames sync_file, rename, sync_parent, unlink | SfAction with operation tag and name tokens | host performs one action and returns first error unchanged |
| publish_name, retire_name | sf_publish_name, sf_retire_name and sf_resume | K owns continuation, stops at first error |
