# Types another crate owns

These Rust types keep loop rows partial, and their owners are crates
outside exact-loop. Each needs a K form from its owner, or a vendored
port under vendor/ kept unchanged. Lines count the rows waiting on the
type, so a row appears under each type it waits on.

| Type | Owner crate | K needed | Rows waiting | Lines |
|---|---|---|---|---|
| toml::Value conversions and toml::de::Error text | toml 1 (vendored as vendor/toml and base/toml) | Lazy scalar conversion in field order, so a refused integer or datetime is reported where Rust reports it. Error rendering for rust-toolchain.toml and the process tables. | loop/src/units.rs, loop/src/process.rs | 1972 |
| serde_json::Value and serde_json::Error | serde_json 1 | A JSON reader with Serde's line and column errors, for cargo metadata packages and lease holders. | loop/src/units.rs, loop/src/units/game_scope.rs, loop/src/lease.rs | 1389 |
| shlex::Shlex words | shlex 2 | POSIX shell word splitting with the same quoting rules, for timing inputs and game scope steps. | loop/src/units.rs, loop/src/units/game_scope.rs, loop/src/units/table_checks.rs | 1574 |
| signal_hook registrations and libc and rustix process handles | signal-hook 0.4, libc 0.2, rustix 1 | Host effect interfaces for signal tokens and process groups. These stay host effects; K needs the token and cleanup state, which it owns already. | loop/src/process.rs | 850 |
| sha2::Sha256 | sha2 0.10 | base_sha256 already exists in the process digest archive (vendored, snapshot 007). Met for tree::digest and content_key by shared/tree_digest.lsrk (2026-12-16), which imports it unchanged; no request to the owner is open. | loop/src/units.rs (through artifacts::identify) | 1122 |
