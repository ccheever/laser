import SClean.Split.Safety.CleanupOriginEdges

/-!
[inferred] A return to another located source instruction uses the checked
parent call-site tag; the host return cannot be an in-image successor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve return-derived PCs needed by later pool address formation.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal Links.proposal

theorem cleanup_known_tag_bound (facts : Links.Facts) (row : Demand.Row) (checked : Links.rowCheck facts row = true)
    (q tag : Nat) (known : SPromote.Abstract.lookup q facts.known = some tag) : tag ≤ 8985 := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  have member := SPromote.AbstractSound.lookup_member q tag facts.known known
  have fact := List.all_eq_true.mp checked.1.2 (q,tag) member
  have bounded := (show Links.allowed q = true ∧ decide (tag ≤ 8985) = true from by
    simpa only [Bool.and_eq_true] using fact).2
  exact of_decide_eq_true bounded

theorem cleanup_return_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target)
    (actual : Position.source node.index = .branchReg 30 true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.branchReg 30 true) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    ∃ nextContext, (nextContext,nextIndex) ∈ node.row.successors ∧
      CleanupControl run nextContext nextIndex (Word.exec (.branchReg 30 true) source) (Word.exec (.branchReg 30 true) target) := by
  have known := ReturnSelection.checked node.facts node.row node.links control.reachable (by rw [node.coordinates.2]; exact actual)
  rw [node.coordinates.1] at known
  cases parentFound : (Demand.frame node.context).parent with
  | none =>
    have hostKnown : SPromote.Abstract.lookup 30 node.facts.known = some 0 := by simpa only [parentFound,Option.map_none,Option.getD_none] using known
    have returns := ReturnSelection.mapped (BitVec.ofNat 64 run.base) run.a.imageBase (run.target.machine.x 30) run.a.frames
      node.facts source.machine target.machine 0 control.sourceOrigins control.targetOrigins hostKnown
    have hostPC : (Word.exec (.branchReg 30 true) source).machine.pc = run.target.machine.x 30 := returns.1
    exact False.elim (reference_host_excluded run nextIndex nextBound (hostPC.symm.trans nextPC))
  | some parent =>
    obtain ⟨parentContext,parentIndex⟩ := parent
    have returnKnown : SPromote.Abstract.lookup 30 node.facts.known = some (parentIndex+1) := by
      simpa only [parentFound,Option.map_some,Option.getD_some] using known
    have returns := ReturnSelection.mapped (BitVec.ofNat 64 run.base) run.a.imageBase (run.target.machine.x 30) run.a.frames
      node.facts source.machine target.machine (parentIndex+1) control.sourceOrigins control.targetOrigins returnKnown
    simp only [show parentIndex+1 ≠ 0 by omega,↓reduceIte] at returns
    have tagBound := cleanup_known_tag_bound node.facts node.row node.links 30 (parentIndex+1) returnKnown
    have bits : BitVec.ofNat 64 (4*(parentIndex+1)) = BitVec.ofNat 64 (4*nextIndex) := by
      have equal := returns.1.symm.trans nextPC
      bv_omega
    have numeric := congrArg BitVec.toNat bits
    simp only [BitVec.toNat_ofNat] at numeric
    rw [Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)] at numeric
    have same : nextIndex = parentIndex+1 := by omega
    have member : (parentContext,nextIndex) ∈ node.row.successors := by
      rw [node.valid.successors,actual]
      change (parentContext,nextIndex) ∈ (match (Demand.frame node.row.context).parent with
        | some (context,index) => [(context,index+1)] | none => [])
      rw [node.coordinates.1,parentFound]
      rw [same]
      exact List.mem_cons_self
    have targetPC : (Word.exec (.branchReg 30 true) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
      rw [same]
      exact returns.2
    refine ⟨parentContext,member,?_⟩
    exact cleanup_noncall_origin_edge run node source target control (.branchReg 30 true) (some (.branchReg 30 true)) actual .returned
      (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .returned)
      parentContext nextIndex member nextPC targetPC

end SClean.Split.Safety
