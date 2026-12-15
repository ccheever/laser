# Response to the independent game/host audit

The audit reviewed c1d03708. The changes here address its eight findings.
[coverage.csv](coverage.csv) accounts for five complete sources, two partial
sources, two untouched platform files and nine replayed tests. Rung 3
applies to the covered work in 16 files. Independent confirmation is
reserved for the coordinator.

## 1. Four accepted mutations

Added the following requests to the independent Rust answering pass in
oracle/vectors.rs. Regeneration must match both oracle/vectors.gz and
oracle/embedded.lsrk. oracle/mutate.py introduces each fault separately
and requires a failing replay test. The additional integrated checks use
the public Rust API against the same archive with one fault at a time.

| Seed | Added input and expected answer | Integrated probe |
| --- | --- | --- |
| m04 | Empty word between the origin prefix and terminator gives Device at byte 9 | empty_origin |
| m07 | Gain 65 is refused and a loss can still take the reserved slot | only_loss_can_use_last_slot |
| m10 | Zero depth at the first positive w above the cutoff remains visible | near_plane_is_visible |
| m11 | An infinite inset in any of four positions fails validation | infinite_inset |

The replay also includes adjacent threshold bit patterns, nonfinite
and negative insets, invalid legacy focus, a thin viewport and a
released sample held across a stopped run.

## 2. Checkout isolation

check.sh locates the crate by its own path, reads RUST_TREE and uses
the configured tools and caches. Each invocation gets a fresh directory
under CARGO_TARGET_DIR. It writes evidence only beside the invoking
script. No check sources a machine-specific setup file. The K-only
command `bash check.sh k` consumes the committed K, including the 48
replay groups. It needs no Exact3 checkout or generated Rust binding
as input. The full command rebuilds the answers and compares the files.

## 3. Rust toolchain, profiles and evidence

The driver selects the toolchain named in RUST_TREE/rust-toolchain.toml.
Private workspaces copy that file and the game workspace's full profile
section, including dev optimization level 1, release overflow checks
and one codegen unit. The driver compares cargo and rustc versions.
oracle/evidence.py checks the profile text and toolchain files, uses
separate per-package logs and matches test names and outcomes. Rust
linking uses Cargo's JSON artifact paths. No test binary path pattern
is needed.

## 4. Record ownership

K now selects the identity in gh_field_key, decides whether the writer
runs in gh_changed, and invalidates the identity in gh_whole. The adapter
drops the previous S only when K invalidates it. This preserves the
original immediate release. Keeping S alive across whole would change
destructor timing. The whole_forces_same_fields probe checks release,
skipping and republication. Both test_gh_identity and the integrated
m09 mutation detect a missing invalidation.

The record.rs row is partial. Rust still holds S, invokes its PartialEq
and drop, and calls the writer. K owns staging, logical capacity, refusal,
identity transitions, sequence and output commit. lib.rs stays partial.
Unused frame layouts were removed. Frame and timing types, registration,
world dispatch and GPU reexports stay Rust. All Rust test files are
replayed, including the three with earlier K restatements.

## 5. Callback unwind

Before the adapter change, retry_after_callback_unwind passed on stock
Rust and failed on the integrated queue. After the tick panic the observed
Rc count was 1 and the expected count was 2. Delivery now guards device
loans until K releases the prefix. Its destructor restores every moved
object on refusal, fixture early return, tick panic or stop panic. The
probe checks occupancy, reference ownership, physical release, retry
order and counts on both builds. A callback returning Err still poisons
the queue as before.

## 6. Five gaps in integrated coverage

oracle/adapter/probes.rs supplements the unchanged host and mount suites.
oracle/adapter/mutations.py relinks the same Rust client against nine
separate mutated K archives. Each expected assertion must fail in its
named test. Build failures do not count. In addition to the four cases
above this checks m05 tier_edge, m08 old_envelope_refuses_focus, m09
whole_forces_same_fields, m12 two_pixel_floor and m14
stopped_run_keeps_release. For m14 the equivalent fault clears the
release byte on the new in-place compaction path. Run
`bash check.sh integrated` to repeat these checks independently.

## 7. Wasm stack

gh_keep slides live rows and post bytes forward in physical order and
remaps delivery indices with a 65-byte table. It no longer allocates
a second 66,916-byte queue. oracle/stack.lsrk and oracle/stack.mjs
exercise overlapping compaction of a 65,535-byte post on the default
Wasm stack. The combined fixture suite uses a 4 MiB stack because
its callers allocate large test buffers. README.md records the linker
arguments. Both runners check the result byte as well as status.

## 8. Library identity, Lean and ABI limits

- The adapter links libapi.a from the verified native API build.
  prepare.py generates no K. The existing Rust mutation fixture supplies
  alternate limits, rounding bias and elapsed periods to shared K helpers.
- The API has 172/382 Lean approvals and 210 residual sites. The suite
  has 610/1034 and 424 residual on each target. Residual runtime checks
  remain enabled.
- Inline event words and adapter slot IDs are separate conventions.
  gh_free_slot returns 65 for an out-of-range identity. gh_peek returns
  tag 4 for a missing row. test_gh_payload_mode checks both plus the
  maximum admission limit. The queue size and matrix length remain typed
  caller preconditions. Short buffers can trap.
- The pan test binds its 0.1 step to a typed f32 local. check.sh rejects
  duplicate top-level names after joining sources.

The earlier benchmark is historical. This response makes no speed
or memory parity claim. See [evidence.json](evidence.json) for the
rerun counts and [research.md](research.md) for limitations.

## Reproduction

I exported the crate alone from commit 8f56a85b into a fresh directory
and invoked its script from elsewhere. With RUST_TREE, KPORT and lane
variables unset, the K-only check passed all 78 tests and the small-stack
probe. The full run used new build and compiler-cache directories, an
initial RUSTUP_TOOLCHAIN of 1.93.1, the reference RUST_TREE and explicit
pin variables. Both Rust builds selected 1.100.1. The full check caught
51 K mutations and nine integrated mutations. Its evidence.json matched
the original rerun byte for byte.
