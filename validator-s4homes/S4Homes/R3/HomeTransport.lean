import S4Homes.R3.RecipeSyntax
import Validator.Lower.FragmentV1.Simulation.Expressions.HomeCode

/-!
[inferred] The changed home recipes share S3's canonical live values, but
access all eight bytes. The syntax equations below refer to the actual S4
builder, including indirect reads and writes, and assume no zero prefix.
-- @ref LLP 0002.003#118-s4-the-route — transport canonical home values across full-width recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def readHomeCode (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  if home.indirect then
    compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++ compactMemoryAt true .x 0 16 0
  else match home.register with
    | some r => [Recipe.move 0 r]
    | none => compactMemoryAt true .x 0 6 (layout.offset+home.offset)

def writeHomeCode (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  if home.indirect then
    compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++ compactMemoryAt false .x 0 16 0
  else match home.register with
    | some r => [Recipe.move r 0]
    | none => compactMemoryAt false .x 0 6 (layout.offset+home.offset)

theorem readHome_recipe (layout : FunctionFrame) (home : Home) :
    ActionCode (readHome nozeroWide layout home 0) (readHomeCode layout home) := by
  unfold readHome readHomeCode
  split
  · change ActionCode (do
      FragmentV1Alloc.slot true 16 layout home.offset
      FragmentV1Alloc.memoryAt true .x 0 16 0) _
    exact action_sequence _ _ _ _ (action_memoryAt true .x 16 6 _) (action_memoryAt true .x 0 16 0)
  · cases register : home.register with
    | some r =>
      change ActionCode (FragmentV1Alloc.move (reg 0) (reg r)) [Recipe.move 0 r]
      exact action_move 0 r
    | none =>
      change ActionCode (FragmentV1Alloc.memoryAt true .x 0 6 (layout.offset+home.offset)) _
      exact action_memoryAt true .x 0 6 (layout.offset+home.offset)

theorem writeHome_recipe (layout : FunctionFrame) (home : Home) :
    ActionCode (writeHome nozeroWide layout home 0) (writeHomeCode layout home) := by
  unfold writeHome writeHomeCode
  split
  · change ActionCode (do
      FragmentV1Alloc.slot true 16 layout home.offset
      FragmentV1Alloc.memoryAt false .x 0 16 0) _
    exact action_sequence _ _ _ _ (action_memoryAt true .x 16 6 _) (action_memoryAt false .x 0 16 0)
  · cases register : home.register with
    | some r =>
      change ActionCode (FragmentV1Alloc.move (reg r) (reg 0)) [Recipe.move r 0]
      exact action_move r 0
    | none =>
      change ActionCode (FragmentV1Alloc.memoryAt false .x 0 6 (layout.offset+home.offset)) _
      exact action_memoryAt false .x 0 6 (layout.offset+home.offset)

/-- The live-value premise is exactly the value part of BindingRel; undefined
cells do not acquire a storage obligation from this statement. -/
def HomeValue (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) : Prop :=
  if home.register.isSome && !home.indirect then s.x (home.register.getD 0) = valueBits value
  else let target := if home.indirect then s.mem.readLE (homeAddress a layout home) 8
      else homeAddress a layout home
    home.ty.read s.mem target = value ∧ s.mem.readLE target 8 = valueBits value

theorem readHome_value (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) (base : s.x 6 = a.frames)
    (stored : HomeValue a layout home s value) :
    (Lower.execList (readHomeCode layout home) s).x 0 = valueBits value := by
  unfold readHomeCode
  split
  · rename_i indirect
    have canonical : s.mem.readLE (s.mem.readLE (homeAddress a layout home) 8) 8 = valueBits value := by
      have whole : home.ty.read s.mem (s.mem.readLE (homeAddress a layout home) 8) = value ∧
          s.mem.readLE (s.mem.readLE (homeAddress a layout home) 8) 8 = valueBits value := by
        simpa only [HomeValue, indirect, Bool.not_true, Bool.and_false, Bool.false_eq_true, ite_false, ite_true]
          using stored
      exact whole.2
    rw [Lower.execList_append, compactMemoryAt_load _ .x _ _ _ (by decide) (by decide),
      compactMemoryAt_load_mem _ .x _ _ _ (by decide),
      compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), base]
    simpa only [Arm64.Size.bytes, BitVec.setWidth_eq, BitVec.add_zero, homeAddress] using canonical
  · rename_i indirect
    have indirect : home.indirect = false := Bool.eq_false_iff.mpr indirect
    cases register : home.register with
    | some r => simpa [HomeValue, register, indirect, move_correct] using stored
    | none =>
      have canonical : s.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
        have whole : home.ty.read s.mem (homeAddress a layout home) = value ∧
            s.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
          simpa [HomeValue, register, indirect] using stored
        exact whole.2
      rw [compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), base]
      simpa only [Arm64.Size.bytes, BitVec.setWidth_eq, homeAddress] using canonical

/-- An exact transport of the result register of S3's existing home read.
Instruction counts and x17 scratch may differ; relocation uses the new slice. -/
theorem readHome_s3_value (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) (scalar : home.ty ≠ .lane128)
    (typed : home.ty.accepts value = true) (base : s.x 6 = a.frames)
    (stored : HomeValue a layout home s value) :
    (Lower.execList (readHomeCode layout home) s).x 0 =
      (Lower.execList (Simulation.Expressions.homeCode layout home) s).x 0 := by
  rw [readHome_value a layout home s value base stored,
    Simulation.Expressions.homeCode_value a layout home s value scalar typed base stored]

#print axioms readHome_recipe
#print axioms writeHome_recipe
#print axioms readHome_value
#print axioms readHome_s3_value
end Validator.Lower.FragmentV1.S4Homes.R3
