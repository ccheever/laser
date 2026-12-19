# LLP 0043.043.000, Returning one borrowed window — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewcode190.txt, SHA-256 15f24174a2f6f1ea3ed2256c33e42273fcd5ddd82ed403678f1448b81f66ab6f

**Disposition — request changes for Beam `with` before landing.** The ordinary call path looks sound for the scoped feature. I found two issues in the alternate path by inspection.

### 1. High — `with` bypasses formal argument resolution

The supplied `WithLock` lowering walks arguments in source order using `sig_params.get(i)`. It neither resolves labels nor checks total arity in the shown path. `Projections::check_with` compares two positions derived from that same ordering, so it cannot detect disagreement.

```beam
fn pick(in a: Slice[u8], project in b: Slice[u8])
    -> Slice[u8] { return b }

with y=pick(b:x,a:z) { return y.get(0) }
```

With distinct buffers, this can select and lock `z` instead of `x`. If reordered labels are forbidden, this must be diagnosed. Also test a projected first parameter with a missing second argument. Reuse ordinary call resolution before determining the root.

### 2. Medium — temporary loans survive `with`

```beam
fn id(project in a: Slice[u8]) -> Slice[u8] { return a }

fn get(inout x: MutSlice[u8]) -> u8 {
  with y=id(a:id(a:x)) { let n=y.get(0) }
  x.set(0,5)
  return x.get(0)
}
```

The inner call installs `x → temporary` before `WithLock`. Recursive initializer checking inherits that lock below its cleanup floor. The explicit lock is popped after the body, but nothing releases the inner temporary. Expect a spurious `LSR1003`. Release initializer temporaries at their appropriate endpoints while preserving inherited named loans.

### Remaining risks

- Ordinary attachment precedes cleanup, and reverse last-use propagation covers aliases and projected calls. Add a warm mutation switching both the declared root and return expression between equally typed parameters while leaving the caller unchanged.
- Lean and Pilot agree on the shown successful length path. Exercise opaque calls, exhausted variable packs, nested `with` initializers and mixed ROM/local arguments under trace replay. Verify unique scheduled site IDs and retained havoc where appropriate.
- `returns_window()` duplicates a weaker recognition predicate than `Projections::check`. Keep its validated-IR precondition explicit.

### Performance

The two fewer residual checks establish a proof benefit. They do not establish a speedup. The width consumer also changes from a 16-bit load to a byte load relative to the original decoder. Compare identical loads, inlining, fuel accounting and optimized assembly against equivalent and shipping Rust. Record paired uncertainty and memory costs. The reported 7–10% deficit supports continued experimentation with Rust retained.

Static review only, using the supplied evidence.
