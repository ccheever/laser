# Playback and staging

A pair references immutable clock values owned by the clips provider.
The current endpoint is selected for phase one and for a just-created
pair. A previous row can move even after the current clip has stopped.
That difference keeps the phase in the sampling key until the next tick.
The native bridge assigns temporary row numbers using FrameClips value
equality. It reads provider motion flags and returns the endpoint K
selects. The Rust test modules are unchanged.

The observer executes both private test builders with the original
clock methods. It records 434 pairs, including the change of clip and
the new fade. For each pair it records five phases, advancing time,
rewinding, restart and a repeated tick. All motion queries are compared
with those of the borrowed Rust rows. The final repeated-tick test uses
three distinct IDs so an overwritten earlier endpoint cannot go unnoticed.

The affine palette observer feeds the original encoder 13 matrices of
raw finite and nonfinite words and varies the destination length. The
checks include capacity for only part of a matrix, exact fits and spare
storage. K writes only complete 48-byte rows in little-endian order.
