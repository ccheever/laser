# Positioned layout and fragment publication

Run `./check.sh` here with the environment documented by the parent
crate. `./check.sh replay` runs the compressed fixture on all three
compiler arms. `./check.sh mutate` compares all results on Wasm.
The full check records scratch Rust workspaces and requires exact
agreement with the committed input and result pairs.

| Rust surface | K entry |
|---|---|
| PositionedBox::new, new_with_clearance | lb_positioned_box_new_with_clearance, with a zero clearance for new |
| PositionedBox::step, PositionedStep | lb_positioned_box_step and lb_p_intrinsic |
| Static container and offset | lb_static_container, lb_p_offset, lb_abspos_alignment_shift |
| seeded_static_entry | lb_seeded_static_entry |
| place_positioned | lb_place_positioned |
| position_step | lb_position_step |
| publish | lb_publish and lb_p_scroll |

K resolves physical lengths, credits and padding, computes each fixed
axis and owns the request or placement decision. Inline offers and
static offsets use the layout API implementation. The normalized
intrinsic question uses the API dependency and hint projection.
The caller supplies the epoch, environment, solver and fragment handle.

A frame retains the active box and both queues. K decides whether to
continue, export, construct or publish. Publication suspends on the
pending line store. It transfers the child list to the graph only when
a line reply is available. K computes the collapse, end strut, proof,
scroll geometry and release action. The frame supplies the overflow
fold, intrinsic contribution and vertical reconstruction services.
The Rust adapter applies graph inserts and releases, transfers the
actual queue entries, and retains a root awaiting release work.
No counter or collection capacity limit is imposed on those stores
by the single-turn exchange.

The two assigned integration suites are exercised with their original
test sources. The case report distinguishes direct position calls from
cold solver cases calling the geometry dependency. The latter are
captured again, checked against the geometry fixture and replayed
independently. The supplemental matrix drives the original Rust private
methods with all writing modes and includes length diagnostics, vertical
forwarding and feature omissions.

The Rust projection and forwarding files total 313 lines. The remaining
position oracle has 456 source lines. The shared packet helpers under
the parent oracle account for 210 further lines. None counts toward K
ownership.
