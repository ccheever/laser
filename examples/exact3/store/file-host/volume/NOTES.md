# Volume decisions

K checks the log and run filename grammar, including canonical decimal
notation and u32 bounds. The caller supplies one Unix leaf. The
volume check imports the core decimal helper. The joined build has one
definition.

K checks membership and measured entries, rounds the live log's end,
keeps floor space with saturation, and chooses Busy, Full, success or
a resize before admission. It chooses the first byte to reserve for a
run, propagates an absorbed error on success, and gives a recorded stop
priority over unwinding a failed operation. Only failed calls without a
stop roll back newly made paths.

Rust still computes the web reservation and owns the volume, maps,
leases, manifest decoding, file I/O, error payloads and unwind loop.
