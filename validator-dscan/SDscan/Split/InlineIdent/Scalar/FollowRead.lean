import SDscan.Split.InlineIdent.Scalar.Paths

/-! [inferred] The scalar guard and read paths have their actual physical PCs.
-- @ref LLP 0002.003#34-producers — retain fetching coordinates separately from value equations.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_guard_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13440) :
    Follows atScalar base [3360,3361] s := by
  refine ⟨pc,?_,trivial⟩
  change s.pc+4 = base+13444
  rw [pc]
  bv_omega

theorem scalar_guard_active_pc (s : Arm64.State) (active : s.x 5 < s.x 7) :
    (Lower.execList ([3360,3361].map atScalar) s).pc = s.pc+8 := by
  have order : ¬s.x 7 ≤ s.x 5 := by
    simp only [BitVec.le_def]
    have bound := active
    simp only [BitVec.lt_def] at bound
    omega
  simp [atScalar,sourceCode,Lower.execList_cons,Lower.execList_nil,header_flags,order,BitVec.add_assoc]

theorem scalar_read_follows (base : Addr) (s : Arm64.State)
    (pc : s.pc = base+13440) (active : s.x 5 < s.x 7) :
    Follows atScalar base scalarReadIndices s := by
  have indices : scalarReadIndices = [3360,3361]++interval 3362 15 := by decide +kernel
  rw [indices,follows_append]
  refine ⟨scalar_guard_follows base s pc,?_⟩
  apply linear_follows atScalar base 3362 15 _
  · rw [scalar_guard_active_pc s active,pc]
    bv_omega
  · decide +kernel

theorem scalar_advance_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+13772) :
    Follows atScalar base [3443,3444,3445] s := by
  change s.pc = base+13772 ∧ s.pc+4 = base+13776 ∧ s.pc+4+4 = base+13780 ∧ True
  rw [pc]
  constructor
  · rfl
  constructor
  · bv_omega
  constructor
  · bv_omega
  · trivial

def scalarWordIndices : List Nat := scalarReadIndices++[3377]++[3443,3444,3445]

theorem scalar_word_path_pin : scalarWordIndices.map atScalar = scalarWordPath := by decide +kernel

theorem scalar_word_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+13440) (active : s.machine.x 5 < s.machine.x 7)
    (word : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = true) :
    Follows atScalar base scalarWordIndices s.machine := by
  have read := scalar_read_follows base s.machine pc active
  have readPC := scalar_read_pc s active
  have byte : (Word.execute scalarReadCode s).machine.x 0 = 0 := by rw [scalar_read_value,word]; rfl
  have branchPC : (Arm64.exec (atScalar 3377) (Word.execute scalarReadCode s).machine).pc = base+13772 := by
    rw [scalar_word_branch_pc _ byte,readPC,pc]
    bv_omega
  rw [scalarWordIndices,follows_append,follows_append]
  refine ⟨⟨read,?_⟩,?_⟩
  · rw [scalar_read_pin]
    change (Word.execute scalarReadCode s).machine.pc = base+13508 ∧ True
    rw [readPC,pc]
    exact ⟨by bv_omega,trivial⟩
  · rw [List.map_append,scalar_read_pin,Lower.execList_append]
    change Follows atScalar base [3443,3444,3445]
      (Arm64.exec (atScalar 3377) (Lower.execList scalarReadCode s.machine))
    rw [←Word.execute_machine]
    exact scalar_advance_follows base _ branchPC

#print axioms scalar_word_follows
end SDscan.Split.InlineIdent
