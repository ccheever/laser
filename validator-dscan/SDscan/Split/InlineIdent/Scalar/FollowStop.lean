import SDscan.Split.InlineIdent.Scalar.FollowRead
import SDscan.Split.InlineIdent.Scalar.Hyphen

/-! [inferred] The scalar stopping and hyphen-leading branches use their original destinations.
-- @ref LLP 0002.003#34-producers — verify branch PCs before assembling source scan paths.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_stop_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13508)
    (notWord : s.x 0 ≠ 0) (notHyphen : s.x 4 ≠ 45) :
    Follows atScalar base [3377,3378,3379,3441] s := by
  let first := Arm64.exec (.compareBranch .x64 false 0 264) s
  let second := Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) first
  let third := Arm64.exec (.branchCond 1 248) second
  have firstPC : first.pc = s.pc+4 := scalar_cbz_fallthrough s 264 notWord
  have secondPC : second.pc = first.pc+4 := scalar_cmp45_pc first
  have condition : Arm64.condition second.flags 1 = true := by
    apply scalar_cmp45_ne first
    exact notHyphen
  have thirdPC : third.pc = second.pc+248 := scalar_bne_taken second 248 condition
  change s.pc = base+13508 ∧ first.pc = base+13512 ∧ second.pc = base+13516 ∧ third.pc = base+13764 ∧ True
  rw [thirdPC,secondPC,firstPC,pc]
  exact ⟨rfl,by bv_omega,by bv_omega,by bv_omega,trivial⟩

def scalarOrdinaryStopIndices : List Nat := scalarReadIndices++[3377,3378,3379,3441]

theorem scalar_ordinary_stop_pin : scalarOrdinaryStopIndices.map atScalar = scalarOrdinaryStopPath := by decide +kernel

theorem scalar_ordinary_stop_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+13440) (active : s.machine.x 5 < s.machine.x 7)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (notHyphen : (scalarCurrent s).setWidth 64 ≠ 45) :
    Follows atScalar base scalarOrdinaryStopIndices s.machine := by
  rw [scalarOrdinaryStopIndices,follows_append]
  refine ⟨scalar_read_follows base s.machine pc active,?_⟩
  rw [scalar_read_pin]
  have value : (Word.execute scalarReadCode s).machine.x 0 ≠ 0 := by rw [scalar_read_value,notWord]; decide
  have byte : (Word.execute scalarReadCode s).machine.x 4 ≠ 45 := by rw [scalar_read_byte]; exact notHyphen
  apply scalar_stop_follows base _ _ value byte
  rw [scalar_read_pc s active,pc]
  bv_omega

theorem scalar_hyphen_head_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13508)
    (notWord : s.x 0 ≠ 0) : Follows atScalar base [3377,3378,3379] s := by
  let first := Arm64.exec (.compareBranch .x64 false 0 264) s
  let second := Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) first
  have firstPC : first.pc = s.pc+4 := scalar_cbz_fallthrough s 264 notWord
  have secondPC : second.pc = first.pc+4 := scalar_cmp45_pc first
  change s.pc = base+13508 ∧ first.pc = base+13512 ∧ second.pc = base+13516 ∧ True
  rw [secondPC,firstPC,pc]
  exact ⟨rfl,by bv_omega,by bv_omega,trivial⟩

#print axioms scalar_ordinary_stop_follows
end SDscan.Split.InlineIdent
