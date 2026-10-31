import SDscan.Split.HelperIdent.GateMeta
import SDscan.Split.HelperIdent.CallerLocated

/-! [inferred] A zero-length vendor prefix bypasses both callees and rejoins
at the unchanged failure arm, preserving every live continuation register.
-- @ref LLP 0002.003#34-producers — include the caller's actual bypass path.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerZeroTail : List Instr := [one_target_instruction% 2132,one_target_instruction% 2194]
def callerZeroCode : List Instr := callerGuard++callerZeroTail

structure GateTransferResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) (point : Nat) : Prop where
  split : code = left++rest
  sourceTail : Tail run rest (Word.execute left source)
  sourceLocated : Word.Located SShape.shapedImage left source
  targetLocated : Word.Located localImage right target
  targetSafe : Word.Safe right target
  pair : Pair run point (Word.execute left source) (Word.execute right target)
  join : point ∈ [2195,2245]
  shorter : rest.length < code.length

 theorem caller_zero_located_aux (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (s middle : FragmentV1Machine.State) (executed : Word.execute callerGuard s = middle)
    (pc : s.machine.pc = s.entry.input.imageBase+(8508#64)) (zero : s.machine.x 11 = 0) :
    Word.Located image callerZeroCode s ∧ (Word.execute callerZeroCode s).machine.pc = s.entry.input.imageBase+(8780#64) := by
  have guard := caller_guard_located image pins length s pc
  have fields := caller_guard_fields s.machine
  have middleEntry : middle.entry = s.entry := by rw [←executed,Word.execute_entry]
  have raw : Lower.execList callerGuard s.machine = middle.machine := by rw [←executed,Word.execute_machine]
  rw [raw] at fields
  have middlePC : middle.machine.pc = middle.entry.input.imageBase+(8528#64) := by
    rw [middleEntry,fields.2,if_pos zero,pc]
    bv_omega
  have value : middle.machine.x 4 = 1 := by rw [fields.1,if_pos zero]
  have first := caller_one_located image pins length 5 (by decide) (one_target_instruction% 2132) (by decide +kernel) middle middlePC
  have secondPC : (Word.exec (one_target_instruction% 2132) middle).machine.pc = middle.entry.input.imageBase+(8776#64) := by
    change middle.machine.pc+(248#64) = _
    rw [middlePC]
    bv_omega
  have second := caller_one_located image pins length 67 (by decide) (one_target_instruction% 2194) (by decide +kernel)
    (Word.exec (one_target_instruction% 2132) middle) secondPC
  refine ⟨(Word.located_append _ _ _ _).mpr ⟨guard,by rw [executed]; exact ⟨first.1,second⟩⟩,?_⟩
  rw [callerZeroCode,Word.execute_append,executed]
  change (if ((middle.machine.read .x64 (4#5) != (0#64)) == false) then
    (middle.machine.pc+(248#64))+(20#64) else (middle.machine.pc+(248#64))+(4#64)) = _
  have read : middle.machine.read .x64 (4#5) = (1#64) := by
    change middle.machine.x 4 = (1#64)
    exact value
  rw [read]
  change middle.machine.pc+(248#64)+(4#64) = _
  rw [middlePC,middleEntry]
  bv_omega

 theorem caller_zero_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+(8508#64)) (zero : s.machine.x 11 = 0) :
    Word.Located image callerZeroCode s ∧ (Word.execute callerZeroCode s).machine.pc = s.entry.input.imageBase+(8780#64) :=
  caller_zero_located_aux image pins length s (Word.execute callerGuard s) rfl pc zero

 theorem gate_zero (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (pair : Pair run 2127 source target) (tail : Tail run code source) (zero : source.machine.x 11 = 0) :
    ∃ rest, GateTransferResult run code source target callerZeroCode callerZeroCode rest 2195 := by
  have initial := gate_initial run source target pair
  have targetZero : target.machine.x 11 = 0 := (initial.2 11 (by decide)).symm.trans zero
  have left := caller_zero_located SShape.shapedImage caller_in_source SShape.DecodeFacts.instruction_count source
    (by rw [source_input run 2127 source target pair]; exact pair.sourcePC) zero
  have right := caller_zero_located localImage caller_in_target local_instruction_count target
    (by rw [target_input run 2127 source target pair]; exact pair.targetPC) targetZero
  obtain ⟨rest,split,next,safe⟩ := Tail.consume run code callerZeroCode source tail left.1
  have memory := readonly_pair run.a callerZeroCode source target (by decide +kernel) pair.memory
  have paired := initial.1.after run source target callerZeroCode callerZeroCode left.1 right.1 memory
  have roots := roots_kept run.a callerZeroCode source target initial.2 (by decide +kernel)
  have targetSafe : Word.Safe callerZeroCode target := by
    exact noAccess_safe callerZeroCode (by decide +kernel) target
  refine ⟨rest,split,next,left.1,right.1,targetSafe,gate_join run 2195 (by decide) _ _ paired roots ?_ ?_,by decide,?_⟩
  · rw [source_input run 2127 source target pair] at left
    exact left.2
  · rw [target_input run 2127 source target pair] at right
    exact right.2
  · rw [split,List.length_append]
    have positive : 0 < callerZeroCode.length := by decide +kernel
    omega

#print axioms gate_zero
end SDscan.Split.HelperIdent.Contextual
