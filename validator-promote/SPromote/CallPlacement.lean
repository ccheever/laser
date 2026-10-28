import SPromote.ContextControl
import SPromote.CopySafety

/-!
[inferred] Calls save before BL and returns reload after RET. The active-frame
plan changes at these boundaries; the scalar relation never treats LR as an
ordinary equal integer. Control destinations are proved by the origin adapter.
-- @ref LLP 0002.003#118-s4-the-route — execute suspended-frame placement changes in the actual call order.
-/
namespace SPromote.CallPlacement
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem call (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (offset : Addr) (child : Nat)
    (valid : Checked.RowValid position row (.branch true offset))
    (selected : Context.child row.context row.index = some child)
    (operations : List (Copy 3238))
    (pairs : operations.map Copy.pair = Context.saves row.index)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (frameBase : target.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64)
    (next : Nat × Nat) (nextContext : next.1 = child) (member : next ∈ row.successors)
    (related : Related (Context.plan row.context) row.live
      (WordView.view 3238 base source) (WordView.view 3238 base target)) :
    Related (Context.plan child) (Context.rowAt next.1 next.2).live
      (WordView.view 3238 base (Arm64.exec (.branch true offset) source))
      (WordView.view 3238 base (Arm64.exec
        (TargetCheck.relocated row.index (Target.point row.index+operations.length) (.branch true offset))
        (Lower.execList (operations.map Copy.instruction) target))) := by
  have out := ContextSound.no_write row _ _ (ContextControl.call_definitions position row offset valid)
    valid.placement related
  have transferred := ContextSound.call_transfer row offset child selected valid.switch _ _ out
  rw [←pairs] at transferred
  have transferred : Related (Context.plan child) row.out (WordView.view 3238 base source)
      (WordView.view 3238 base (Lower.execList (operations.map Copy.instruction) target)) := by
    rw [CopyMachine.execute_view base 3238 target operations frameBase nowrap baseSafe]
    exact transferred
  have control := ControlFrame.control_related 3238 base (Context.plan child) row.out row.out
    source (Lower.execList (operations.map Copy.instruction) target) (.branch true offset) (by rfl)
    row.index (Target.point row.index+operations.length)
    (fun q member => (Names.valid_name q (ContextControl.names_out position row _ valid q member)).2)
    (fun q member => Names.no_link child q (ContextControl.names_out position row _ valid q member))
    (fun _ member => member) transferred
  exact ContextSound.successor_related row valid.edge next member _ _ (Context.plan child) control

theorem returned (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (parent call : Nat)
    (valid : Checked.RowValid position row (.branchReg 30 true))
    (selected : (Context.frame row.context).parent = some (parent,call))
    (operations : List (Copy 3238))
    (pairs : operations.map Copy.pair = Context.reloads call)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (frameBase : target.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64)
    (next : Nat × Nat) (nextContext : next.1 = parent) (member : next ∈ row.successors)
    (related : Related (Context.plan row.context) row.live
      (WordView.view 3238 base source) (WordView.view 3238 base target)) :
    Related (Context.plan parent) (Context.rowAt next.1 next.2).live
      (WordView.view 3238 base (Arm64.exec (.branchReg 30 true) source))
      (WordView.view 3238 base (Lower.execList (operations.map Copy.instruction)
        (Arm64.exec (.branchReg 30 true) target))) := by
  have out := ContextControl.related position row base 3238 source target (.branchReg 30 true) valid
    (by rfl) row.index (Target.point row.index) (ContextControl.return_definitions position row valid) related
  have transferred := ContextSound.return_transfer row parent call selected valid.switch _ _ out
  rw [←pairs] at transferred
  have transferred : Related (Context.plan parent) row.out
      (WordView.view 3238 base (Arm64.exec (.branchReg 30 true) source))
      (WordView.view 3238 base (Lower.execList (operations.map Copy.instruction)
        (Arm64.exec (.branchReg 30 true) target))) := by
    rw [CopyMachine.execute_view base 3238 (Arm64.exec (.branchReg 30 true) target)
      operations frameBase nowrap baseSafe]
    exact transferred
  exact ContextSound.successor_related row valid.edge next member _ _ (Context.plan parent) transferred

#print axioms call
#print axioms returned
end SPromote.CallPlacement
