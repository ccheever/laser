# LLP 0049.017, Composing checked operations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/structures148.txt, SHA-256 dc06cd9f11f70dd678f41c82e4ee108ce9e30cfdc591bf6b333f15831835ae43

The LLP assumes that extraction, separate verification, storage transfer and machine selection should share a boundary. The evidence supports a weaker conclusion. They need a checkable account of how their boundaries correspond. Forcing them to coincide may explain some of the cost.

I propose five experiments. Each retains the executable specification and the existing public ABI. Each starts with the cheapest ordinary K approximation. The notation below is illustrative.

## Proposal — Extract a checked computation

Make extraction an operation on an already verified program. A helper is a closed fragment of a typing and proof derivation. Its interface consists of precisely the assumptions used by that fragment and the conclusions used downstream.

```k
let head=plain(a:a.take(3),b:b.take(3))
extract remainder:
  let tail=plain(a:a.tail(3),b:b.tail(3))
  return head*%4+%tail
```

Truth lives in the original K semantics and the checked derivation. Abstract free values, storage identities, loans and proof hypotheses together. Each exit abstracts its own remaining resources and effects. Import instantiates the derivation by substitution. A replacement must establish the same exported conclusions. Placement remains independent.

The compiler can outline after verification or inline before optimization. Neither choice should introduce an entry guard on a proved internal edge. An unrestricted export still needs validation.

**Experiment.** Extract the remainder from `score`, move it twice and replace its worker. Check the derivation against fresh actuals without reopening the original body. Remove the residue hypothesis and separately substitute the wrong equal-length input. The latter must fail the functional proof even if typing succeeds.

**Cost and rejection.** Initially implement abstraction over the existing witness representation. Measure serialized assumptions, checking time and recompilation after irrelevant edits. Reject if routine extraction exports most of the caller’s proof or requires stable compiler-generated names. The principal weakness is that a useful interface for an unforeseen caller may require deliberate generalization.

## Proposal — Compose storage by filling holes

The unit of mutable composition is an incomplete owner with a typed hole. Moving a region out produces both the region and a linear operation that can reconstruct its containing owner.

```k
let (left,right,join)=data.open(cut)
let r=transform(move left)
return join(r.region,move right,r.status)
```

Truth lives in a decomposition of the original allocation into ordered byte intervals, with initialization and contents tracked separately. The join consumes exactly the missing pieces. It can cross calls and survive changes to either piece. A replacement allocation requires an explicit reconstruction operation.

A helper returns its region on every recoverable exit, including the initialized frontier after partial failure. The untouched sibling retains its facts by a frame rule. Effects describe the accessed intervals. Implementations may reorder disjoint accesses subject to the result and failure guarantees.

**Experiment.** Extend `prefix` so the left transformation returns through another module, sometimes after writing only two words. Read the right sibling before reassembly. Reject overlapping pieces, stale left contents and a same-sized replacement. Prove that successful reassembly preserves the original allocation and the right bytes.

**Cost and rejection.** Erase the reconstruction operation when interval arithmetic is static or already available. Compare against Rust `split_at_mut` and an unrestricted pointer implementation, including spills and alias metadata. Reject if reconstruction requires runtime owner tags on this example. Arbitrary interleaved regions are an important limitation.

## Proposal — Compose reductions by coverage

For reductions, publish a law about partitions of the input domain. Let implementations choose partitions independently of the source call graph.

```k
reduce plain over i in 0..<a.len:
  yield widen(a[i])*%widen(b[i])
  combine +% identity 0
```

Truth lives in the indexed contribution and the proved combining laws. A schedule supplies a certificate that its contributions cover the required indices with the specified multiplicities. Every contribution retains its actual input identities. Read loans may overlap. Validation precedes reduction. Reassociation requires total contributions and an appropriate algebraic proof. Fallible or writing contributions retain source order unless separately justified.

The two calls in `score` elaborate to a weighted domain. A widening vector operation can span the boundary between the third and fourth words. Weight the first three widened products before merging accumulators. No separate scalar head or repeated multiplication is inherently necessary.

**Experiment.** Implement certificates for contiguous tiles, lane permutations and scalar tails. Compare the mixed first vector against the split implementation and full dot with correction. Reject a duplicated fourth word, premature narrowing, an omitted tail and an out-of-bounds masked load.

**Cost and rejection.** Check symbolic partitions once per schedule, independent of input length. Give tuned Rust and Arm64 the same mixed-vector strategy. Reject if a second reduction needs new compiler semantics or the certificate machinery cannot express the fastest legal schedule. This architecture deliberately covers only a useful subset of K.

## Proposal — Let consumers specify observable results

A helper implementation may establish equivalence under a particular consumer. The compiler derives the required observation by propagating demand backward through ordinary typed K.

```k
let dc=plain(a:head_a,b:head_b)
let ac=plain(a:tail_a,b:tail_b)
return dc*%4+%ac
```

Here the head contributes only its low 62 bits. The tail requires all 64. The public `plain` remains exact.

Truth lives in a congruence theorem for the consuming expression. An implementation proves equality after projection. The checker also demands identical observable failures, effects and returned ownership. A projection cannot conceal a failed call, an uninitialized byte or an outstanding loan. Cache specialized workers by observation and implementation identity.

**Experiment.** Add a real K consumer returning the low 32 bits of the weighted score. Permit a vector worker using ordinary 32-bit lane multiplication and accumulation throughout. Verify both existing exports unchanged. Feed that worker to the original full-width tail and require refusal. Change the head weight to three and require invalidation of the 62-bit specialization.

**Cost and rejection.** Begin with modular arithmetic and explicit projections. Measure code growth and identical Rust specializations. The 62-bit observation alone may save nothing on Arm64. Reject if useful cases require pervasive annotations or ordinary inlining already achieves the same result at lower total cost.

## Proposal — Verify the linked execution directly

Radical option. Remove the semantic requirement that machine implementations have a source-level decomposition corresponding to K functions. Compose machine fragments through relations between executable K states and actual linked machine states.

```k
implement score using arm64_score
relate loop:
  consumed = original_len - remaining
  sum = horizontal(acc0,acc1) +% bias
```

Truth lives in the executable K entry, the target instruction semantics and the loaded bytes. A checked simulation relates both executions at selected cutpoints. Between cutpoints, symbolic execution follows actual control flow. A machine loop may implement parts of both logical calls simultaneously.

Relations include live allocations, permitted writes, outstanding loans, progress, return convention and failure state. A separate trace obligation can require a particular instruction’s result to reach the selected return. Functional equivalence alone cannot establish that requirement.

**Experiment.** Start with one independently tuned Arm64 `score` and the unchanged K source. Prove the entry guard and one vector iteration, then induction, tail and returns. Change register allocation and fuse the head. Require rejection of a bypassed mandatory operation, a sibling entry substituted as evidence and an extra read on empty input.

**Cost and rejection.** Reuse one target semantics and cache block proofs parameterized over register assignments. Charge for decoding, invariant authorship and relinking. Reject if a small scheduling change routinely demands a new algorithm proof. This is the most expensive proposal and offers the greatest freedom to equal or beat hand assembly.

## Decision rule

Run complete `plain` and `score` comparisons at all five primary lengths, with malformed, empty, overlapping and shifted inputs. Retain matched, native and independently tuned Rust, shipping Rust where applicable, and independently tuned assembly. Give each competitor access to successful scheduling ideas. Record paired uncertainty, absolute times, memory, code size, proof effort and build costs.

A faster K result against yesterday’s assembly establishes an opportunity to retune assembly. The stronger result is a reusable mechanism that lets an ordinary K author discover, express and verify that improvement cheaply. Keep Rust in production until every primary comparison establishes at least parity.
