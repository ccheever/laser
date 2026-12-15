# Contract types integration

At a4758abd no other group sources or layout requests have landed.
The original records group is now part of lead/. Keep using shared.lsrk
unchanged. Group check.sh runs from the group directory with LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, RUST_TREE and CARGO_TARGET_DIR
in the environment. Keep generated files in scratch. Give production
sources in dependency order in sources.txt, one path relative to your
group per line. If absent, the lead will infer order from sibling
imports and calls. Keep fixtures, mutations and tests under oracle/.
