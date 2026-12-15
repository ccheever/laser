# Numbered inventory and namespace locks

K reads raw directory leaves. A u32 result is a canonical file number,
4294967296 skips an unrelated leaf and 4294967297 refuses a numeric
alias. For example, +0 is an alias, while +4294967296 does not parse.
A non-ASCII byte cannot be a decimal digit, including a byte from an
invalid UTF-8 sequence. The oracle compiles the original OsStr parser.

The lease step orders the selector and symlink probes. A non-waiting
request skips both. A selector suppresses the symlink lookup. These
decisions preserve the original short-circuit order. The host executes
the chosen lock operation. K also decides when to sync names and
whether the next action removes or creates a file. After each successful
write prefix it derives the new file length and held total. It saturates
free-space multiplication at the u64 maximum.

Rust owns directory enumeration, descriptor and lease lifetimes,
inventory storage, speculative creation, file requests, retry loops,
callbacks, filesystem effects, error payloads and native dispatch.
The complete disk surface depends on the volume implementation.
