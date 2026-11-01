import Layout.Dscan.Relation

/-! [observed] Sanity obligations against the exact frozen relation.
Counterfactual states are identified as such; none is claimed reachable.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — reject a scalar-only ABI relation before assigning endpoint work.
-/
namespace Layout.Dscan.RelationChecks
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem restore_is_not_scalar (env : AddressUse.Env) (off : Addr) :
    site env (.memory true .x 30 6 (.offset off)) = .normal .restore := rfl

theorem save_is_not_scalar (env : AddressUse.Env) (off : Addr) :
    site env (.memory false .x 30 6 (.offset off)) = .normal .save := rfl

theorem full_vectors {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (related : Related run typing k s t) : s.machine.v = t.machine.v :=
  related.state.vectors

theorem reject_vector_corruption {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t corrupted : MState}
    (related : Related run typing k s t) (changed : t.machine.v 8 ≠ corrupted.machine.v 8) :
    ¬ Related run typing k s corrupted := by
  intro falseRelated
  exact changed ((congrFun related.state.vectors 8).symm.trans (congrFun falseRelated.state.vectors 8))

theorem terminal_has_no_code_pc_premise {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {s t : MState}
    (related : Related run typing run.fuel s t) :
    t.machine.pc = e.initial.machine.x 30 := related.returned rfl

theorem explicit_pool_translation (resume : Addr → Addr → Prop) (oldPool newPool : Addr) :
    AddressUse.value resume oldPool newPool .pool oldPool newPool :=
  ⟨0,by simp,by simp⟩

theorem related_pc_unique {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t t' : MState}
    (checked : check c = true) (before : k < run.fuel)
    (left : Related run typing k s t) (right : Related run typing k s t') :
    t.machine.pc = t'.machine.pc :=
  CodeRel.functional_checked checked (left.pc before) (right.pc before)

#print axioms restore_is_not_scalar
#print axioms save_is_not_scalar
#print axioms full_vectors
#print axioms reject_vector_corruption
#print axioms terminal_has_no_code_pc_premise
#print axioms explicit_pool_translation
#print axioms related_pc_unique
end Layout.Dscan.RelationChecks
