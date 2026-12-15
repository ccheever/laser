# Borrowed records at the K export boundary

**Type** RFC under [the game/2d port study](research.md)

**Status** Draft for the compiler team, local to the experiment

**Date** 2026-12-15

## Problem

An export can receive a glyph table and a kerning table as separate
slices. A public record containing either slice fails the record field
check. An exported Arena compiles to C on native and fails on Wasm.
[Reproducers](BLOCKERS.md) cover both. A label in this port can cause
the adapter to allocate two temporary word arrays even when the font
has remained unchanged for every label in the view.

## Proposal

Allow a read-only slice field in an explicitly borrowed public record.
Keep the lifetime to one call. Lower a field to the same pointer and
element count as a separate slice parameter. Use a raw byte offset into
linear memory on Wasm. Verify the entire range and alignment before any
write. Treat two fields referencing the same read-only region as aliases.
Reject overlap with exclusive output, even across records.

Do not allow a borrowed record to be returned, stored in a retained owner
or copied into an arena. Require an explicit copy to escape. The producer
that owns the prepared table handles publication and release. A view
cannot manufacture a renderer token. Keep persistent stores behind
separate checked owner operations with generation checks.

## Acceptance

- Round-trip empty, one-row and shared tables on Native, forced checks,
  Pilot and Wasm. Check output against the existing layout vectors.
- Reject misaligned or out-of-range input, overlapping output and stale
  or escaping references. Observe no writes on rejection. Exercise
  release, reuse, cancellation and a trap before publication.
- Compare separate slices with the grouped view on the same prepared
  storage. Record marshaling time, temporary bytes, total layout time
  and release cost across many labels and one edit. Attribute savings
  from persisting wire rows separately from savings due to syntax.
- Keep the current separate parameters if the proof or ABI cannot
  preserve these guarantees. Persisting the prepared representation
  alone is a useful independent experiment.

This proposal does not require a language change to run this port.
No compiler changes or design reviews were made in the lane.
