import SInline.RootDeclarationEmission
import SInline.RootStageBlocksNamed

-- @ref LLP 0002.003#118-s4-the-route — close every fallback scalar and control step over the single prepared emit call.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem fallback_pair (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) (credit : Credit a s.ntok 1)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∃ t u, Checked lexerS3 a fallbackNewline c .normal [] t ∧ Checked inlineProgram a fallback d .normal [] u ∧
      EmitPost a s count paid base c d t u := by
  have start : Inputs c (FallbackScalar.fb0 s.base) := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let rest1F := Task.stmt (right fallbackNewline) :: c.todo
  let rest1V := Task.stmt (right fallback) :: d.todo
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,l1,a1,b1⟩ := RootStageBlocks.pure a
    {c with todo := rest1F} {d with todo := rest1V} FallbackScalar.fbA FallbackScalar.aV _ [] _ []
    (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) start (by intro nv member; contradiction)
    (FallbackScalar.fb_a_exec s.base) (FallbackScalar.aV_exec [])
  have input1 := inputs_of_agrees a1 (xs := FallbackScalar.fb1 s.base)
    (by simp [FallbackScalar.fb1,FallbackScalar.fb0,CoreRules.Symbolic.read,Option.toExcept])
  let rest2F := Task.stmt (right (right fallbackNewline)) :: c.todo
  let rest2V := Task.stmt (right (right fallback)) :: d.todo
  obtain ⟨r,v,h2,g2,e2,f2,pair2,k2,l2,a2,b2⟩ := RootStageBlocks.pure a
    {p with todo := rest2F} {q with todo := rest2V} FallbackScalar.fbB FallbackScalar.bV _ [] _ []
    (Split.live_todo (Split.live_after (Split.live_todo current.2.1 _) e1) _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _)
    input1 (by intro nv member; contradiction) (FallbackScalar.fb_b_exec s.base) (FallbackScalar.bV_exec [])
  have input2 := inputs_of_agrees a2 (xs := FallbackScalar.fb2 s.base)
    (by simp [FallbackScalar.fb2,FallbackScalar.fb1,FallbackScalar.fb0,CoreRules.Symbolic.read,Option.toExcept])
  let rest3F := Task.stmt Snapshot.fbCall :: c.todo
  let rest3V := Task.stmt fallbackCall :: d.todo
  obtain ⟨m,n,h3,g3,e3,f3,pair3,k3,l3,a3,b3⟩ := RootStageBlocks.pure a
    {r with todo := rest3F} {v with todo := rest3V} FallbackScalar.fbC FallbackScalar.cV _ [] _ []
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo current.2.1 _) e1) _) e2) _)
    (AttributeStep.pair_todo pair2 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _) input2 (by intro nv member; contradiction)
    (FallbackScalar.fb_c_exec s.base) (FallbackScalar.cV_exec [])
  have args := inputs_of_agrees a3 (xs := [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
    ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (by simp [FallbackScalar.fb3,FallbackScalar.fb2,FallbackScalar.fb1,FallbackScalar.fb0,CoreRules.Symbolic.read,Option.toExcept])
  have pureF := e1.trans (e2.trans e3)
  have pureV := f1.trans (f2.trans f3)
  have keptF := k1.trans (k2.trans k3)
  have keptV := l1.trans (l2.trans l3)
  have cm3 := current_after_scalar current pureF (immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)) (Keeps.state keptF)
  have sm3 := stack_after_pure pureF stack
  obtain ⟨t,u,h4,g4,ef,ev,ct,st,paired,k4,l4⟩ := emit_call a
    {m with todo := c.todo} {n with todo := d.todo} s count paid (current_todo cm3 _) sm3 credit
    (AttributeStep.pair_todo pair3 _ _) (Split.live_todo (Split.live_after liveV pureV) _) args
  have checkedF : Checked lexerS3 a fallbackNewline c .normal [] t := by
    rw [FallbackScalar.fb_shape]
    exact checked_seq h1 (checked_seq h2 (checked_seq h3 h4))
  have checkedV : Checked inlineProgram a fallback d .normal [] u := by
    rw [fallback_shape]
    exact checked_seq g1 (checked_seq g2 (checked_seq g3 g4))
  refine ⟨t,u,checkedF,checkedV,(pureF.weaken (fun _ h => h.elim)).trans ef,
    (pureV.weaken (fun _ h => h.elim)).trans ev,ct,st,paired,?_,?_⟩
  · intro name member; exact (k4 name member).trans (keptF name (List.mem_filter.mp member).1)
  · intro name member; exact (l4 name member).trans (keptV name (List.mem_filter.mp member).1)

#print axioms fallback_pair
end SInline.RootDeclaration
