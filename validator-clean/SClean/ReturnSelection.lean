import SClean.JointOrigins

/-!
[inferred] Checked reachable return rows select the same call-site origin on
both real machines. The root origin is the host return address; other origins
are separately relocated source and target continuation addresses.
-- @ref LLP 0002.003#34-producers — derive actual indirect-return PCs from checked saved-link provenance.
-/
namespace SClean.ReturnSelection
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem checked (facts : Links.Facts) (row : Demand.Row)
    (accepted : Links.rowCheck facts row = true) (reachable : facts.reachable = true)
    (returned : Position.source row.index = .branchReg 30 true) :
    SPromote.Abstract.lookup 30 facts.known =
      some (((Demand.frame row.context).parent.map (fun pair => pair.2+1)).getD 0) := by
  simp only [Links.rowCheck,Bool.and_eq_true] at accepted
  have control := accepted.2
  simp only [reachable,Bool.not_true,Bool.false_or,Bool.and_eq_true] at control
  have selected := control.2
  simpa only [Links.returnCheck,returned,beq_iff_eq] using selected

theorem actual (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source target : Arm64.State) (tag : Nat)
    (sourceHolds : LinksSound.Holds sourceValues frame facts source)
    (targetHolds : LinksSound.Holds targetValues frame facts target)
    (known : SPromote.Abstract.lookup 30 facts.known = some tag) :
    (Arm64.exec (.branchReg 30 true) source).pc = sourceValues tag ∧
    (Arm64.exec (.branchReg 30 true) target).pc = targetValues tag := by
  have left := sourceHolds 30 tag known
  have right := targetHolds 30 tag known
  simpa [SPromote.Links.view,SPromote.WordView.view,Arm64.exec,Arm64.State.readX] using And.intro left right

theorem mapped (sourceBase targetBase host frame : Addr) (facts : Links.Facts)
    (source target : Arm64.State) (tag : Nat)
    (sourceHolds : LinksSound.Holds (ControlExecution.origin sourceBase host) frame facts source)
    (targetHolds : LinksSound.Holds (ControlExecution.targetOrigin targetBase host) frame facts target)
    (known : SPromote.Abstract.lookup 30 facts.known = some tag) :
    (Arm64.exec (.branchReg 30 true) source).pc = (if tag = 0 then host else sourceBase+BitVec.ofNat 64 (4*tag)) ∧
    (Arm64.exec (.branchReg 30 true) target).pc = (if tag = 0 then host else targetBase+BitVec.ofNat 64 (4*Position.point tag)) :=
  actual _ _ frame facts source target tag sourceHolds targetHolds known

#print axioms checked
#print axioms actual
#print axioms mapped
end SClean.ReturnSelection
