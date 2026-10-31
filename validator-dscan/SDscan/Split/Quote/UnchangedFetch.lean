import SDscan.Split.Quote.SourceChecks
import SDscan.Split.Quote.LocalFetch

/-! [observed] Below 4359, the quote substitution changes only word 3669.
The fetched word at every other predecessor location decodes identically.
-- @ref LLP 0002.003#34-producers — connect unchanged-context replay to actual placed target bytes.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem changed_prefix : (after 2).words.take 4359 =
    ((before 2).words.take 4359).set 3669 0x140002d3 := by decide +kernel

theorem unchanged_word (i : Nat) (bound : i < 4359) (different : i ≠ 3669) :
    (after 2).words[i]? = (before 2).words[i]? := by
  have equal := congrArg (fun words : List (BitVec 32) => words[i]?) changed_prefix
  simpa [List.getElem?_take,bound,List.getElem?_set,different,Ne.symm different] using equal

theorem unchanged_decode (i : Nat) (bound : i < 4359) (different : i ≠ 3669) :
    Arm64.decode ((after 2).words[i]!) = some (Dead.code i) := by
  have leftBound : i < (after 2).words.length := by rw [show (after 2).words.length = 6105 from word_count 3]; omega
  have rightBound : i < (before 2).words.length := by rw [show (before 2).words.length = 6105 from word_count 2]; omega
  have equal := unchanged_word i bound different
  simp only [List.getElem?_eq_getElem leftBound,List.getElem?_eq_getElem rightBound,Option.some.injEq] at equal
  rw [getElem!_pos (after 2).words i leftBound,equal,←getElem!_pos (before 2).words i rightBound]
  exact (source_decode_reserved i bound).1

theorem unchanged_fetched (i : Nat) (bound : i < 4359) (different : i ≠ 3669)
    (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*i)) :
    Word.Decodes [Dead.code i] state ∧ Word.InCode (after 2).toArtifact [Dead.code i] state := by
  have wordBound : i < (after 2).words.length := by rw [show (after 2).words.length = 6105 from word_count 3]; omega
  have decoded : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some (Dead.code i) := by
    rw [pc,runtime.placed i wordBound]
    simpa only [getElem!_pos (after 2).words i wordBound] using unchanged_decode i bound different
  exact ⟨⟨decoded,trivial⟩,⟨pc ▸ target_code_pc state runtime i (by omega),trivial⟩⟩

#print axioms unchanged_fetched
end SDscan.Split.Quote
