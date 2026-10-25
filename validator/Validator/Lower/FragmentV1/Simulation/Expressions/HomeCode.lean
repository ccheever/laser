import Validator.Lower.FragmentV1.Simulation.Expressions.Inputs
import Validator.Lower.FragmentV1.Simulation.Expressions.Literals

/-!
[inferred] The certificate reads canonical Boolean homes directly; it does
not run the older booleanizing typedLoad recipe. Full-slot canonicality in
BindingRel is therefore used explicitly in the Boolean load proof.
-- @ref LLP 0002.003#34-producers — match the exact home recipe, including compact address materialization.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def homeCode (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  if home.indirect then
    compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++
      compactMemoryAt true (scalarSize home.ty) 0 16 0
  else match home.register with
    | some r => [move 0 r]
    | none => compactMemoryAt true (scalarSize home.ty) 0 6 (layout.offset+home.offset)

theorem homeCode_recipe (layout : FunctionFrame) (home : Home) (ht : home.ty ≠ .lane128) :
    ActionCode (Certificate.readHome layout home 0) (homeCode layout home) := by
  have hsize : Certificate.sizeOf home.ty = .ok (scalarSize home.ty) := by
    cases hty : home.ty with
    | bool => rfl
    | int w sign kind => cases w <;> rfl
    | lane128 => exact False.elim (ht hty)
  unfold Certificate.readHome homeCode
  split
  · simp only [hsize]
    change ActionCode (do
      Certificate.slot true 16 layout home.offset
      Certificate.memoryAt true (scalarSize home.ty) 0 16 0) _
    exact action_sequence _ _ _ _ (action_memoryAt true .x 16 6 _)
      (action_memoryAt true _ 0 16 0)
  · cases hr : home.register with
    | some r =>
      change ActionCode (Certificate.move (reg 0) (reg r)) [move 0 r]
      exact action_move 0 r
    | none =>
      simp only [hr, hsize]
      exact action_memoryAt true (scalarSize home.ty) 0 6 _

theorem rawLoad_value (ty : Ty) (mem : Mem) (addr : Addr) (value : Value)
    (ht : ty ≠ .lane128) (ha : ty.accepts value = true)
    (hr : ty.read mem addr = value) (hc : mem.readLE addr 8 = valueBits value) :
    (mem.readLE addr (scalarSize ty).bytes).setWidth 64 = valueBits value := by
  cases ty with
  | lane128 => contradiction
  | bool =>
    cases value with
    | bits w v => simp [Ty.accepts] at ha
    | lane128 v => simp [Ty.accepts] at ha
    | bool b =>
      have hbyte := congrArg (fun v : Addr => v.extractLsb' 0 8) hc
      rw [Showcase.readLE_byte mem addr 8 0 (by decide)] at hbyte
      simp only [show BitVec.ofNat 64 0 = 0 by rfl, BitVec.add_zero] at hbyte
      have hread : mem.readLE addr 1 = mem addr := by
        change (0#0 ++ mem addr) = mem addr
        exact BitVec.append_of_zero_width _ _ rfl
      cases b <;> simpa [valueBits, scalarSize, Arm64.Size.bytes, hread] using
        congrArg (BitVec.setWidth 64) hbyte
  | int w sign kind =>
    cases value with
    | bool v => simp [Ty.accepts] at ha
    | lane128 v => simp [Ty.accepts] at ha
    | bits w' v =>
      have width_beq (a b : Width) : (a == b) = decide (a = b) := by
        cases a <;> cases b <;> rfl
      have same : w = w' := by simpa [Ty.accepts, width_beq] using ha
      subst w'
      have hv : (mem.readLE addr (w.bits/8)).setWidth w.bits = v := by
        cases w <;> simpa [Ty.read, Width.bits] using hr
      rw [← hv]
      cases w <;> simp [scalarSize, Arm64.Size.bytes, Width.bits, valueBits]

theorem homeCode_value (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) (ht : home.ty ≠ .lane128)
    (ha : home.ty.accepts value = true) (hb : s.x 6 = a.frames)
    (hv : if home.register.isSome && !home.indirect then s.x (home.register.getD 0) = valueBits value
      else let target := if home.indirect then s.mem.readLE (homeAddress a layout home) 8
          else homeAddress a layout home
        home.ty.read s.mem target = value ∧ s.mem.readLE target 8 = valueBits value) :
    (Lower.execList (homeCode layout home) s).x 0 = valueBits value := by
  unfold homeCode
  split
  · rename_i hind
    have hind : home.indirect = true := hind
    have hin : home.ty.read s.mem (s.mem.readLE (homeAddress a layout home) 8) = value ∧
        s.mem.readLE (s.mem.readLE (homeAddress a layout home) 8) 8 = valueBits value := by
      simpa [hind] using hv
    rw [Lower.execList_append, compactMemoryAt_load _ _ _ _ _ (scalarSize_ne_q _ ht) (by decide)]
    rw [compactMemoryAt_load_mem _ .x 16 6 _ (by decide),
      compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide), hb]
    change (s.mem.readLE ((s.mem.readLE (homeAddress a layout home) 8).setWidth 64 + 0)
      (scalarSize home.ty).bytes).setWidth 64 = _
    rw [BitVec.setWidth_eq]
    have hz (x : BitVec (8*8)) : x + (0 : Addr) = x := by
      exact BitVec.add_zero x
    rw [hz]
    exact rawLoad_value home.ty s.mem _ value ht ha hin.1 hin.2
  · rename_i hind
    have hind : home.indirect = false := Bool.eq_false_iff.mpr hind
    cases hreg : home.register with
    | some r => simpa [hreg, hind, move_correct] using hv
    | none =>
      have hin : home.ty.read s.mem (homeAddress a layout home) = value ∧
          s.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
        simpa only [hind, hreg, Option.isSome_none, Bool.false_and, Bool.false_eq_true, ite_false] using hv
      rw [compactMemoryAt_load s (scalarSize home.ty) 0 6 _ (scalarSize_ne_q _ ht) (by decide), hb]
      exact rawLoad_value home.ty s.mem _ value ht ha hin.1 hin.2

#print axioms homeCode_recipe
#print axioms rawLoad_value
#print axioms homeCode_value
end Validator.Lower.FragmentV1.Simulation.Expressions
