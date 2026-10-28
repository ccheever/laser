import SPromote.OriginMachine
import SPromote.ContextPrivate

/-!
[inferred] Finite register cases justify the saved-link match's default arm.
These are generic register cases, not individual lexer access proofs.
-- @ref LLP 0002.003#118-s4-the-route — connect ordinary private operations to LR-origin framing.
-/
namespace SPromote.PrivateOrigins
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem ordinary_after (facts : Links.Facts) (row : Context.Row) (load : Bool)
    (register : Fin 31) (offset : Addr) (ordinary : register.val ≠ 30) (location : Nat) :
    Links.after facts row (.memory load .x (Recipe.reg register) 6 (.offset offset)) location =
      Abstract.lookup location facts.known := by
  rcases register with ⟨register,bound⟩
  match register with
  | 0 => rfl
  | 1 => rfl
  | 2 => rfl
  | 3 => rfl
  | 4 => rfl
  | 5 => rfl
  | 6 => rfl
  | 7 => rfl
  | 8 => rfl
  | 9 => rfl
  | 10 => rfl
  | 11 => rfl
  | 12 => rfl
  | 13 => rfl
  | 14 => rfl
  | 15 => rfl
  | 16 => rfl
  | 17 => rfl
  | 18 => rfl
  | 19 => rfl
  | 20 => rfl
  | 21 => rfl
  | 22 => rfl
  | 23 => rfl
  | 24 => rfl
  | 25 => rfl
  | 26 => rfl
  | 27 => rfl
  | 28 => rfl
  | 29 => rfl
  | 30 => exact False.elim (ordinary rfl)
  | n+31 => omega

theorem copy (values : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (state : Arm64.State) (operation : CopyMachine.Copy 3238)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (unprotected : OriginShape.allowed operation.pair.1 = false)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts (Arm64.exec operation.instruction state) := by
  unfold Links.Holds Links.view at holds ⊢
  rw [CopyMachine.view_copy frame 3238 state operation frameBase nowrap]
  exact OriginMachine.copy_preserves values (fun q => Abstract.lookup q facts.known) _
    operation.pair.1 operation.pair.2 (OriginMachine.unprotected_absent facts names _ unprotected) holds

theorem physical_unprotected (register : Fin 31) (ordinary : register.val ≠ 30) :
    OriginShape.allowed register.val = false := by
  simp only [OriginShape.allowed,beq_iff_eq,show ¬100000 ≤ register.val by have := register.isLt; omega,
    decide_false,Bool.false_and,Bool.or_false]
  cases equal : (register.val == 30)
  · rfl
  · exact False.elim (ordinary (beq_iff_eq.mp equal))

theorem link_fixed (offset : Nat) (member : offset ∈ Context.links) :
    Static.plan (100000+offset) = 100000+offset := by
  have checked := ContextFacts.frames_checked
  simp only [Context.frameCheck,Bool.and_eq_true] at checked
  have fact := List.all_eq_true.mp checked.2 offset member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at fact
  exact fact.2

theorem promoted_slot_unprotected (slot : Fin 3238)
    (promoted : Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot) :
    OriginShape.allowed (ScalarMachine.slotName slot) = false := by
  have notLink : 8*slot.val ∉ Context.links := by
    intro member
    apply promoted
    simpa only [ScalarMachine.slotName] using link_fixed (8*slot.val) member
  have different : 100000+8*slot.val ≠ 30 := by omega
  simp [OriginShape.allowed,ScalarMachine.slotName,notLink,different]

#print axioms ordinary_after
#print axioms copy
end SPromote.PrivateOrigins
