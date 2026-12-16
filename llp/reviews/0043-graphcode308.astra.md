# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode308.txt, SHA-256 3a9dd02200faf4351a2f931b877cf5d6b78e6aef9af9bf2de2ad39a36d380252

**No confirmed correctness blocker from the supplied packet.** This is a static review, without execution or ratification.

### Ownership

The revised reverse propagation handles shared copies and named descendants correctly. Child-first release, exact view identity and the scope floor address the principal risks around unnamed ancestors. Nested control retains enclosing loans through the complete statement, including loop proofs and guards. The stated restriction on IR movement makes the binder-relative boundaries credible.

**Medium risk — possible false rejection.** Temporary cleanup recognizes a direct `SliceLen` binding, but the packet does not establish that lowering always materializes a nested length expression separately. Test this case using the supplied `Pair` definition.

```text
fn probe()->u32:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_mut_slice().take_mut(2)
  let p=Pair(right:v.take(1).len+1,left:0)
  a[0]=7
  return p.right
```

Expected result is 2. If the anonymous child survives inside the binary expression, `release_chain` will retain `v` because a child lock remains. The minimal fix would be to materialize the temporary length read before composing the binary expression. Confirm the lowered shape first.

### Evaluation order

Immediate typed captures correctly preserve written order for permutations. Add a regression where the first initializer edits storage, the second traps and the caller observes the earlier edit. Existing tests establish capture and trap precedence separately.

Also compare declaration-order and permuted constructors with equivalent effects after an imported field reorder. They exercise different lowering paths.

### Rust comparison

The 7,800 comparisons establish formatting agreement on the tested corpus. The median ratio indicates K took 25% longer despite Rust bearing scratch and result-copy costs. The range crossing parity establishes little about uncertainty.

Measure optimized equivalent Rust and shipping Rust separately, with matched output ownership, allocation accounting, randomized paired runs and confidence intervals. Profile K’s formatting loop for redundant bounds checks, repeated capacity checks and intermediate copies. Prove capacity once where possible, write directly into reserved storage, and preserve checked arithmetic, failure ordering and observable writes. Keep Rust in place pending workload-specific parity evidence.
