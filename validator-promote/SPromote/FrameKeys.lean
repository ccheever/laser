import SPromote.ContextChecks
import SPromote.InstanceCheck

/-!
[inferred] Proof-only call contexts occupy disjoint certificate intervals.
This makes an address lookup identify both its call context and its source PC.
-- @ref LLP 0002.003#118-s4-the-route — validate context-table coverage without executable layout changes.
-/
namespace SPromote.FrameKeys
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def apartCheck : Bool := Context.frames.zipIdx.all (fun (left,i) =>
  Context.frames.zipIdx.all (fun (right,j) =>
    decide (i = j ∨ left.first+(left.stop-left.entry) ≤ right.first ∨
      right.first+(right.stop-right.entry) ≤ left.first)))

theorem apart_checked : apartCheck = true := by decide +kernel

theorem ranges (left right : Nat) (leftBound : left < Context.frames.size)
    (rightBound : right < Context.frames.size) :
    left = right ∨
    (Context.frame left).first+((Context.frame left).stop-(Context.frame left).entry) ≤ (Context.frame right).first ∨
    (Context.frame right).first+((Context.frame right).stop-(Context.frame right).entry) ≤ (Context.frame left).first := by
  have leftFrame : Context.frames[left] = Context.frame left := by
    simp only [Context.frame,Array.getElem?_eq_getElem leftBound,Option.getD_some]
  have rightFrame : Context.frames[right] = Context.frame right := by
    simp only [Context.frame,Array.getElem?_eq_getElem rightBound,Option.getD_some]
  have checked := Array.all_eq_true.mp apart_checked left (by simpa only [Array.size_zipIdx] using leftBound)
  simp only [Array.getElem_zipIdx,Nat.zero_add,leftFrame] at checked
  have checked := Array.all_eq_true.mp checked right (by simpa only [Array.size_zipIdx] using rightBound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,rightFrame,decide_eq_true_eq] using checked

theorem key_unique (left right first second : Nat)
    (leftBound : left < Context.frames.size) (rightBound : right < Context.frames.size)
    (firstLower : (Context.frame left).entry ≤ first) (firstUpper : first < (Context.frame left).stop)
    (secondLower : (Context.frame right).entry ≤ second) (secondUpper : second < (Context.frame right).stop)
    (position : (Context.frame left).first+first-(Context.frame left).entry =
      (Context.frame right).first+second-(Context.frame right).entry) : left = right ∧ first = second := by
  have disjoint := ranges left right leftBound rightBound
  have same : left = right := by omega
  subst right
  exact ⟨rfl,by omega⟩

theorem source_bound (context : Nat) (inside : context < Context.frames.size) :
    (Context.frame context).entry < (Context.frame context).stop ∧ (Context.frame context).stop ≤ 8967 := by
  have checked := ContextFacts.frames_checked
  simp only [Context.frameCheck,Bool.and_eq_true] at checked
  have frames := checked.1.1
  have memberBound : context < Context.frames.toList.zipIdx.length := by simpa only [List.length_zipIdx,Array.length_toList] using inside
  have entry := List.all_eq_true.mp frames (Context.frames.toList.zipIdx[context]'memberBound)
    (List.getElem_mem memberBound)
  have owner : Context.frames[context] = Context.frame context := by
    simp only [Context.frame,Array.getElem?_eq_getElem inside,Option.getD_some]
  simp only [List.getElem_zipIdx,Nat.zero_add,Array.getElem_toList,owner,
    Bool.and_eq_true,decide_eq_true_eq,and_assoc] at entry
  refine ⟨entry.1,?_⟩
  simpa only [InstanceCheck.source_code_size] using entry.2.1

theorem root : (Context.frame 0).entry = 0 ∧ (Context.frame 0).parent = none := by decide +kernel

#print axioms key_unique
end SPromote.FrameKeys
