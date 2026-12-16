# game/web/store in Laser K

The caller owns the mutable web session, its pending releases and its diagnostic buffer. The K protocol orders a shared-session request before a single publication. No session is retained across calls.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| resume_live | gws_resume | Session handles held input and restored rules. K selects request, publication and returned status. |
| export! | gws_resume | Rust declares the downstream ABI symbol. |
| web | game/web/session.lsrk and exports.lsrk | Web dependency owns Session operations and symbol macros. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.
