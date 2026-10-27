import SInline.RootPairRead
import SInline.RootTrace

-- @ref LLP 0002.003#118-s4-the-route — scalar range controls preserve the joint state through their actual local effects.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false

theorem pair_of_locals (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (liveV : LiveFrame inlineRoot d) (pathF : Path a c t)
    (pathV : RootTrace a inlineRoot (rootWrites a) [] d u)
    (effectF : LocalEffect c.frame readonly c.state t.state) (effectV : LocalEffect d.frame readonly d.state u.state)
    (names : ∀ name ∈ Stages.readNames stage, name ∈ readonly) : Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV pathV.effect),pathV.effect.2.1.trans pair.callers,?_,?_⟩
  · intro addr member
    change t.state.mem addr=u.state.mem addr ∧ t.state.initialized addr=u.state.initialized addr
    rw [effectF.2.1,effectF.2.2.1,effectV.2.1,effectV.2.2.1]
    exact pair.memory addr member
  · intro name member; change t.frame.buffer name=u.frame.buffer name; rw [pathF.effect.1,pathV.effect.1]; exact pair.buffers name member
  · intro name member
    change t.frame.read t.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
    rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV pathV.effect).shape name
      (RootProjection.stage_names stage name member)]
    rw [pathF.effect.1,pathV.effect.1,effectF.2.2.2.2.2 name (names name member),effectV.2.2.2.2.2 name (names name member)]
    exact RootPairRead.named pair liveV name member
  · change distinct (u.frame.buffers.map (·.name))=true; rw [pathV.effect.1]; exact pair.bufferDistinct

theorem pair_of_reads (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (liveV : LiveFrame inlineRoot d) (pathF : Path a c t)
    (pathV : RootTrace a inlineRoot (rootWrites a) [] d u)
    (effectF : ReadEffect readonly c.frame c.state t.state) (effectV : ReadEffect readonly d.frame d.state u.state)
    (names : ∀ name ∈ Stages.readNames stage, name ∈ readonly) : Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV pathV.effect),pathV.effect.2.1.trans pair.callers,?_,?_⟩
  · intro addr member
    change t.state.mem addr=u.state.mem addr ∧ t.state.initialized addr=u.state.initialized addr
    have mF : t.state.mem=c.state.mem := effectF.1.2.1
    have mV : u.state.mem=d.state.mem := effectV.1.2.1
    have iF : t.state.initialized=c.state.initialized := effectF.1.2.2.1
    have iV : u.state.initialized=d.state.initialized := effectV.1.2.2.1
    rw [mF,mV,iF,iV]
    exact pair.memory addr member
  · intro name member; change t.frame.buffer name=u.frame.buffer name; rw [pathF.effect.1,pathV.effect.1]; exact pair.buffers name member
  · intro name member
    change t.frame.read t.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
    rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV pathV.effect).shape name
      (RootProjection.stage_names stage name member)]
    rw [pathF.effect.1,pathV.effect.1]
    have oldF : c.frame.read t.state name=c.frame.read c.state name := by simpa only [Frame.read] using effectF.1.2.2.2.2.2 name (names name member)
    have oldV : d.frame.read u.state name=d.frame.read d.state name := by simpa only [Frame.read] using effectV.1.2.2.2.2.2 name (names name member)
    exact oldF.trans ((RootPairRead.named pair liveV name member).trans oldV.symm)
  · change distinct (u.frame.buffers.map (·.name))=true; rw [pathV.effect.1]; exact pair.bufferDistinct

#print axioms pair_of_locals
end SInline.RootIndentation
