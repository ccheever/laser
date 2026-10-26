import S4Homes.R4.SyntaxStatementRoot
import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/RecipeSyntax.lean`; S3 source stays unchanged.
[inferred] Exact syntax bridges between the allocator builder and the
proved instruction lists. These equalities contain no execution premise.
-- @ref LLP 0002.003#34-producers — semantic rules must apply to the same emitted recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

/-- A straight-line builder may append instructions but no metadata or labels. -/
def ActionCode (action : FragmentV1Alloc.Build Unit) (code : List Arm64.Instr) : Prop :=
  ∀ s, action.run s = .ok ((), {s with items := code.reverse.map Encode.Item.instruction ++ s.items})

theorem action_instruction (i : Arm64.Instr) : ActionCode (FragmentV1Alloc.ins i) [i] := by
  intro s
  rfl

theorem action_pure : ActionCode (pure ()) [] := by intro s; rfl

theorem action_sequence (a b : FragmentV1Alloc.Build Unit) (xs ys : List Arm64.Instr)
    (ha : ActionCode a xs) (hb : ActionCode b ys) :
    ActionCode (do a; b) (xs++ys) := by
  intro s
  change (do
    let (_, t) ← a.run s
    b.run t) = _
  rw [ha]
  simp only [bind, Except.bind]
  rw [hb]
  simp [List.reverse_append, List.map_append, List.append_assoc]

theorem action_constant (dst : Fin 31) (v : Addr) :
    ActionCode (FragmentV1Alloc.constant (reg dst) v) (compactConstant dst v) := by
  intro s
  simp only [FragmentV1Alloc.constant, compactConstant, widePart]
  split <;> split <;> split
  all_goals simp_all [FragmentV1Alloc.ins, FragmentV1Alloc.emit, StateT.run, StateT.bind,
    StateT.pure, StateT.modifyGet, Std.Legacy.Range.forIn_eq_forIn_range',
    Std.Legacy.Range.size, List.range']
  all_goals rfl

theorem action_move (dst src : Fin 31) :
    ActionCode (FragmentV1Alloc.move (reg dst) (reg src)) [move dst src] := by intro s; rfl

theorem action_normalize (width : Width) (dst : Fin 31) (sign : Signedness) (kind : SourceKind) :
    ActionCode (FragmentV1Alloc.normalize (reg dst) (.int width sign kind)) (normalizeCode width dst) := by
  intro s
  dsimp only [FragmentV1Alloc.normalize, FragmentV1Alloc.bitsOf, normalizeCode]
  split <;> rfl

theorem action_signed (width : Width) (dst : Fin 31) (sign sourceSign : Signedness) (kind : SourceKind) :
    ActionCode (FragmentV1Alloc.signedExtend (reg dst) (.int width sourceSign kind) sign)
      (signedCode width sign dst) := by
  intro s
  dsimp only [FragmentV1Alloc.signedExtend, FragmentV1Alloc.bitsOf, signedCode]
  split <;> rfl

theorem action_slot_direct (load : Bool) (r : Fin 31) (frame : FunctionFrame) (off : Nat)
    (h : (frame.offset+off) % 8 = 0 ∧ (frame.offset+off) / 8 < 4096) :
    ActionCode (FragmentV1Alloc.slot load (reg r) frame off)
      [.memory load .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 (frame.offset+off)))] := by
  intro s
  simp only [FragmentV1Alloc.slot, FragmentV1Alloc.memoryAt, Arm64.Size.bytes, h.1, h.2,
    decide_true, Bool.true_and, ite_true]
  rfl

theorem action_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Fin 31) (offset : Nat) :
    ActionCode (FragmentV1Alloc.memoryAt load size (reg rt) (reg base) offset)
      (compactMemoryAt load size rt base offset) := by
  have htest : (offset % size.bytes == 0 && decide (offset / size.bytes < 4096)) =
      directOffset size offset := by
    apply Bool.eq_iff_iff.mpr
    simp [directOffset, beq_iff_eq]
  unfold FragmentV1Alloc.memoryAt compactMemoryAt
  rw [htest]
  split
  · exact action_instruction _
  · have hc := action_sequence _ _ _ _ (action_constant 17 (BitVec.ofNat 64 offset))
      (action_sequence _ _ _ _ (action_instruction (add 17 base 17))
        (action_instruction (.memory load size (reg rt) (reg 17) (.offset 0))))
    simpa only [compactAddress, FragmentV1Alloc.addReg, add, List.append_assoc, show reg 17 = (17 : Arm64.Reg) by rfl]
      using hc

#print axioms action_memoryAt
#print axioms action_normalize
#print axioms action_slot_direct
#print axioms action_sequence
#print axioms action_constant
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
