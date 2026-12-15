# Kept saves

| Rust API | K contract | Owner |
|---|---|---|
| Fixture (save, report, drive, hash), Clone | gsc_check borrows each indexed fixture and its expected report and hash | Game retains bytes, content, callback and typed Sim handles |
| check | gsc_check requests identities, registration, ordinary and reported loads, comparison, drive, resave and reload | K owns the cursor, identity list, operation ordering, comparison and first failure. The bridge calls typed game operations and renders diagnostics |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.
