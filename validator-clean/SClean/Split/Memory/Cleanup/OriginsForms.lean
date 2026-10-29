import SClean.Split.Memory.Cleanup.OriginsOrdinary
import SClean.Split.Memory.Cleanup.Machine
import SClean.Split.Memory.Cleanup.Form
import SClean.LinkForms

/-!
[inferred] The existing form and origin checks distinguish the two pointer
writes from ordinary operations. These helpers expose that distinction as
propositions without changing the frozen checker.
-- @ref LLP 0002.003#34-producers — consume checked saved-link edges through typed instruction forms.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

def specialOrigin : Instr → Bool
  | .branch true _ | .memory _ .x 30 6 (.offset _) => true
  | _ => false

theorem default_origin_form (source target : Instr) (kept : Bool) (links : List Nat)
    (checked : FormLogic.check source target kept links = true) (ordinary : specialOrigin source = false) :
    Links.ordinary source = true ∧ (kept = true → Links.ordinary target = true) := by
  unfold FormLogic.check at checked
  split at checked
  · simp_all [specialOrigin]
  · simp_all [specialOrigin]
  · simp only [Bool.and_eq_true] at checked
    exact ⟨checked.1,fun retained => by simpa only [retained,Bool.not_true,Bool.false_or] using checked.2⟩

theorem origin_forms (index : Nat) (instruction : Instr) (next : Option Instr)
    (source : Position.source index = instruction)
    (target : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (checked : Links.forms index = true) (ordinary : specialOrigin instruction = false) :
    Links.ordinary instruction = true ∧ ∀ candidate ∈ next.toList, Links.ordinary candidate = true := by
  rw [FormLogic.adapter,source] at checked
  have forms := default_origin_form instruction _ _ _ checked ordinary
  refine ⟨forms.1,?_⟩
  intro candidate member
  cases retained : Position.kept index with
  | false => simp only [target,retained,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.not_mem_nil] at member
  | true =>
    simp only [target,retained,↓reduceIte,Option.toList_some,List.mem_singleton] at member
    rw [member]
    exact forms.2 retained

theorem origin_edge (facts : Links.Facts) (row : Demand.Row) (index : Nat)
    (coordinate : row.index = index) (checked : Links.rowCheck facts row = true)
    (reachable : facts.reachable = true) : Links.edgeCheck facts row (Position.source index) = true := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  have edges := checked.2
  simp only [reachable,Bool.not_true,Bool.false_or,Bool.and_eq_true] at edges
  simpa only [coordinate] using edges.1

theorem noncall_origin (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (state : Arm64.State) (instruction : Instr) (control : ControlRows.NonCall instruction)
    (holds : LinksSound.Holds origin frame facts state) :
    LinksSound.Holds origin frame facts (Arm64.exec instruction state) := by
  have view : SPromote.WordView.view 3238 frame (Arm64.exec instruction state) =
      SPromote.WordView.view 3238 frame state := by cases control <;> rfl
  unfold LinksSound.Holds SPromote.Links.Holds SPromote.Links.view at holds ⊢
  rw [view]
  exact holds

theorem noncall_after (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (control : ControlRows.NonCall instruction) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  cases control <;> rfl

#print axioms origin_forms
#print axioms origin_edge
end SClean.Split.Memory.Cleanup
