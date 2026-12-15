# harness in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| keys::NAMES, var_for, default_dir | ha_name, ha_provider, ha_dir with host environment input |
| keys::Keys, Default, Clone, Debug, load, has, secrets, set | ha_keys holds ordered values privately, exposes names for Debug, updates memory before write completion |
| keys::write_line, scrub | ha_write and ha_scrub own replacement order, host performs file operations |
| INLINE_ENTRIES | HA_INLINE |
| Block (id, kind, lang, body), markdown_to_blocks | ha_blocks owns ordered blocks |
| Entry (id, kind, busy, title, status, model, link, image, blocks), Approval (id, tool, summary, detail), ModelChoice (id, label, provider, available) | ha_session owns transcript, pending approval, model snapshot and availability |
| Options (config_dir, cwd), Default, offline | host supplies environment, offline path defaults and configuration to ha_init |
| HarnessData::new, Default, Clone, push_background_notice, retired_count, entry_count, active_model, entry_models | ha_session owns queue, notices, retirement and projections. Host serializes access across clones |
| CallHandler::call, poll_changed | ha_session processes action sequence and clears wake state |
| terminal_contract_path, terminal_links | host path and generated module. Cargo build and interactive main are host boundaries |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples. Run ./check.sh build to build K
without RUST_TREE. The integration gate additionally uses Cargo, rustup,
Python 3 and Node.js. The generated inputs are in oracle/vectors.txt.

## Scaffolding

The adapter provides public shapes, environment and file access, storage
loans, retry, locking and conversion to terminal values. ha_update, ha_has
and ha_list own the sorted key store. ha_png emits a standalone RGB image.
ha_complete consumes the result of a requested image or key write.

The Rust reference and benchmark total 331 lines. The adapter totals 654 Rust
lines. The shell, Python, Node and K test helpers total 299 lines. All of
these counts exclude generated vectors and bindings.
