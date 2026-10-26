import S4Shape.Callee.PrepScanObstruction
import S4Shape.Callee.Lite

/-!
[observed] At the mismatched prepared scan call, the existing root family has
no alternative index that can bypass the EntryPair obstruction. Other helpers
have different actual entry function names.
-- @ref LLP 0002.003#118-s4-the-route — show why root CallSites needs the shared root/cell interface repair.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem preparedPair_frozen_function (setup : PreparedPair q fn vn P c d)
    (first : step lexerS3 c = .next entered) : entered.frame.function = fn.name := by
  have same := Transition.next.inj (first.symm.trans setup.frozen.step)
  exact (congrArg (fun c : Config => c.frame.function) same).trans setup.entry.entries.frozenReady.1

/-- A precise contradiction to the original root CallSites at this call cut.
It is independent of all family refinement proofs and of ordinary replay. -/
theorem no_root_callSites_of_scan_mismatch
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 P)
    (paired : Sync writes mutable i c d) (positive : 0 < budget)
    (path : Steps lexerS3 budget c final) (stopped : LocalStop i final)
    (first : step lexerS3 c = .next
      (RootSplit.IndentScan.scanCallee af parentF slotsF badF startPos finish))
    (second : step q d = .next
      (RootSplit.IndentScan.scanCallee av parentV slotsV badV startPos finish))
    (coincides : slotsF.ntok = slotsF.root) (separate : slotsV.ntok ≠ slotsV.root)
    (call : CallHead c) :
    ¬ CallSites q ⟨LaserFragment.fn_935,LaserFragment.fn_935,P,writes,mutable⟩
      (Sync writes mutable) Lite.RootCall Lite.rootCallees (fun _ => True) := by
  intro sites
  obtain ⟨key,_,setup,_,_⟩ := sites i budget c d final paired call positive path stopped
  have name := preparedPair_frozen_function setup first
  cases key with
  | trimmed => exact (by decide : "scan_line" ≠ "trimmed_end") name
  | «at» => exact (by decide : "scan_line" ≠ "at") name
  | declaration => exact (by decide : "scan_line" ≠ "declaration") name
  | emit => exact (by decide : "scan_line" ≠ "emit") name
  | scan => exact no_scan_preparedPair_of_root_mismatch startPos finish first second coincides separate ⟨setup⟩

#print axioms no_root_callSites_of_scan_mismatch
end S4Shape.Callee
