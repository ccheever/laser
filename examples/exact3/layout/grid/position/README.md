# Positioned grid items

The parent frame keeps GdPositioned and the associated node and
constraint space until it receives the child's reply. The table shows
the private interface. [Coverage](coverage.csv) records its status.

| Rust entry | K counterpart | Owner |
|---|---|---|
| Axis::room, Axis::offset | gd_position_room, gd_position_shift | K applies the inset and margin rules with LayoutUnit saturation after each operation. |
| Positioned::new | gd_position_box, gd_position_axes, gd_position_offer | K chooses the containing block, applies clearance credit, builds both axes and requests ratio resolution or stretch. |
| Positioned::needs_intrinsic | gd_position_intrinsic | K chooses the question for automatic inline sizing. |
| Positioned::shrink | gd_position_shrink | K clamps the inline offer to the child's intrinsic limits. |
| Positioned::static_entry | gd_position_static | K serializes the static rectangle and physical alignment tags. |
| Positioned::offset | gd_position_offset | K translates the final size into the parent's coordinates and selects static offsets. |

The enclosing job retains all fragments. The positioned draft holds
values only. Its two logical axes live until the child reply. Borrowed
style, calculation and out-of-flow records remain in the layout API.
An error while constructing a draft discards its values before the
caller can publish a child.

Run `./check.sh` here for the Lean release library, Rust harness,
three execution arms, Wasm vector replay and fixed mutations.
`./check.sh compare` checks the adapter alone. The fixture records
constraint spaces, static entries, intrinsic decisions and final
offsets for each original and forwarded child. Each K draft holds
48 signed words in one frame slot. The layout API resolves lengths,
applies the ratio transfer, clamps stretch and handles the static
offsets that K selects. K chooses the logical and physical axes and
issues each request. The typed adapter retains the inherited entry
and containing block.

The section benchmark uses 128 layouts of 16 positioned children per
sample. Run `./check.sh bench` here and `./check.sh joined-bench` in
the parent for the paired comparison. See [results](../research.md).
The direct and forwarded fixture covers the spaces and offsets. The
preferred-ratio transfer branch has additional K checks with either
opposite inset missing, both missing and both specified.
