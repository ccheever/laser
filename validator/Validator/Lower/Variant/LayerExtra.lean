import Validator.Lower.Segments
import Validator.Lower.MachineFacts

/-!
[inferred] Additive generic extensions to the first image's static instruction
predicates. All existing instruction/refinement lemmas are imported unchanged.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reuse the fixed layer.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

def ExtraPlain (i : Arm64.Instr) : Bool := Plain i || match i with
  | .select .x64 .csel .. | .literal true .. => true
  | _ => false

theorem extraPlain_effect (i : Arm64.Instr) (hi : ExtraPlain i = true) (s : Arm64.State) :
    (Arm64.exec i s).mem = s.mem ∧ (Arm64.exec i s).pc = s.pc+4 := by
  by_cases h : Plain i = true
  · exact plain_effect i h s
  · cases i with
    | select w op d a b c =>
      cases w <;> cases op <;> simp_all [ExtraPlain, Plain]
    | _ => simp_all [ExtraPlain, Plain, Arm64.execLiteral, Arm64.State.writeV]

theorem extraPlainList_effect (xs : List Arm64.Instr) (h : xs.all ExtraPlain = true) (s : Arm64.State) :
    (execList xs s).mem = s.mem ∧
      (execList xs s).pc = s.pc + BitVec.ofNat 64 (4*xs.length) := by
  induction xs generalizing s with
  | nil => simp
  | cons i xs ih =>
    have hs : ExtraPlain i = true ∧ xs.all ExtraPlain = true := by simpa using h
    have he := extraPlain_effect i hs.1 s
    obtain ⟨hm,hpc⟩ := ih hs.2 (Arm64.exec i s)
    refine ⟨hm.trans he.1, ?_⟩
    simp only [execList_cons, hpc, he.2, List.length_cons]
    have hn : 4*(xs.length+1) = 4+4*xs.length := by omega
    rw [hn]
    change s.pc + BitVec.ofNat 64 4 + BitVec.ofNat 64 (4*xs.length) = _
    simp only [BitVec.ofNat_add, BitVec.add_assoc]

def ExtraStable (i : Arm64.Instr) : Bool := Stable i || match i with
  | .literal true .. | .vecTbl .. | .vecShift .. | .vecExt .. => true
  | .select .x64 .csel d _ _ _ => decide (d.toNat < 30)
  | _ => false

theorem extraStable_keeps (i : Arm64.Instr) (hi : ExtraStable i = true) (s : Arm64.State) :
    (Arm64.exec i s).sp = s.sp ∧ (Arm64.exec i s).x 30 = s.x 30 := by
  by_cases h : Stable i = true
  · exact stable_keeps i h s
  · cases i with
    | select w op d a b c =>
      cases w <;> cases op <;> simp_all [ExtraStable,Stable]
      have hd : d.toNat < 31 := by omega
      have hn : 30 ≠ d.toNat := by omega
      simp [Arm64.State.write, Arm64.State.writeX, hd, hn]
    | literal vec d off => cases vec <;> simp_all [ExtraStable,Stable,Arm64.execLiteral,Arm64.State.writeV]
    | _ => simp_all [ExtraStable,Stable,Arm64.execLiteral,Arm64.execVecTbl,
        Arm64.execVecShift,Arm64.State.writeV]

#print axioms extraPlain_effect
#print axioms extraPlainList_effect
#print axioms extraStable_keeps
end Validator.Lower
