import SDscan.Split.Line.ContextHeap
import SDscan.Split.Line.ContextRead

/-! [inferred] A diagnostic separating permission safety from source address
provenance. These surrogate states are NOT asserted to be reachable prefixes.
This is not a counterexample to LineRow.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — demonstrate why a footprint cannot be inferred from local permission evidence alone.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def surrogate (run : Run 3) : FragmentV1Machine.State :=
  let source := Reference.state 3 run.a run.target
  { source with machine := { source.machine with
      pc := run.a.imageBase+316#64
      x := fun r => if r = 1 then run.a.imageBase+304#64 else if r = 13 then 0 else source.machine.x r } }

theorem changed_low_byte (run : Run 3) : ¬SharedByte run (run.a.imageBase+304#64) := by
  intro shared
  have sourceEntry := Reference.artifact 3 run.a run.target run.entry
  have sourceBound : 76 < (before 3).words.length := by change 76 < (imageAt 3).words.length; rw [word_count 3]; decide
  have targetBound : 76 < (after 3).words.length := by change 76 < (imageAt 4).words.length; rw [word_count 4]; decide
  have left := sourceEntry.placed 76 sourceBound
  have right := run.entry.placed 76 targetBound
  have leftGet := word_getter 3 76 (by decide)
  have rightGet := word_getter 4 76 (by decide)
  change (before 3).words[76]! = _ at leftGet
  rw [getElem!_pos (before 3).words 76 sourceBound] at leftGet
  change (after 3).words[76]! = _ at rightGet
  rw [getElem!_pos (after 3).words 76 targetBound] at rightGet
  rw [leftGet] at left
  rw [rightGet] at right
  have leftByte := congrArg (fun word : BitVec 32 => word.extractLsb' 0 8) left
  have rightByte := congrArg (fun word : BitVec 32 => word.extractLsb' 0 8) right
  rw [Showcase.readLE_byte _ _ 4 0 (by decide),BitVec.add_zero] at leftByte rightByte
  change (Reference.state 3 run.a run.target).machine.mem (run.a.imageBase+304#64) = _ at leftByte
  change run.target.machine.mem (run.a.imageBase+304#64) = _ at rightByte
  have distinct : (WordTransport.wordAt 3 76).extractLsb' 0 8 ≠
      (WordTransport.wordAt 4 76).extractLsb' 0 8 := by decide +kernel
  exact distinct (leftByte.symm.trans (shared.trans rightByte))

theorem surrogate_facts (run : Run 3) : PrefixFacts run (surrogate run) := by
  have original := prefix_facts run (Classical.choice (source_trace run)) [] _ rfl
  refine ⟨rfl,?_,?_,?_,?_⟩
  · exact ⟨original.runtime.placed,original.runtime.compatible,original.runtime.regions,
      original.runtime.aligned,original.runtime.nowrap,original.runtime.extent⟩
  · simpa +decide [surrogate,Word.execute] using original.base
  · exact ⟨original.source.regions,original.source.nowrap,original.source.initialized⟩
  · exact original.padding

theorem surrogate_read_not_shared (run : Run 3) :
    ¬ ReadDomain run (.memory true .b 0 1 (.reg 13 .uxtx 0)) (surrogate run).machine := by
  intro domain
  have shared := domain .b 0 1 (.reg 13 .uxtx 0) rfl 0 (by change 0 < 1; decide)
  have address : (Arm64.address (surrogate run).machine 1 (.reg 13 .uxtx 0)).1+BitVec.ofNat 64 0 =
      run.a.imageBase+304#64 := by
    simp +decide [Arm64.address,Arm64.extend,Arm64.State.readX,surrogate]
  rw [address] at shared
  exact changed_low_byte run shared

theorem image_byte_permission (run : Run 3) :
    FragmentV1Machine.AccessAllowed (surrogate run) ⟨true,run.a.imageBase+304#64,1⟩ := by
  have extent : run.a.imageBytes = 24420 := by
    have h := run.entry.extent
    change run.a.imageBytes = 4*(imageAt 4).words.length at h
    rw [word_count 4] at h
    exact h
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have numeric := Lower.add_toNat run.a.imageBase 304 (by omega)
  refine ⟨?_,SPromote.ShiftedRegions.image run.a,?_,?_,?_,?_,?_⟩
  · change (run.a.imageBase+304#64).toNat+1 ≤ 2^64
    rw [numeric]; omega
  · exact SPromote.ShiftedRegions.image_mem lexerS3 run.a
  · change run.a.imageBase.toNat+run.a.imageBytes ≤ 2^64
    rw [extent]; exact nowrap
  · change run.a.imageBase.toNat ≤ (run.a.imageBase+304#64).toNat
    rw [numeric]; omega
  · change (run.a.imageBase+304#64).toNat+1 ≤ run.a.imageBase.toNat+run.a.imageBytes
    rw [numeric,extent]; omega
  · intro byte bound
    change byte < 1 at bound
    have byteEq : byte = 0 := by omega
    subst byte
    change entryInitialized lexerS3 run.a ((run.a.imageBase+304#64)+0#64) = true
    rw [BitVec.add_zero]
    apply List.any_eq_true.mpr
    refine ⟨SPromote.ShiftedRegions.image run.a,SPromote.ShiftedRegions.image_mem lexerS3 run.a,?_⟩
    change (!false && decide (run.a.imageBase.toNat ≤ (run.a.imageBase+304#64).toNat) &&
      decide ((run.a.imageBase+304#64).toNat < run.a.imageBase.toNat+run.a.imageBytes)) = true
    simp only [Bool.not_false,Bool.true_and,Bool.and_eq_true,decide_eq_true_eq]
    rw [numeric,extent]
    omega

theorem surrogate_safe (run : Run 3) :
    ∀ event ∈ Lower.accesses (.memory true .b 0 1 (.reg 13 .uxtx 0)) (surrogate run).machine,
      FragmentV1Machine.AccessAllowed (surrogate run) event := by
  intro event member
  have address : (Arm64.address (surrogate run).machine 1 (.reg 13 .uxtx 0)).1 = run.a.imageBase+304#64 := by
    simp +decide [Arm64.address,Arm64.extend,Arm64.State.readX,surrogate]
  change event ∈ [⟨true,(Arm64.address (surrogate run).machine 1 (.reg 13 .uxtx 0)).1,1⟩] at member
  have same := List.mem_singleton.mp member
  rw [same,address]
  exact image_byte_permission run

theorem surrogate_in_code (run : Run 3) :
    CodePC (before 3).words (before 3).codeBitmap run.a.imageBase (surrogate run).machine.pc := by
  have extent : run.a.imageBytes = 24420 := by
    have h := run.entry.extent
    change run.a.imageBytes = 4*(imageAt 4).words.length at h
    rw [word_count 4] at h
    exact h
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have numeric := Lower.add_toNat run.a.imageBase 316 (by omega)
  have bitmap : (before 3).codeBitmap[79]? = some true := by decide +kernel
  have count : (before 3).words.length = 6105 := word_count 3
  change CodePC (before 3).words (before 3).codeBitmap run.a.imageBase (run.a.imageBase+316#64)
  simp only [CodePC,InsideImage,numeric,count]
  refine ⟨?_,⟨by omega,by omega⟩,?_⟩
  · have aligned := run.entry.aligned
    omega
  · have index : (run.a.imageBase.toNat+316-run.a.imageBase.toNat)/4 = 79 := by omega
    rw [index]
    exact bitmap

#print axioms surrogate_safe
#print axioms surrogate_in_code

#print axioms changed_low_byte
#print axioms surrogate_facts
#print axioms surrogate_read_not_shared
end SDscan.Split.Line
