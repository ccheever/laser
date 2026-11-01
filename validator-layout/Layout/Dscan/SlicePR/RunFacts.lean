import Layout.Dscan.SlicePR.OldPrefixes
import SDscan.Split.Line.WordGet

/-! [inferred] Recover final-image word coordinates on arbitrary actual prefixes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use safe placement and fetched-PC bounds, including the final Line image.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem prefix_runtime {c : Candidate} {e : Entry c} (p : Pairing e) (run : OldExecution p)
    (k : Nat) (bound : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) :
    SClean.ExecutablePath.Runtime lexerS3 oldImage s := by
  obtain ⟨code,length,decoded,executed⟩ := SPromote.SourceExecution.path k p.initial s reached
  have initial := SClean.ExecutablePath.Runtime.entry lexerS3 oldImage p.a p.initial
    (SPromote.ContractMemory.machine p.a p.memory p.initial p.contract p.machine) p.artifact
  have dataSafe : FragmentV1Machine.DataSafe p.a code.length p.initial := by
    refine ⟨run.dataSafe.1,?_⟩
    intro j small state ran instruction decoded event member
    exact run.dataSafe.2 j (by omega) state ran instruction decoded event member
  have safe := SPromote.SourceExecution.safe p.a code p.initial decoded dataSafe
  rw [←executed]
  exact SDscan.Split.Bridge.runtime_after oldImage p.initial code initial safe

theorem prefix_word {c : Candidate} {e : Entry c} (p : Pairing e) (run : OldExecution p)
    (checked : check c = true) (k : Nat) (small : k < run.fuel) (s : MState) (i : Instr)
    (reached : FragmentV1Machine.run k p.initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    ∃ index, index < 4423 ∧ s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*index) ∧
      decode (SDscan.WordTransport.wordAt 4 index) = some i := by
  obtain ⟨offset,bound,aligned,pc⟩ := run.code_offset checked k small s reached
  have size : c.map.oldCodeWords = 4423 := by
    have parts := checked
    simp only [check,Bool.and_eq_true,beq_iff_eq] at parts
    exact parts.1.1.1
  rw [size] at bound
  let index := offset/4
  have indexBound : index < 4423 := by dsimp [index]; omega
  have scaled : 4*index = offset := by dsimp [index]; omega
  have pc' : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*index) := by rw [scaled]; exact pc
  have runtime := prefix_runtime p run k (by omega) s reached
  have input : s.entry.input.imageBase = p.a.imageBase := by rw [Word.run_entry reached,p.artifact.canonical]; rfl
  rw [pc',←input,runtime.placed index (by change index < 6105; omega)] at decoded
  have word := SDscan.Split.Line.word_getter 4 index (by omega)
  change oldImage.words[index]! = SDscan.WordTransport.wordAt 4 index at word
  rw [getElem!_pos oldImage.words index (by change index < 6105; omega)] at word
  rw [word] at decoded
  exact ⟨index,indexBound,pc',decoded⟩

end Layout.Dscan.SlicePR
