import Validator.Lower.FragmentV1.Simulation.Statements.Slices

/-!
[inferred] Open the shared static certificate into the builder stream and the
actual global label/instruction/node resolutions. This is a syntactic inverse,
not a second compiler or an execution premise.
-- @ref LLP 0002.003#34-producers — use the certificate's exact resolved stream.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate

structure Stream (image : Image) where
  symbolic : BuildState
  labels : Labels
  allLabels : Labels
  endByte : Nat
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels, endByte)
  pools : withPools labels image.poolOffsets = .ok allLabels
  instructions : resolveItems labels allLabels symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls

set_option backward.isDefEq.respectTransparency false

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) :
    ∃ stream : Stream image, lowerProgram p image.allocation = .ok stream.symbolic := by
  obtain ⟨spec, hx, _, hi, hn, hc⟩ := Certificate.layout p candidate image h.certificate
  cases hb : lowerProgram p candidate with
  | error e => simp [expected, hb, bind, Except.bind] at hx
  | ok symbolic =>
    have hr : resolve image.poolOffsets symbolic = .ok spec := by
      simpa only [expected, hb, bind, Except.bind] using hx
    cases hg : gatherLabels symbolic.items 0 {} with
    | error e => simp [resolve, hg, bind, Except.bind] at hr
    | ok pair =>
      rcases pair with ⟨labels, endByte⟩
      cases hp : withPools labels image.poolOffsets with
      | error e => simp [resolve, hg, hp, bind, Except.bind] at hr
      | ok all =>
        cases hr' : resolveItems labels all symbolic.items 0 with
        | error e => simp [resolve, hg, hp, hr', bind, Except.bind] at hr
        | ok instructions =>
          cases hn' : symbolic.nodes.mapM (resolveNode labels) with
          | error e => simp [resolve, hg, hp, hr', hn', bind, Except.bind] at hr
          | ok nodes =>
            cases hc' : symbolic.calls.mapM (resolveCall labels) with
            | error e => simp [resolve, hg, hp, hr', hn', hc', bind, Except.bind] at hr
            | ok calls =>
              have he : Resolved.mk instructions nodes calls = spec := by
                simpa only [resolve, hg, hp, hr', hn', hc', bind, Except.bind,
                  pure, Except.pure, Except.ok.injEq] using hr
              subst spec
              refine ⟨⟨symbolic, labels, all, endByte, hg, hp, ?_, ?_, ?_⟩, ?_⟩
              · simpa only [hi] using hr'
              · simpa only [hn] using hn'
              · simpa only [hc] using hc'
              · simpa only [h.allocationIdentity] using hb

theorem expressionSlice_of_certificate {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (stream : Stream image) (ctx : Context) (depth : Nat)
    (expr : Expr) (fresh : Nat) (output : BuildState) (before after : List Item)
    (he : (expression ctx depth expr).run {fresh} = .ok ((), output))
    (hs : stream.symbolic.items = before ++ output.items.reverse ++ after)
    (hc : LocalBranches output.items.reverse)
    (hp : PoolReferences output.items.reverse image.poolOffsets) :
    ExpressionSlice image ctx depth expr (itemBytes before)
      (itemBytes before + itemBytes output.items.reverse) := by
  apply expressionSlice_of_stream image ctx depth expr fresh output before after stream.labels
    stream.allLabels stream.endByte he
  · simpa only [← hs] using stream.gathered
  · exact stream.pools
  · simpa only [← hs] using stream.instructions
  · exact hc
  · exact hp
  · exact h.placement.2.1

#print axioms static_stream
#print axioms expressionSlice_of_certificate
end Validator.Lower.FragmentV1.Simulation.Statements
