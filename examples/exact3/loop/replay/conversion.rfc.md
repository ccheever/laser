# A checked conversion for ceiling growth

**Type:** RFC
**Status:** Draft
**Systems:** Language, Verification
**Author:** Codex
**Date:** 2026-12-15

In the [replay study](research.md), the integer growth is the ceiling
of a nonnegative, bounded duration minus an integer limit. K currently
has i64_to_f64. The reverse spelling produces LSR0102. Projection
decodes the exponent and significand, truncates the positive number
and compares it with the round trip to decide whether to add one.

Consider a checked finite f64 to i64 truncation with a success flag
and one edit destination. It would leave the destination unchanged on
failure. Reject infinities, NaNs and truncated values outside signed
64-bit range before any machine conversion. Both zeros yield zero.
Accept the negative endpoint and reject the positive 2^63 endpoint.
This would allow the existing explicit growth check and avoid a
second handwritten IEEE decoder. It must not imply wrapping, saturation
or unproved absence of traps.

Before adoption, compare the endpoint neighbours, both zeros, finite
subnormals, fractional signs and special values on every arm, including
Wasm. Check the no-allocation and checked-failure contracts and measure
against the current bit decomposition. This proposal is unreviewed.
