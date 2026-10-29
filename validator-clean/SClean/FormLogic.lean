import SClean.Links

/-!
[inferred] Expose the form checker as a function of typed instructions and
finite link names before specializing it to literal image lookups. This
avoids unfolding the large image while proving constructor-level properties.
-- @ref LLP 0002.003#34-producers — prove form classification generically before consuming concrete lookup facts.
-/
namespace SClean.FormLogic
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def check (source target : Instr) (kept : Bool) (links : List Nat) : Bool :=
  match source with
  | .branch true _ => kept && (match target with | .branch true _ => true | _ => false)
  | .memory _ .x 30 6 (.offset offset) =>
    kept && decide (target = source) && links.contains offset.toNat && decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904)
  | _ => Links.ordinary source && (!kept || Links.ordinary target)

theorem adapter (index : Nat) : Links.forms index = check (Position.source index) (Position.target (Position.point index)) (Position.kept index) Links.proposal.links := rfl

theorem memory (load : Bool) (offset : Addr) (target : Instr) (kept : Bool) (links : List Nat) :
    check (.memory load .x 30 6 (.offset offset)) target kept links =
      (kept && decide (target = .memory load .x 30 6 (.offset offset)) && links.contains offset.toNat && decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904)) := by
  cases load <;> rfl

end SClean.FormLogic
