import SShape.Split.Safety.PureRow
import SShape.Split.Safety.MemoryRow
import SShape.Split.Safety.ADRRow

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — dispatch every ordinary source word through actual ISA safety and data rules.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem ordinary (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (primitive : Monitor.Primitive run.a (Certificate.source i) source)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source i) source.machine, AccessAllowed source event) :
    One run i source target := by
  have form := Local.form_checked i bound
  generalize actual : Certificate.source i = instruction at form
  cases instruction with
  | memory load size rt rn mode => exact one_memory run i source target bound normal related load size rt rn mode actual primitive safe
  | adr page rd off =>
    have shape : page = false ∧ rd.toNat < 30 := of_decide_eq_true form
    cases shape.1
    exact one_adr run i source target bound normal related rd off actual
  | branch link off =>
    apply one_control run i source target bound normal related
    rw [actual]
    rfl
  | branchCond cond off =>
    apply one_control run i source target bound normal related
    rw [actual]
    rfl
  | compareBranch width nz register off =>
    apply one_control run i source target bound normal related
    rw [actual]
    rfl
  | testBranch nz register bit off =>
    apply one_control run i source target bound normal related
    rw [actual]
    rfl
  | branchReg register returned =>
    apply one_control run i source target bound normal related
    rw [actual]
    rfl
  | _ =>
    all_goals first
    | (apply one_pure run i source target bound normal related; rw [actual]; rfl)
    | (simp [Local.form,SPromote.PureSound.supported] at form)

end SShape.Split.Safety
