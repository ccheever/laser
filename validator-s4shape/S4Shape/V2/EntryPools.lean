import S4Shape.V2.EntryPreparation
import S4Shape.V2.Local
import Validator.Showcase.LexerCore.RootIndentScan.Descriptors

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — entry pool readiness includes the selected descriptor, exact immutable bytes and initialization.
namespace S4Shape.V2.EntryProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem prepared_context (prepared : RootPrepared fn a m c)
    (contract : InputContract lexerS3 a m) : Context a c := by
  have original := RootSplit.Init.context contract
  refine ⟨?_,?_,?_,?_⟩
  · rw [prepared.memory]
    exact contract
  · rw [prepared.buffers]
    exact original.2.1
  · intro b member
    apply original.2.2.1 b
    change b ∈ entryBuffers lexerS3 a
    rwa [prepared.buffers] at member
  · intro addr initialized
    rw [prepared.initialized]
    exact initialized

theorem prepared_pools (prepared : RootPrepared fn a m c)
    (contract : InputContract lexerS3 a m) : PoolsReady a c := by
  have context := prepared_context prepared contract
  have pool : Pool a c := RootSplit.IndentScan.root_pool ⟨context,prepared.buffers⟩
  obtain ⟨base,buffer,member,nowrap,initialized,bytes⟩ := threshold_context pool
  have matched := contract.2.2.2.2.2.2.2.2.2
  simp only [poolsMatch,Bool.and_eq_true] at matched
  have all := List.all_eq_true.mp matched.2 thresholdPool (by rw [threshold_constants]; simp)
  cases found : a.pools.find? (·.name == "$threshold") with
  | none =>
    simp only [threshold_name,found] at all
    contradiction
  | some placement =>
    have regions : poolRegions lexerS3 a = [⟨"$threshold",.constant,placement.base,309,1,false⟩] := by
      simp [poolRegions,threshold_constants,threshold_name,threshold_length,threshold_alignment,found]
    have selectedBuffer : c.frame.buffer "$threshold" =
        .ok ⟨"$threshold","$threshold",.constant,placement.base,309,"u8",false⟩ := by
      simp only [Frame.buffer,prepared.buffers,entryBuffers,regions]
      rfl
    have sameBase : base = placement.base := congrArg Buffer.base (Except.ok.inj (buffer.symm.trans selectedBuffer))
    subst base
    intro declaration member
    rw [constants_eq,threshold_constants] at member
    have eq : declaration = thresholdPool := by simpa using member
    subst declaration
    refine ⟨placement,?_,?_,?_⟩
    · simpa only [threshold_name] using found
    · simpa only [threshold_name,threshold_length] using selectedBuffer
    · intro j bound
      have bound' : j < 309 := by simpa only [threshold_length] using bound
      refine ⟨?_,initialized j bound'⟩
      have get := List.getElem?_eq_getElem bound
      simpa only [poolDigit,get,Option.getD_some,getElem!_pos thresholdPool.bytes j bound] using bytes j bound'

#print axioms prepared_pools
end S4Shape.V2.EntryProof
