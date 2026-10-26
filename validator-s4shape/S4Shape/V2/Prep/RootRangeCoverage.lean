import S4Shape.V2.Prep.RootIndentEmitCoverage

-- @ref LLP 0002.003#118-s4-the-route — retain source coverage as an invariant of S3's existing finite range driver.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536

theorem root_range_loop_covered (a : EntryInput) (entry : Config) (r : RangeCode) (limit : Nat) (bound : limit ≤ 5793)
    (readonly : List Name) (indexWritable : r.index ∉ readonly)
    (params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (Inv : Config → Nat → Prop)
    (live : ∀ c i, Inv c i → LiveFrame LaserFragment.fn_935 c)
    (inputs : ∀ c i, Inv c i → Inputs c (r.inputs i limit))
    (localInv : ∀ c t i, Inv c i → Path a c t → CoreRules.LocalEffect c.frame readonly c.state t.state → Inv t i)
    (body : ∀ c i rest rank, Inv c i → RootSourceAt entry c → i < limit → Inputs c [(r.index,u64 i)] →
      c.todo = .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [rank] :: rest →
      ∃ t, RootCoveredPath a entry c t ∧ t.todo = .loopNext r.prep r.cond r.ann r.body [rank] :: rest ∧ Inv t (i+1)) :
    ∀ c i previous rest, Inv c i → RootSourceAt entry c → i ≤ limit →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: rest →
      ∃ t, RootCoveredPath a entry c t ∧ t.todo = rest ∧ Inv t limit := by
  intro initial i previous rest inv source inside decrease todo
  let Tracked := fun c i => Inv c i ∧ RootCoveredPath a entry initial c
  have trackedLocal : ∀ c t i, Tracked c i → Path a c t → CoreRules.LocalEffect c.frame readonly c.state t.state → Tracked t i := by
    intro c t i tracked path effect
    exact ⟨localInv c t i tracked.1 path effect,tracked.2.trans (root_covered_of_no_allocation path effect.1)⟩
  have trackedBody : ∀ c i rest rank, Tracked c i → i < limit → Inputs c [(r.index,u64 i)] →
      c.todo = .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [rank] :: rest →
      ∃ t, Path a c t ∧ t.todo = .loopNext r.prep r.cond r.ann r.body [rank] :: rest ∧ Tracked t (i+1) := by
    intro c i rest rank tracked more inputs todo
    obtain ⟨t,covered,todo',inv'⟩ := body c i rest rank tracked.1 (source.after tracked.2) more inputs todo
    exact ⟨t,covered.path,todo',inv',tracked.2.trans covered⟩
  have initialCovered : RootCoveredPath a entry initial initial :=
    root_covered_of_no_allocation (Split.Path.refl a (live initial i inv)) rfl
  obtain ⟨t,path,todo,inv',covered⟩ := range_loop_path a r limit bound readonly indexWritable params Tracked
    (fun c i h => live c i h.1) (fun c i h => inputs c i h.1) trackedLocal trackedBody
    initial i previous rest ⟨inv,initialCovered⟩ inside decrease todo
  exact ⟨t,covered,todo,inv'⟩

#print axioms root_range_loop_covered
end S4Shape.Callee
