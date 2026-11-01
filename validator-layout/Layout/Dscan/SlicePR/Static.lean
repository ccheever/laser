import Layout.Dscan.SlicePR.Static0
import Layout.Dscan.SlicePR.Static1
import Layout.Dscan.SlicePR.Static2
import Layout.Dscan.SlicePR.Static3
import Layout.Dscan.SlicePR.Static4
import Layout.Dscan.SlicePR.Static5
import Layout.Dscan.SlicePR.Static6

/-! [observed] Combine individually checked chunks into universal word facts.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem chunks (chunk : Fin 70) : chunkCheck chunk.val = true := by
  obtain ⟨chunk,bound⟩ := chunk
  match chunk with
  | 0 => exact chunk0
  | 1 => exact chunk1
  | 2 => exact chunk2
  | 3 => exact chunk3
  | 4 => exact chunk4
  | 5 => exact chunk5
  | 6 => exact chunk6
  | 7 => exact chunk7
  | 8 => exact chunk8
  | 9 => exact chunk9
  | 10 => exact chunk10
  | 11 => exact chunk11
  | 12 => exact chunk12
  | 13 => exact chunk13
  | 14 => exact chunk14
  | 15 => exact chunk15
  | 16 => exact chunk16
  | 17 => exact chunk17
  | 18 => exact chunk18
  | 19 => exact chunk19
  | 20 => exact chunk20
  | 21 => exact chunk21
  | 22 => exact chunk22
  | 23 => exact chunk23
  | 24 => exact chunk24
  | 25 => exact chunk25
  | 26 => exact chunk26
  | 27 => exact chunk27
  | 28 => exact chunk28
  | 29 => exact chunk29
  | 30 => exact chunk30
  | 31 => exact chunk31
  | 32 => exact chunk32
  | 33 => exact chunk33
  | 34 => exact chunk34
  | 35 => exact chunk35
  | 36 => exact chunk36
  | 37 => exact chunk37
  | 38 => exact chunk38
  | 39 => exact chunk39
  | 40 => exact chunk40
  | 41 => exact chunk41
  | 42 => exact chunk42
  | 43 => exact chunk43
  | 44 => exact chunk44
  | 45 => exact chunk45
  | 46 => exact chunk46
  | 47 => exact chunk47
  | 48 => exact chunk48
  | 49 => exact chunk49
  | 50 => exact chunk50
  | 51 => exact chunk51
  | 52 => exact chunk52
  | 53 => exact chunk53
  | 54 => exact chunk54
  | 55 => exact chunk55
  | 56 => exact chunk56
  | 57 => exact chunk57
  | 58 => exact chunk58
  | 59 => exact chunk59
  | 60 => exact chunk60
  | 61 => exact chunk61
  | 62 => exact chunk62
  | 63 => exact chunk63
  | 64 => exact chunk64
  | 65 => exact chunk65
  | 66 => exact chunk66
  | 67 => exact chunk67
  | 68 => exact chunk68
  | 69 => exact chunk69
  | n+70 => omega

theorem checked (index : Nat) (bound : index < 4423) :
    wordCheck index (WordTransport.wordAt 4 index) = true := by
  have row := List.all_eq_true.mp (chunks ⟨index/64,by omega⟩) (index%64) (List.mem_range.mpr (by omega))
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  change (if 64*(index/64)+index%64 < 4423 then _ else _) = true at row
  simpa only [arithmetic,ite_eq_left bound] using row

structure Facts (index : Nat) (i : Instr) : Prop where
  shape : shapeCheck index i = true
  pool : index = 2338 → i = poolInstruction
  grid : branchGrid index i = true
  edges : ∀ next ∈ successors demandData.calls index i,
    next ≤ 4423 ∧ (next = 2336 → index = 2335) ∧
      (next = 2337 → index = 2336) ∧ (next = 2338 → index = 2337)

attribute [local irreducible] Arm64.decode

theorem check_sound (index : Nat) (raw : BitVec 32) (i : Instr)
    (decoded : decode raw = some i) (checked : wordCheck index raw = true) : Facts index i := by
  unfold wordCheck at checked
  rw [decoded] at checked
  have parts := Bool.and_eq_true_iff.mp checked
  have upper := Bool.and_eq_true_iff.mp parts.1
  have lower := Bool.and_eq_true_iff.mp upper.1
  refine ⟨lower.1,of_decide_eq_true lower.2,upper.2,?_⟩
  intro next member
  exact of_decide_eq_true (List.all_eq_true.mp parts.2 next member)

theorem facts (index : Nat) (bound : index < 4423) (i : Instr)
    (decoded : decode (WordTransport.wordAt 4 index) = some i) : Facts index i :=
  check_sound index (WordTransport.wordAt 4 index) i decoded (checked index bound)

theorem threshold_words :
    decode (WordTransport.wordAt 4 2335) = some (.addSub .x64 true true 31 9 (.imm 309)) ∧
    decode (WordTransport.wordAt 4 2336) = some (.branchCond 2 16) ∧
    decode (WordTransport.wordAt 4 2337) = some (.adr false 1 14760) ∧
    decode (WordTransport.wordAt 4 2338) = some poolInstruction ∧
    decode (WordTransport.wordAt 4 2339) = some (.branch false 4) ∧
    decode (WordTransport.wordAt 4 2340) = some (.moveWide .x64 .movz 1 48 0) := by decide +kernel

#print axioms checked
#print axioms facts
#print axioms threshold_words
end Layout.Dscan.SlicePR.Static
