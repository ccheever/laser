# Paragraph editing

The edit group owns Exact3 LLP 1186 E9. The Rust pin and shared record IDs
come from [the engine plan](../PLAN.md). Production paths are relative to
this directory in join.txt. The engine provides the schema, Unicode tables,
base UTF-8 operations, layout units and dependency adapters.

## Interface and ownership plan

| Rust surface | K counterpart | Owner and publication |
| --- | --- | --- |
| EditReceipt { range, new_text, epoch } | TeEditReceipt { start, end, new_text, epoch } | Caller lends the UTF-8 replacement for one edit. Epoch is a u64. |
| EditError::{StaleEpoch, InvalidRange, Layout} | TeEditError { tag, refusal }, te_edit_admit | K checks epoch before range. The preparation provider returns the layout refusal. |
| ReflowMetrics | TeReflowMetrics | K accumulates existing_cp_in_windows, new_cp_in_windows, runs_reshaped, existing_lines_revisited and new_lines_emitted over retries. |
| ParagraphState | TeParagraphState | One session owns the accepted generation and a private candidate. The adapter exposes Rust views and translates provider IDs. |
| ParagraphState::new, with_items | te_edit_build, TeEditSource | The caller supplies style, settings and provider handles. Build publishes text and lines only after layout succeeds. |
| ParagraphState::set_balance | te_edit_balance | The paragraph retains the policy ID. The selection provider evaluates it without exclusions. |
| ParagraphState::text, epoch, lines | TeParagraphState.text, .epoch, .lines | Borrow the current generation. The Rust ABI requires contiguous text and line views. |
| ParagraphState::apply, apply_in_environment | te_paragraph_state_apply_in_environment | apply supplies the absent revision. K chooses the window, retries, convergence and replacement. The environment lends shape and exclusion services. |
| source::StyledSource::new | te_edit_collect | The edit owner records source ranges, styles and marker identities. The caller supplies opaque layout payloads. |
| StyledSource::apply, insertion_split | te_edit_splice, te_source_split | A candidate owns the ordered pieces until commit or cancellation. |
| StyledSource::window | te_edit_window, te_clip_piece | K orders and clips the calls. Items derives empty boxes and virtual scalars. |

## Check

Supply LASER, LASER_PIN, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE as in PORTING.md. Run `./check.sh` here for the Rust oracle,
three K builds, Lean, wasm32 and stock versus integrated Cargo suites.
Run `./check.sh bench` for paired elapsed times and process peak RSS on the
500 and 4,000 append test in release mode. Alternate order after warmup.
Compare the same assertions and report raw samples without a speed claim.

At intake, only the six functions in oracle/native.txt replace Rust.
Rust owns both collections, preparation, convergence and publication.
The inherited group harness and adapter are 218 and 28 lines respectively.
See coverage.csv for the current boundary. Counts use the lead's inventory
convention, including the empty line after a terminal newline.
