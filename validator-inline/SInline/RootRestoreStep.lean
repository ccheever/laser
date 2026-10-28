import SInline.RootRestoreAdmission
import SInline.RootCopyReplay

-- @ref LLP 0002.003#118-s4-the-route — pair a restoration body and extend S3's initialized-copy invariant at its actual endpoint.
namespace SInline.RootRefusal.RestoreStep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem replay (a : EntryInput) (c d : Config) (i count : Nat)
    (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (inside : i < count)
    (inputsF : Inputs c (("j@8094",u64 i)::CopyControl.headerEnv i count))
    (inputsV : Inputs d (("j@8094",u64 i)::RestoreControl.headerV i count)) :
    ∃ t u, Checked lexerS3 a copyBody c .normal [] t ∧ Checked inlineProgram a CopyCode.body d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ CopyInv a t s count savedDepth next refusal badCol (i+1) ∧
      Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (CopyControl.headerEnv (i+1) count) ∧ Inputs u (RestoreControl.headerV (i+1) count) := by
  let env := ("j@8094",u64 i)::CopyControl.headerEnv i count
  let envV := ("j@8094",u64 i)::RestoreControl.headerV i count
  obtain ⟨t,u,checkedF,checkedV,effectF,effectV,paired,keepF,keepV,relF,relV,agreeF,agreeV⟩ :=
    RootCopyReplay.replay a c d i count inv.ready.live inv.ready.buffers liveV pair inv.ready.saved.2.2.2.1
      inside inv.ready.saved.2.1 env envV inputsF inputsV
      (by simp [env,read_cons]) (by simp [env,CopyControl.headerEnv,read_cons])
      (by simp [envV,read_cons]) (by simp [envV,RestoreControl.headerV,read_cons])
  have covers : ∀ addr, slotWrites a i addr → rootWrites a addr :=
    fun _ wrote => Or.inr (Or.inr (Or.inl ⟨i,by have := inv.ready.saved.2.1; omega,wrote⟩))
  have rootF := effectF.weaken covers
  have rootV := effectV.weaken covers
  have after := extend_copy inv inside rootF checkedF.immutable (CallLockstep.effect_bytes effectF)
    relF.2.2.1 relF.2.2.2.1 (CopyControl.common_after inv.ready.reads keepF)
  refine ⟨t,u,checkedF,checkedV,rootF,rootV,paired,after,keepF,keepV,?_,?_⟩
  · apply inputs_hoare agreeF
    simp [CopyControl.headerEnv,attributeEnv,indentEnv,env,Symbolic.read,Option.toExcept]
  · apply inputs_hoare agreeV
    simp [RestoreControl.headerV,CopyCode.tailEnv,CopyCode.indentEnv,envV,Symbolic.read,Option.toExcept]

#print axioms replay
end SInline.RootRefusal.RestoreStep
