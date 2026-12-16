# Paragraph editing

The edit group covers the four paths in [coverage.csv](coverage.csv).
The [engine plan](../PLAN.md) supplies the frozen types, Unicode tables,
base operations, layout units and dependency adapters. The join order is
in join.txt and native.txt. The source rows are partial at rung 3.

## Interface and ownership

| Rust surface | K counterpart | Owner and publication |
| --- | --- | --- |
| EditReceipt { range, new_text, epoch } | TeEditReceipt and TeEditCache.begin | The caller lends a validated replacement for one edit. Epoch is a u64. |
| EditError::{StaleEpoch, InvalidRange, Layout} | te_edit_admit and TeEditCache.refuse | K checks epoch before range. The preparation provider supplies the layout refusal. |
| ReflowMetrics | TeReflowMetrics | The cache counts scalars, shape replies, revisited lines and new lines over retries. |
| ParagraphState | TeParagraphState in TeEditCache | One session owns the accepted generation, candidate, snapshots, shape tickets and core leases. |
| ParagraphState::new, with_items | TeEditCache.open, te_edit_build, TeEditSource.collect | The caller supplies items, styles, settings and provider handles. The session saves the first layout and commits its rows. |
| ParagraphState::set_balance | TeEditCache.balance and policy | K decides whether to lay out again. The adapter holds the policy callback and requests selection. |
| ParagraphState::text, epoch, lines | TeEditCache.snapshot and epoch, TeEditCache.place and commit | K owns bytes and cache rows. Rust lends contiguous text and Line projections. |
| ParagraphState::apply, apply_in_environment | te_paragraph_state_apply_in_environment and TeEditCache.begin through commit | apply omits the revision. K chooses edges, windows, retries, convergence and replacement. The environment lends shape and exclusion services. |
| StyledSource::new | TeEditSource.collect | The session owns ranges, style values, marker identities and atomic payloads. Layout lends private authored decimal values by ID. |
| StyledSource::apply, insertion_split | TeEditSource.stage and finish, te_edit_splice and te_source_split | A second bank holds pending ordered pieces through publication or refusal. |
| StyledSource::window | TeEditSource.window and te_edit_project | K orders and clips item calls. Items derives empty boxes and virtual scalars. |

TeEditProfile stores searchable projections of the immutable data for
each preparation. The cache acquires each saved line's hold and reports
final releases through reclaim. The adapter retains the Rust Prepared
objects until those releases. It drives preparation, selection and the
typed projections described in [NOTES.md](NOTES.md). K cannot yet lend
the required views or receive full native-size paragraphs.

## Reproduction

Set LASER, LASER_PIN, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE as in PORTING.md. Run `./check.sh` here for stock capture,
three K builds, Lean, wasm32 replay, the integrated Cargo suites, fault
controls and the combined engine's four inline cases. The check compares
the captured bytes with oracle/vectors and verifies the recorded sweep
inputs. A fresh scratch directory reruns all 29 fixed faults. Run
`./check.sh bench` to rebuild both release versions and time the 500 and
4,000 append test. See [research.md](research.md) for results and limits.

To repeat the wider sweeps, set TMPDIR to an existing absolute scratch
directory with kmutate on PATH. Pass only changed executable files to
oracle/sweep.py and owner names to oracle/owner_sweep.py. The full set is

```sh
python3 oracle/sweep.py edit.lsrk source.lsrk pieces.lsrk profile.lsrk driver.lsrk placement.lsrk storage.lsrk
python3 oracle/owner_sweep.py source profile
python3 oracle/owner_fast.py cache
python3 oracle/edges.py
python3 oracle/owner_edges.py source profile cache
python3 oracle/verify_sweeps.py
```

Local production K has 1,211 lines. The five handwritten Rust adapter
files have 971 lines. The other local harness files have 2,635 lines
including check.sh, Python, test Rust and K fixtures. Counts use wc -l.
They exclude the engine harness, generated bindings and reused fragments
from the engine's flow and bidi adapters and the stock CountShapes shim.
Only the four original files count toward coverage.
