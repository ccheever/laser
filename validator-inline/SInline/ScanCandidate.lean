import SInline.ScanLoaded
import SInline.ScanNondash
import SInline.ScanCommitFacts

-- @ref LLP 0002.003#118-s4-the-route — retain V2's complete source candidate while linking its old private frame to an actual inline token arm.
namespace SInline.ScanCandidate
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (r : ScanLoaded.Point o entry b) where
  logical : S4Shape.V2.ScanJoint.CandidatePoint o b.logical r.logical
  actual : Config
  projected : logical.variant = ScanRelation.shadow entry actual
    (S4Shape.V2.ScanJoint.Identifier.commitRest true o b.logical)
  actualTodo : actual.todo =
    (S4Shape.V2.ScanValues.Commit.tasks []).map (CodeContext.task ScanCode.rewrite) ++
      ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable

theorem inputs (c : Point o entry b r) :
    Inputs c.actual (({b.logical.current with depth := c.logical.depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras c.logical.next b.logical.cursor o.finish c.logical.kind (b.logical.cursor-o.initial.base+1)) := by
  intro nv member
  have law := c.logical.variantInputs nv member
  rw [c.projected] at law
  exact ProjectionObservations.reads _ _ _ _ c.live.distinct nv.1 nv.2 law

theorem memory (c : Point o entry b r) :
    S4Shape.PublicEqual (S4Shape.Public o.af) c.logical.frozen c.actual := by
  intro addr member
  obtain ⟨mf,if_⟩ := c.logical.frozenEffect.2.2.2.2.1 addr (by simp)
  obtain ⟨mv,iv⟩ := c.logical.variantEffect.2.2.2.2.1 addr (by simp)
  obtain ⟨m,i⟩ := c.logical.sync.memory addr member
  have bytes : c.logical.variant.state.mem = c.actual.state.mem := by rw [c.projected]; rfl
  have initialized : c.logical.variant.state.initialized = c.actual.state.initialized := by rw [c.projected]; rfl
  exact ⟨mf.trans (m.trans (mv.symm.trans (congrFun bytes addr))),
    if_.trans (i.trans (iv.symm.trans (congrFun initialized addr)))⟩

#print axioms inputs
#print axioms memory
end SInline.ScanCandidate
