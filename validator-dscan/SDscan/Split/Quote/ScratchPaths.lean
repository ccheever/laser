import SDscan.Split.Quote.ExhaustionPaths
import SDscan.Split.Quote.CommonLoop

/-! [inferred] Read-only quote prefixes preserve all frame inputs needed by
refusal, and preserve initialization ghosts even when their lengths differ.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose different scalar/vector prefixes at exhaustion.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scratch_readOnly (instruction : Arm64.Instr) (yes : scratchCheck instruction = true) :
    readOnly instruction = true := by
  cases instruction <;> simp_all [scratchCheck,readOnly]
  case memory load size d n mode => cases load <;> cases mode <;> simp_all [scratchCheck,readOnly]

theorem scratch_code_readOnly (code : List Arm64.Instr) (yes : code.all scratchCheck = true) :
    code.all readOnly = true := by
  apply List.all_eq_true.mpr
  intro instruction member
  exact scratch_readOnly instruction (List.all_eq_true.mp yes instruction member)

theorem readonly_pair_ghosts (left right : List Arm64.Instr) (s t : FragmentV1Machine.State)
    (source : left.all readOnly = true) (target : right.all readOnly = true)
    (ghosts : s.initialized = t.initialized) :
    (Word.execute left s).initialized = (Word.execute right t).initialized := by
  rw [(readOnly_execute left (List.all_eq_true.mp source) s).2,
    (readOnly_execute right (List.all_eq_true.mp target) t).2]
  exact ghosts

theorem ordinaryRun_readOnly (k : Nat) : (ordinaryRun k).all readOnly = true :=
  scratch_code_readOnly _ (ordinaryRun_scratch k)

theorem scratch_pair (run : Run 2) (s t : Arm64.State) (related : ScanRelation run s t)
    (left right : List Arm64.Instr) (source : left.all scratchCheck = true) (target : right.all scratchCheck = true) :
    CommonMemory run.a (execList left s).mem (execList right t).mem ∧
    (execList left s).sp = (execList right t).sp ∧
    (∀ r : Fin 31, r.val ∉ [0,1,4,8,11,22] → (execList left s).x r = (execList right t).x r) ∧
    (∀ r : Fin 32, 6 ≤ r.val → (execList left s).v r = (execList right t).v r) ∧
    (execList left s).x 6 = run.a.frames ∧ (execList left s).x 21 = 0#64 := by
  have sf := scratch_execute left source s
  have tf := scratch_execute right target t
  refine ⟨?_,sf.stack.symm.trans (related.stack.trans tf.stack),?_,?_,?_,?_⟩
  · rw [←sf.memory,←tf.memory]
    exact related.memory
  · intro r absent
    exact (sf.gp r absent).symm.trans ((related.gp r (by simp_all)).trans (tf.gp r absent))
  · intro r high
    exact (sf.vectors r high).symm.trans ((related.vectors r high).trans (tf.vectors r high))
  · exact (sf.gp 6 (by decide)).symm.trans related.frame
  · exact (sf.gp 21 (by decide)).symm.trans related.openQuote

#print axioms scratch_pair
end SDscan.Split.Quote
