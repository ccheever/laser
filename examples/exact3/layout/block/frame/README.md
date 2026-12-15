# Block frames

The K dispatch function is `lb_block_frame_call`. It reads 24 little-endian
words and clears and fills 16 result words. A short view or unknown operation
returns false. A layout refusal is a successful exchange with a refusal
action. Calls can borrow one frame and the indicated slot on its stack.
The adapter keeps typed arena handles, function pointers, text checkpoints
and answer variants in the job's Rust objects. K selects which loans to
acquire, keep across a suspension, transfer to the caller or retire.

| Request | Work |
|---|---|
| 0–6 | Baseline, initial question, factory, text checkpoint, omitted rule, frame queries and child percentage basis |
| 7–9 | Placement, overflow fold, first and last baselines |
| 10–16 | Admit or refuse space, start layout, import exclusions, choose a leaf question, finish height and choose alignment or publication |
| 17–24 | Contents walk, static placement, alignment, open a line, bump a cursor, route the next child, set block flags, derive its static position |
| 25–30 | Select one phase or bubble, dispatch reply, recycle, charge, account for work, retire remaining references |
| 31–33 | Intern exclusions, choose the solver and question, decide whether to resume |
| 34–35 | Vendored layout API fixed measurements and keyword admission for the case that finishes outside the block solver |

Factory choices 0 through 6 select registration, the full frame, no places,
no inline, measured leaves, measured with alignment and measured with
alignment plus export. A pending descendant is forwarded before the next
phase. During release the frame returns one child at a time and finally
hands off the root. Dropping the frame early queues the remaining children
with the arena and releases any retained root, exclusions and lines.

Run `./frame/check.sh` from the crate directory. It records the stock suite
and supplemental Rust probes, compares the compressed fixture, runs the K
replay with three execution modes, checks two Wasm builds, injects named
faults and links the native solver. It verifies crossings per assigned test
and repeats selected stock and native tests with individual adapter entries
disabled. Only this group's driver installs the two additional API hooks.
The pinned Rust tree and the Rust test bodies stay unchanged.

The K registration in [shared/alignment.lsrk](../shared/alignment.lsrk)
replaces the alignment pointer on the measured frame. Factory operation 2
returns the tag in word 3. Recycle operation 27 returns it in word 1.
The frame forwards that value to K for in-flow and positioned children.
Text, lookahead and font integrations keep their host entry points.
