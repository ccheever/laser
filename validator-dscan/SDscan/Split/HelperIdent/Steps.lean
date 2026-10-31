import SDscan.Split.HelperIdent.Located
import SDscan.Split.HelperIdent.Progress

/-! [inferred] Compose a whole real NEON iteration. Full blocks return to the
loop PC; hits advance to the scalar continuation with a clamped cursor.
-- @ref LLP 0002.003#34-producers — preserve the actual variable-length loop behavior.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def moreCode : List Arm64.Instr := probe++[test]++more
def hitCode : List Arm64.Instr := probe++[test]++hit

theorem more_fields (s : Arm64.State) (zero : (Lower.execList probe s).x 0 = 0) :
    (Lower.execList moreCode s).pc = s.pc ∧
    (Lower.execList moreCode s).x 11 = s.x 11+16 ∧
    (Lower.execList moreCode s).x 1 = s.x 1 ∧
    (Lower.execList moreCode s).x 10 = s.x 10 ∧
    (Constants (Lower.execList moreCode s) ↔ Constants s) := by
  simp only [moreCode,Lower.execList_append,Lower.execList_cons,Lower.execList_nil]
  let p := Lower.execList probe s
  have fields := more_value (Arm64.exec test p)
  refine ⟨?_,?_,?_,?_,?_⟩
  · rw [fields.2.1,test_pc,if_pos zero,(probe_frame s).2]
    bv_omega
  · rw [fields.1,test_x,(probe_keeps s).2.2.1]
  · rw [fields.2.2.1,test_x,(probe_keeps s).1]
  · rw [fields.2.2.2.1,test_x,(probe_keeps s).2.1]
  · unfold Constants
    rw [fields.2.2.2.2.1,test_v]
    exact (probe_keeps s).2.2.2

theorem hit_fields (s : Arm64.State) (nonzero : (Lower.execList probe s).x 0 ≠ 0) :
    (Lower.execList hitCode s).pc = s.pc+188 ∧
    (Lower.execList hitCode s).x 11 =
      (let advanced := s.x 11+(((Lower.execList probe s).x 0).ctz >>> 2)
       if advanced.toNat < (s.x 10).toNat then advanced else s.x 10) := by
  simp only [hitCode,Lower.execList_append,Lower.execList_cons,Lower.execList_nil]
  let p := Lower.execList probe s
  refine ⟨?_,?_⟩
  · rw [(hit_frame (Arm64.exec test p)).1,test_pc,if_neg nonzero,(probe_frame s).2]
    bv_omega
  · rw [hit_value,test_x,(probe_keeps s).2.2.1,(probe_keeps s).2.1]

theorem more_located_safe (a : EntryInput) (s : FragmentV1Machine.State)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (bound : (s.machine.x 11).toNat ≤ a.n)
    (pc : s.machine.pc = s.entry.input.imageBase+7368)
    (zero : (Lower.execList probe s.machine).x 0 = 0) :
    Word.Located localImage moreCode s ∧ Word.Safe moreCode s := by
  let p := Word.execute probe s
  have zeroP : p.machine.x 0 = 0 := by rw [show p.machine = Lower.execList probe s.machine from Word.execute_machine _ _]; exact zero
  have pcP : p.machine.pc = s.entry.input.imageBase+7464 := by
    rw [show p.machine = Lower.execList probe s.machine from Word.execute_machine _ _,(probe_frame s.machine).2,pc]
    bv_omega
  have pcT : (Word.exec test p).machine.pc = (Word.exec test p).entry.input.imageBase+7468 := by
    change (Arm64.exec test p.machine).pc = s.entry.input.imageBase+7468
    rw [test_pc,if_pos zeroP,pcP]
    bv_omega
  refine ⟨?_,?_⟩
  · rw [moreCode,Word.located_append,Word.located_append]
    exact ⟨⟨probe_located s pc,test_located p pcP⟩,more_located (Word.exec test p) pcT⟩
  · rw [moreCode,List.append_assoc,Word.safe_append]
    exact ⟨probe_safe a s available source bound,noAccess_safe ([test]++more) (by decide +kernel) p⟩

theorem hit_located_safe (a : EntryInput) (s : FragmentV1Machine.State)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (bound : (s.machine.x 11).toNat ≤ a.n)
    (pc : s.machine.pc = s.entry.input.imageBase+7368)
    (nonzero : (Lower.execList probe s.machine).x 0 ≠ 0) :
    Word.Located localImage hitCode s ∧ Word.Safe hitCode s := by
  let p := Word.execute probe s
  have nonzeroP : p.machine.x 0 ≠ 0 := by rw [show p.machine = Lower.execList probe s.machine from Word.execute_machine _ _]; exact nonzero
  have pcP : p.machine.pc = s.entry.input.imageBase+7464 := by
    rw [show p.machine = Lower.execList probe s.machine from Word.execute_machine _ _,(probe_frame s.machine).2,pc]
    bv_omega
  have pcT : (Word.exec test p).machine.pc = (Word.exec test p).entry.input.imageBase+7476 := by
    change (Arm64.exec test p.machine).pc = s.entry.input.imageBase+7476
    rw [test_pc,if_neg nonzeroP,pcP]
    bv_omega
  refine ⟨?_,?_⟩
  · rw [hitCode,Word.located_append,Word.located_append]
    exact ⟨⟨probe_located s pc,test_located p pcP⟩,hit_located (Word.exec test p) pcT⟩
  · rw [hitCode,List.append_assoc,Word.safe_append]
    exact ⟨probe_safe a s available source bound,noAccess_safe ([test]++hit) (by decide +kernel) p⟩

theorem more_readonly : moreCode.all SShape.Split.Values.Scan.readOnly = true := by decide +kernel
theorem hit_readonly : hitCode.all SShape.Split.Values.Scan.readOnly = true := by decide +kernel

#print axioms more_fields
#print axioms hit_fields
#print axioms hit_located_safe
end SDscan.Split.HelperIdent
