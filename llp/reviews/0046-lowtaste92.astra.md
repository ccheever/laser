# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowtaste92.txt, SHA-256 7e50f85cdeb8584babfeccc07264616a5b69d22774d4d21249802a08500e7796

## First impression

I’d enjoy writing a small kernel in this language. I’d be reluctant to maintain the solver. The instruction stream is refreshingly honest, but too much of the reasoning that makes it correct lives in my head or in the compiler’s implementation.

## Ranked friction and risk

**1. The boundary is harder to understand than the loop.** `rows values = w1 / 2` looks like a useful description of layout. In fact, binding checks the original extents even on early exits. Portable `gather` returns `ALL` for a length mismatch, while the trial binder fails. The public caller checks lengths first. I have to read all three to understand which behavior a caller can observe. Two methods with identical machine signatures and incompatible column lengths make this particularly consequential.

**2. Register choreography obscures the algorithm.** In `solve`, `x13` successively carries the previous result, accumulated bits, a handler target and its loaded value. `v0.d[1]` temporarily becomes the accumulator. I can follow it, but reviewing a change requires reconstructing the live state at every join. The draft describes typed label contracts. I can’t see them in these examples.

**3. Everyday edits depend on obscure spelling rules.** The row checker accepts a self-`lsr #0` on the count register as normalization. It rejects other writes, and even an address addition with the destination equal to the index. I’d expect an innocuous register-saving edit to become a debugging excursion. Likewise, `lsl #1` for a `u64` column is correct only because I’m counting four-word graph rows in words.

**4. Failure results need scrutiny.** A valid one-row gather with link zero and `values[0] == ALL` returns the same value as malformed input. That ambiguity already exists in portable K.

## Preserve

Keep executable K, explicit physical bindings, exact instruction order, validation tied to immutable inputs, and separate checks of logical stride and actual byte footprint. The partial-row regression demonstrates why that distinction matters.

## Performance judgment

The reported 21.8–22.7% gain against original Rust rebuild coexists with a 3.0–3.7% loss against matched Rust and an 11.5–13.1% loss against specialized Rust. Shipping consumer costs remain unresolved.

My first hypothesis would be to park `passes` and `diff` in vector lanes across the handler loop, freeing scalar registers to keep the accumulator live and eliminate per-edge lane transfers. Then measure compact results through real consumers against equally optimized and shipping Rust, charging validation, dispatch, lookups and retained memory. Neither win is established.
