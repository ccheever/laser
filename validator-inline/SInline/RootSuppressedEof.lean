import SInline.RootCheckpoints
import SInline.RootRead
import SInline.PureRewrite
import S4Shape.V2.RootMemory.SuppressedEof

-- @ref LLP 0002.003#118-s4-the-route — close actual inline EOF suppression with the existing source invariant and the generic scalar rewrite rule.
namespace SInline.RootSuppressedEof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
private theorem input_names (a : EntryInput) (s : LexState) (count consumed : Nat) :
    ∀ nv ∈ Eof.inputs a s count consumed, nv.1 ∈ Stages.coreNames := by
  intro nv member
  simp only [Eof.inputs,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl) <;>
    simp [Stages.coreNames]

theorem replay (a : EntryInput) (c d : Config) (facts : RootCheckpoints.Facts a .eof c d)
    (nonzero : c.frame.read c.state "s@5117.nref" ≠ .ok (u64 0)) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a .returned t u := by
  have source := facts.source
  have pair := facts.pair
  have todoV : d.todo = .stmt RootCode.eof :: [.stmt S4Shape.V2.RootMemory.Return.setup] := by
    rw [facts.todo]
    rfl
  obtain ⟨s,count,consumed,current,line,base,consumedBound,full,stack,budget,consumedRead,todoF⟩ := source
  have credit : Credit a s.ntok count := by
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok + ((count-1) + pendingNewline {s with base := consumed} + 2*(a.n-consumed) + 1) ≤ 2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a c s count consumed count := ⟨current,stack,consumedRead,credit⟩
  have nref : s.nref ≠ 0 := by
    intro zero
    apply nonzero
    simpa only [zero] using ready.reads ("s@5117.nref",u64 s.nref) (by simp [Eof.inputs,LexState.values])
  have bound : s.nref < 2^64 := by have := ready.bounded.2.1; omega
  have inputsV : Inputs d (Eof.inputs a s count consumed) := by
    intro nv member
    exact (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals facts.live.shape nv.1
      (RootProjection.stage_names .eof nv.1 (input_names a s count consumed nv member))).symm.trans
      ((pair.reads nv.1 (input_names a s count consumed nv member)).symm.trans (ready.reads nv member))
  obtain ⟨t,⟨frozen⟩,readsF,tailF⟩ := ScalarLockstep.block lexerS3 a LaserFragment.fn_935 Stages.coreNames
    c RootSplit.eof _ _ ready.live (agrees_of_inputs ready.reads) (SuppressedEof.frozen_exec a s count consumed bound nref) todoF
  obtain ⟨u,⟨variant⟩,readsV,tailV⟩ := ScalarLockstep.block inlineProgram a inlineRoot Stages.coreNames
    d RootCode.eof _ _ facts.live (agrees_of_inputs inputsV) (PureRewrite.extend RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
      _ _ _ _ _ _ (SuppressedEof.variant_exec a s count consumed bound nref)) todoV
  have inputsF : Inputs t (Eof.inputs a s count consumed) := by
    intro nv member
    rw [frozen.frame,frozen.effect.2.2.2.2.2 nv.1 (input_names a s count consumed nv member)]
    exact ready.reads nv member
  have tReady : Eof.Ready a t s count consumed count := ready.local frozen.frame frozen.callers frozen.effect
    rfl rfl ready.bounded ready.credit inputsF
  have positive : 0 < frozen.count := by
    cases number : frozen.count with
    | zero =>
      have same : c = t := by
        have path := frozen.path
        rw [number] at path
        cases path
        rfl
      have impossible : RootSplit.outerRest = [.stmt RootSplit.returnSetup] := todoF.symm.trans (same ▸ tailF)
      have lengths := congrArg List.length impossible
      change 2 = 1 at lengths
      omega
    | succ n => omega
  have before : PublicEqual (Public a) c d := pair.memory
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    have old := before addr member
    exact ⟨(congrFun frozen.effect.2.1 addr).trans (old.1.trans (congrFun variant.effect.2.1 addr).symm),
      (congrFun frozen.effect.2.2.1 addr).trans (old.2.trans (congrFun variant.effect.2.2.1 addr).symm)⟩
  refine ⟨t,u,⟨⟨frozen.count,positive,frozen.path,
      ⟨variant.count,variant.path,CallLockstep.quiet variant.effect.2.1 variant.effect.2.2.1 variant.effect.2.2.2.1⟩⟩⟩,?_,?_,variant.live,?_,trivial⟩
  · refine ⟨s,consumed,tReady.live,tReady.current.2.2.1,?_,tailF,bound⟩
    intro nv member
    apply tReady.reads nv
    simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [Eof.inputs,LexState.values]
  · refine ⟨bytes,?_,Projection.root_live u variant.live,variant.callers.trans pair.callers,?_,?_⟩
    · intro name member
      change t.frame.buffer name = u.frame.buffer name
      rw [frozen.frame,variant.frame]
      exact pair.buffers name member
    · intro name member
      have named : name ∈ Stages.coreNames := by
        simp only [Stages.readNames,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> decide
      have projected := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals variant.live.shape name
        (RootProjection.stage_names .returned name member)
      have prior := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals facts.live.shape name
        (RootProjection.stage_names .eof name named)
      exact ((show t.frame.read t.state name = c.frame.read c.state name from by
        rw [frozen.frame]; exact frozen.effect.2.2.2.2.2 name named).trans
        ((pair.reads name named).trans (prior.trans (show u.frame.read u.state name = d.frame.read d.state name from by
          rw [variant.frame]; exact variant.effect.2.2.2.2.2 name named).symm))).trans projected.symm
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [variant.frame]; exact pair.bufferDistinct
  · exact tailV

#print axioms replay
end SInline.RootSuppressedEof
