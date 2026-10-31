import SDscan.Split.InlineIdent.ScalarHelper.Hyphen
import SDscan.Split.InlineIdent.Scalar.FollowBridge

/-! [inferred] The original helper's scalar read and branch paths retain exact PCs.
-- @ref LLP 0002.003#34-producers — connect the helper's local execution to the shaped source getter.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev scalarGet := SShape.Certificate.target

theorem scalar_get_helper (index : Nat) (lo : 1832 ≤ index) (hi : index < 1889) : scalarGet index = atScalar index := by
  have checked : ∀ offset : Fin 57, scalarGet (1832+offset.val) = atScalar (1832+offset.val) := by decide +kernel
  have position : 1832+(index-1832) = index := by omega
  simpa only [position] using checked ⟨index-1832,by omega⟩

theorem scalar_guard_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7328) :
    Follows atScalar base [1832,1833,1834] s := by
  change s.pc = base+7328 ∧ s.pc+4 = base+7332 ∧ s.pc+4+4 = base+7336 ∧ True
  rw [pc]
  exact ⟨rfl,by bv_omega,by bv_omega,trivial⟩

theorem scalar_guard_active_pc (s : Arm64.State) (active : s.x 11 < s.x 10) :
    (Lower.execList ([1832,1833,1834].map atScalar) s).pc = s.pc+12 := by
  have inactive : ¬s.x 10 ≤ s.x 11 := by
    simp only [BitVec.le_def]
    have bound := active
    simp only [BitVec.lt_def] at bound
    omega
  simp [atScalar,sourceCode,Lower.execList_cons,Lower.execList_nil,Helper.header_flags,inactive,
    Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,
    Arm64.State.writeX,Arm64.operand,Arm64.shift,BitVec.add_assoc,
    show (11 : Fin 31).val = 11 from rfl,show (10 : Fin 31).val = 10 from rfl]

theorem scalar_read_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7328)
    (active : s.x 11 < s.x 10) : Follows atScalar base scalarReadIndices s := by
  have indices : scalarReadIndices = [1832,1833,1834]++interval 1835 15 := by decide +kernel
  rw [indices,follows_append]
  refine ⟨scalar_guard_follows base s pc,?_⟩
  apply linear_follows atScalar base 1835 15
  · rw [scalar_guard_active_pc s active,pc]; bv_omega
  · decide +kernel

theorem scalar_advance_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7544) :
    Follows atScalar base [1886,1887,1888] s := by
  change s.pc = base+7544 ∧ s.pc+4 = base+7548 ∧ s.pc+4+4 = base+7552 ∧ True
  rw [pc]
  exact ⟨rfl,by bv_omega,by bv_omega,trivial⟩

def scalarWordIndices := scalarReadIndices++[1850]++[1886,1887,1888]
def scalarOrdinaryStopIndices := scalarReadIndices++[1850,1851,1852,1853,1884]

theorem scalar_word_path_pin : scalarWordIndices.map atScalar = scalarWordPath := by decide +kernel
 theorem scalar_ordinary_stop_pin : scalarOrdinaryStopIndices.map atScalar = scalarOrdinaryStopPath := by decide +kernel

theorem scalar_word_follows (base : Addr) (s : FragmentV1Machine.State) (pc : s.machine.pc = base+7328)
    (active : s.machine.x 11 < s.machine.x 10)
    (word : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = true) :
    Follows atScalar base scalarWordIndices s.machine := by
  have readPC := scalar_read_pc s active
  have byte : (Word.execute scalarReadCode s).machine.x 0 = 0 := by rw [scalar_read_value,word]; rfl
  have branchPC : (Arm64.exec (atScalar 1850) (Word.execute scalarReadCode s).machine).pc = base+7544 := by
    rw [scalar_word_branch_pc _ byte,readPC,pc]; bv_omega
  rw [scalarWordIndices,follows_append,follows_append]
  refine ⟨⟨scalar_read_follows base s.machine pc active,?_⟩,?_⟩
  · rw [scalar_read_pin]
    change (Word.execute scalarReadCode s).machine.pc = base+7400 ∧ True
    rw [readPC,pc]; exact ⟨by bv_omega,trivial⟩
  · rw [List.map_append,scalar_read_pin,Lower.execList_append]
    change Follows atScalar base [1886,1887,1888]
      (Arm64.exec (atScalar 1850) (Lower.execList scalarReadCode s.machine))
    rw [←Word.execute_machine]
    exact scalar_advance_follows base _ branchPC

theorem scalar_hyphen_head_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7400)
    (notWord : s.x 0 ≠ 0) : Follows atScalar base [1850,1851,1852,1853] s := by
  let first := Arm64.exec (.compareBranch .x64 false 0 144) s
  have firstPC : first.pc = s.pc+4 := scalar_cbz_fallthrough s 144 notWord
  change s.pc = base+7400 ∧ first.pc = base+7404 ∧ first.pc+4 = base+7408 ∧ first.pc+4+4 = base+7412 ∧ True
  rw [firstPC,pc]
  exact ⟨rfl,by bv_omega,by bv_omega,by bv_omega,trivial⟩

theorem scalar_stop_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+7400)
    (notWord : s.x 0 ≠ 0) (notHyphen : s.x 12 ≠ 45) :
    Follows atScalar base [1850,1851,1852,1853,1884] s := by
  have first := scalar_hyphen_head_follows base s pc notWord
  rw [show [1850,1851,1852,1853,1884] = [1850,1851,1852,1853]++[1884] from rfl,follows_append]
  refine ⟨first,?_,trivial⟩
  let a := Arm64.exec (.compareBranch .x64 false 0 144) s
  let b := Arm64.exec (.moveWide .x64 .movz 1 45 0) a
  let c := Arm64.exec (.addSub .x64 true true 31 12 (.imm 45)) b
  have ca : c.pc = s.pc+12 := by
    have firstPC := scalar_cbz_fallthrough s 144 notWord
    change a.pc+4+4 = _
    rw [firstPC]; bv_omega
  have cond : Arm64.condition c.flags 1 = true := by
    apply scalar_cmp45_ne b
    simpa [b,a,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
      show (12 : Fin 31).val = 12 from rfl] using notHyphen
  change (Arm64.exec (.branchCond 1 124) c).pc = base+7536
  rw [scalar_bne_taken c 124 cond,ca,pc]
  bv_omega

theorem scalar_ordinary_stop_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (notHyphen : (scalarCurrent s).setWidth 64 ≠ 45) :
    Follows atScalar base scalarOrdinaryStopIndices s.machine := by
  rw [scalarOrdinaryStopIndices,follows_append,scalar_read_pin]
  refine ⟨scalar_read_follows base s.machine pc active,?_⟩
  rw [←Word.execute_machine]
  apply scalar_stop_follows
  · rw [scalar_read_pc s active,pc]; bv_omega
  · rw [scalar_read_value,notWord]; decide
  · rw [scalar_read_byte]; exact notHyphen

#print axioms scalar_word_follows
end SDscan.Split.InlineIdent.ScalarHelper
