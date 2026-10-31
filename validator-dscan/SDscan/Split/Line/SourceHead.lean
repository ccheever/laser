import SDscan.Split.Line.WordGet
import SDscan.Split.Line.DemandChecks

/-! [inferred] Recover the actual static source instruction from a safe,
placed, fetched prefix, including the source image's zero holes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — a bitmap supplies an index, while decoding supplies a real instruction.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem source_head (state : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 3) state)
    (inCode : CodePC (before 3).words (before 3).codeBitmap state.entry.input.imageBase state.machine.pc)
    (decoded : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some instruction) :
    ∃ index, index < 4423 ∧ codeAt index = some instruction ∧
      state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
  let index := (state.machine.pc.toNat-state.entry.input.imageBase.toNat)/4
  have wordBound : index < (before 3).words.length := by
    have lower := inCode.2.1.1
    have upper := inCode.2.1.2
    dsimp [index]
    omega
  have wordCount : (before 3).words.length = 6105 := word_count 3
  have bitmapCount : (before 3).codeBitmap.length = (before 3).words.length := (static 3).1.2.2.1
  have bitmapBound : index < (before 3).codeBitmap.length := by rw [bitmapCount]; exact wordBound
  have checked := bitmapPrefix_get (codePrefix 3) 0 (before 3).codeBitmap (static 3).2.1 index bitmapBound
  have present := inCode.2.2
  change (before 3).codeBitmap[index]? = some true at present
  rw [present] at checked
  have codeBound : index < 4423 := by
    have same : decide (index < codePrefix 3) = true := by simpa only [Nat.zero_add] using (Option.some.inj checked).symm
    exact of_decide_eq_true same
  have pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
    apply BitVec.eq_of_toNat_eq
    rw [Lower.add_toNat _ (4*index) (by have := runtime.nowrap; omega)]
    have aligned := runtime.aligned
    have pcAligned := inCode.1
    have lower := inCode.2.1.1
    dsimp [index]
    omega
  rw [pc,runtime.placed index wordBound] at decoded
  have word : (before 3).words[index]! = WordTransport.wordAt 3 index := word_getter 3 index (by omega)
  rw [getElem!_pos (before 3).words index wordBound] at word
  rw [word] at decoded
  have demand := demand_checked index codeBound
  have pin := (Bool.and_eq_true_iff.mp demand).1
  have pinned : codeAt index = Arm64.decode (WordTransport.wordAt 3 index) := of_decide_eq_true pin
  exact ⟨index,codeBound,pinned.trans decoded,pc⟩

#print axioms source_head
end SDscan.Split.Line
