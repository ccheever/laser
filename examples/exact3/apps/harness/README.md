# harness in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| keys::NAMES, var_for, default_dir | ha_name, ha_provider, ha_dir with host environment input |
| keys::Keys, Default, Clone, Debug, load, has, secrets, set | ha_keys holds ordered values privately, exposes names for Debug, updates memory before write completion |
| keys::write_line, scrub | ha_write and ha_redactions own replacement order. The host performs file operations |
| INLINE_ENTRIES | HA_INLINE |
| Block (id, kind, lang, body), markdown_to_blocks | ha_blocks owns ordered blocks |
| Entry (id, kind, busy, title, status, model, link, image, blocks), Approval (id, tool, summary, detail), ModelChoice (id, label, provider, available) | ha_session owns transcript, pending approval, model snapshot and availability |
| Options (config_dir, cwd), Default, offline | host supplies environment, offline path defaults and configuration to ha_init |
| HarnessData::new, Default, Clone, push_background_notice, retired_count, entry_count, active_model, entry_models | ha_session owns queue, notices, retirement and projections. ha_access controls lock acquisition and release across clones |
| CallHandler::call, poll_changed | ha_session processes action sequence and clears wake state |
| terminal_contract_path, terminal_links | host path and generated module. Cargo build and interactive main are host boundaries |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples. Run ./check.sh build to build K
without RUST_TREE. The integration gate additionally uses Cargo, rustup,
Python 3, clang and Node.js. The generated inputs are in oracle/vectors.txt.

The ha_key_io driver sequences environment and file requests and
ha_key_error formats failed completions. ha_redactions applies the
ordered replacements. ha_access selects mutex acquire and release,
ha_models filters history and ha_image_path creates the PNG filename.

## Scaffolding

The adapter provides public shapes, environment and file access, storage
loans, retry, locking and conversion to terminal values. ha_update, ha_has
and ha_list own the sorted key store. ha_png emits a standalone RGB image.
ha_complete consumes the result of a requested image or key write.

The Rust reference and benchmark total 479 lines. The adapter totals 748 Rust
lines. The shell, Python, Node and K test helpers total 724 lines. All of
these counts exclude generated vectors and bindings.

## Mutation replay

Run the following from the crate root for each implementation file,
substituting its name for FILE. The command builds the joined K and runs
the committed vectors and private tests in the temporary copy. The full
check also regenerates the vectors and runs three native arms.

```sh
kmutate FILE.lsrk --root . --run 'python3 oracle/replay.py' --max MAX --seed 2 --out "$TMPDIR/FILE.tsv"
```

MAX is every condition and arithmetic fault kmutate can seed in the file
plus 30 constants. The resulting samples, one per implementation file,
are kept under oracle/kmutate. They were taken before the tests that now
refuse their survivors. To reapply every survivor and timeout to the
current source, run `python3 oracle/recheck.py oracle/kmutate/*.tsv`.
It finds each fault again by class, line and text, so it does not depend
on the seed. It exits nonzero when a fault still passes and
mutation-survivors.tsv gives no reason the changed program is the same
program. Its last output is oracle/rechecked.tsv. A Node time limit
refuses a nonterminating mutant. The vendored base, libm and Markdown
files are shared copies and are not mutated here.

All seven samples and the recheck in oracle/rechecked.tsv ran under
compiler 335a4d45.

## Adapter calls (R9)

The check compiles a second copy of the adapter whose generated bindings
report each K return. `oracle/calls.tsv` lists every adapter entry with the
K functions it must reach. It can also give a Rust substitute and a branch
label. Run under the Rust-derived vectors and the unchanged Rust suites,
the copy must meet three rules:
- every invocation of every entry returns from one of its own K functions;
- each substitute gives the same vectors and is reported on every
  invocation;
- each entry, and each labelled branch, is run with every K return inside
  it replaced by another answer K gave in the run. How it reacts must equal
  its row in `oracle/dependence.tsv`:
  - `swap:answer`: the answers change and the run exits normally. This is
    the strong class. An entry that calls K and then returns another
    answer cannot show it.
  - `swap:panic`: the adapter crashes. The first four returns that take
    another answer are then replaced one at a time, and
    `swap:panic;one:answer` records that one of them alone changed the
    answer. Plain `swap:panic` is weak: an adapter that decodes K's answer
    and then returns another one crashes the same way.
  - `constant;...`: K gave one answer only, so its bytes are altered
    instead. `unseen;...`: K's answers differed, but only in state that
    nothing shows. The suffix records the reaction to altered bytes.

  The table is a ratchet. A change to an adapter entry that changes its
  class fails the check, until the row is changed with a reason in the
  commit.

Lines of `oracle/vectors.txt` that start with `#adapter` are printed only
through the adapter. The K replay and the K tests skip them. They make an
answer visible that the vectors otherwise only assert, so that an answer
swap changes the output.

## Mutation inputs

`oracle/kmutate/inputs.tsv` names, for each sample, the compiler it ran
under and the SHA-256 of everything its replay read: the K file, the joined
and vendored files, `oracle/test.lsrk`, `oracle/edges.lsrk`, the lines of
`oracle/vectors.txt` the K replay runs, and `oracle/replay.py`. The check
refuses a sample whose inputs have changed since.

## Archived checkout

Set LASER_PIN or K_PIN from the compiler environment. Run `./check.sh`
with the pinned Rust tree. The check compares freshly harvested vectors
with oracle/vectors.txt. All generated files including evidence.json
and vectors.txt go under `$CARGO_TARGET_DIR/app-harness-terminal/`.
Copy those files back only after reviewing a deliberate refresh.
The check never rewrites this checkout. `./check.sh build` needs no
Rust tree or Cargo artifact. `./check.sh bench` measures peak child RSS
in KiB with Python resource usage and prints paired elapsed times.

The public adapters check lengths before conversion to u32. The ABI
also checks each slice length. An out-of-range count fails explicitly
at the adapter boundary. The standalone limits test exercises the last
representable count and the first rejected one without allocating 4 GiB.
The native, sanitizer, Pilot and Wasm runs use the normal compiler output.
Afterwards oracle/trace.py adds counters to a separate copy of the
generated C test unit and checks that every application K function ran.
This measures function entry and does not establish full branch coverage.
