# LLP 0038, Isolating run sequences — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.006 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Sequence.hRdBA3/panel/sequence.txt, SHA-256 f6e4f9261bf2b85058a353fb375a21367265e0d3c6d80e81a256503185543c2c

Nothing was run; these findings come from reading the material.

**Verdicts:** research addition: **revise**. Port: **keep** as an experiment, not a replacement. RFC 0038.006: **revise**. Candidate rewrite: **defer**.

## Port

Traced against `shipping.rs`, the classes, increments and per-phase charges agree for L/R/AL `initial` and L/R `eos`. I found no reachable Unicode divergence.

1. **`eos` is unvalidated.** `apply` gates only `initial`. A neutral `eos` leaves the trailing span unresolved, so output panics via `seq_bad` or silently inherits the previous class; shipping fills `embed`. AL `eos` resolves as R, because `seq_strong` maps AL and `as_strong` doesn't. Route non-L/R `eos` to `reference` and test all 23 classes.
2. **Bracket flags use the pre-W class.** Shipping tests post-W `ON`, which is equal only if every bracket is ON. Test by scanning all scalars, and const-assert `BC_* == C as u32`.
3. **`sequence_partial_state_is_private_until_output` is vacuous.** Its last assertion compares immutable `chars`, and nothing is checked past cut 3. Assert that a cut lands mid-output and count frees on drop.
4. **Safety claim.** `no_trap` covers the kernel only; the adapter adds panics shipping lacked.
5. **Coverage.** Add LRI/FSI and exhaustive class strings up to length 6.

## Comparisons

- **Ship:** K's wins (8/12 section) belong to the redesign, since aligned Rust beats K 12/12 (+24–43%). Parity fails:
  - short, isolates and chain regress in section (+31–68%) and stay slower or open in public/scheduled (+7–15%);
  - prepare has 2 slower and 9 open, and full has 6 open;
  - prepare/terminators (+9.7% vs ship, −4.7% vs prior) is inherited from earlier ports.
- **Equivalent Rust:** both controls skip K's state validation, and `forced` is absent from `blocks.py` and the tables, so the gap is unattributed. Add `forced` and a Rust control returning `Err` on the same checks.
  - The bulk gap survives the ABI (terminators/spaces +46%), so it is kernel codegen.
  - The small-group gap is the call boundary (short +40% vs aligned, +7% vs abi).
- **Memory:** the future grows from 1056 to 1432 B, and section peak rises by up to 12,992 B.

**Faster with the same guarantees:**
- Use one exported entry spanning phases (one call, not four).
- Share one paragraph scratch with sequence offsets.
- Use per-phase loops with range-derived bounds.
- With no openers, charge the BRACKETS ticks in the adapter.
- Try `invariant depth<=63` instead of `seq_push`.

## RFC 0038.006

The candidate reads as a faithful rewrite (six chains, nine→seven levels, −6 lines) but cannot compile yet. Keep it as the byte-identity fixture. Before adopting the shorthand:

- **One desugaring pre-pass.** Share it across `program_lines`, native-import and owner paths, and run it before `has_else` is computed. `has_else` requires `t[0]=="if"`, so a header-level implementation would split `else if a and s[i]>0:` followed by `else:` into guards and mis-attach the `else`. Test that against nested Beam.
- **Hoisted reads.** `__k…cond` temporaries must land inside the synthesized `else`.
- **Source maps.** `SourceMap::new` sees synthesized rows; specify the column and origin of the synthetic `:`.
- **Limit.** About 63 flat alternatives hit "block nesting exceeds 64"; give a chain diagnostic at the head line.
- **Attachment tests.** Cover chains inside `match` arms (`arm_depths`) and `else if` after `while`/`for`; update `rejection.rs`.
- **Scope.** "Compact reader" should mean all layouts. Three of six uses are phase dispatch, so state why multi-variant `match` is out of scope.
