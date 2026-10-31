import SDscan.Split.InlineIdent.Scalar.Header

/-! [inferred] Register framing also applies to the scalar caller's stores.
-- @ref LLP 0002.003#34-producers — interpret actual instruction definitions independently of memory effects.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def scalarIsCall : Instr → Bool | .branch true _ => true | _ => false

def scalarFrameCheck (written : List Nat) (instruction : Instr) : Bool :=
  if scalarIsCall instruction then written.contains 30 else
  SShape.Split.Control.noWriteback instruction && match SPromote.Static.effects instruction with
    | none => false
    | some summary => summary.definitions.all (fun key => if key < 31 then written.contains key else true)

theorem scalar_frame_step (written : List Nat) (instruction : Instr)
    (checked : scalarFrameCheck written instruction = true) (s : Arm64.State)
    (r : Fin 31) (outside : r.val ∉ written) : (Arm64.exec instruction s).x r = s.x r := by
  by_cases call : scalarIsCall instruction = true
  · have member : 30 ∈ written := by simpa [scalarFrameCheck,call] using checked
    have different : r.val ≠ 30 := by intro same; exact outside (same ▸ member)
    cases instruction <;> simp only [scalarIsCall] at call <;> try contradiction
    rename_i link offset
    cases link <;> simp only at call <;> try contradiction
    exact SPromote.SummarySound.register_write_frame s 30 _ false r different
  simp [scalarFrameCheck,call] at checked
  cases effect : SPromote.Static.effects instruction with
  | none => simp [effect] at checked
  | some summary =>
    rw [effect] at checked
    apply SPromote.SummarySound.register_frame instruction summary effect
      (SShape.Split.Control.noWriteback_sound instruction checked.1) s r
    intro member
    have allowed := List.all_eq_true.mp checked.2 r.val member
    have found : r.val ∈ written := by simpa [r.isLt] using allowed
    exact outside found

theorem scalar_frame_list (written : List Nat) (code : List Instr)
    (checked : ∀ instruction ∈ code, scalarFrameCheck written instruction = true)
    (s : Arm64.State) (r : Fin 31) (outside : r.val ∉ written) :
    (Lower.execList code s).x r = s.x r := by
  induction code generalizing s with
  | nil => rfl
  | cons instruction rest ih =>
    rw [Lower.execList_cons,ih (fun next member => checked next (List.mem_cons_of_mem instruction member))]
    exact scalar_frame_step written instruction (checked instruction (List.mem_cons_self ..)) s r outside

theorem scalar_frame_execute (written : List Nat) (code : List Instr)
    (checked : ∀ instruction ∈ code, scalarFrameCheck written instruction = true)
    (s : FragmentV1Machine.State) (r : Fin 31) (outside : r.val ∉ written) :
    (Word.execute code s).machine.x r = s.machine.x r := by
  rw [Word.execute_machine]
  exact scalar_frame_list written code checked s.machine r outside

#print axioms scalar_frame_execute
end SDscan.Split.InlineIdent
