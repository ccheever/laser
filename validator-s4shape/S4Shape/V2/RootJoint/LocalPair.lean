import S4Shape.V2.RootJoint.ClearPair

-- @ref LLP 0002.003#118-s4-the-route — scalar range controls preserve the joint state through their actual local effects.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false

theorem pair_of_locals (pair : Stages.StatePair a stage c d) (pathF : Path a c t)
    (pathV : VariantPath a shapeRoot (rootWrites a) [] d u)
    (effectF : LocalEffect c.frame readonly c.state t.state) (effectV : LocalEffect d.frame readonly d.state u.state)
    (names : ∀ name ∈ Stages.readNames stage, name ∈ readonly) : Stages.StatePair a stage t u := by
  refine ⟨?_,?_,Split.live_after pair.live pathV.effect,pathV.effect.2.1.trans pair.callers,?_,?_⟩
  · intro addr member
    rw [effectF.2.1,effectF.2.2.1,effectV.2.1,effectV.2.2.1]
    exact pair.memory addr member
  · intro name member; rw [pathF.effect.1,pathV.effect.1]; exact pair.buffers name member
  · intro name member
    rw [pathF.effect.1,pathV.effect.1,effectF.2.2.2.2.2 name (names name member),effectV.2.2.2.2.2 name (names name member)]
    exact pair.reads name member
  · rw [pathV.effect.1]; exact pair.bufferDistinct

theorem pair_of_reads (pair : Stages.StatePair a stage c d) (pathF : Path a c t)
    (pathV : VariantPath a shapeRoot (rootWrites a) [] d u)
    (effectF : ReadEffect readonly c.frame c.state t.state) (effectV : ReadEffect readonly d.frame d.state u.state)
    (names : ∀ name ∈ Stages.readNames stage, name ∈ readonly) : Stages.StatePair a stage t u := by
  refine ⟨?_,?_,Split.live_after pair.live pathV.effect,pathV.effect.2.1.trans pair.callers,?_,?_⟩
  · intro addr member
    rw [effectF.1.2.1,effectF.1.2.2.1,effectV.1.2.1,effectV.1.2.2.1]
    exact pair.memory addr member
  · intro name member; rw [pathF.effect.1,pathV.effect.1]; exact pair.buffers name member
  · intro name member
    rw [pathF.effect.1,pathV.effect.1]
    have oldF : c.frame.read t.state name=c.frame.read c.state name := by simpa only [Frame.read] using effectF.1.2.2.2.2.2 name (names name member)
    have oldV : d.frame.read u.state name=d.frame.read d.state name := by simpa only [Frame.read] using effectV.1.2.2.2.2.2 name (names name member)
    exact oldF.trans ((pair.reads name member).trans oldV.symm)
  · rw [pathV.effect.1]; exact pair.bufferDistinct

#print axioms pair_of_locals
end S4Shape.V2.RootJoint.Indentation
