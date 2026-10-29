import SShape.Split.Control.Witness

/-! [inferred] Ordinary shaped-source reads and stores inherit the actual
predecessor address domain. Saved LR bytes stay separate from data bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify memory values used by control independently of the safety and memory rows.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

abbrev readByte := STune.Split.Control.readByte
abbrev BytesEqual := STune.Split.Control.BytesEqual

 theorem old_memory_pair (cursor : Old.Cursor) (load : Bool) (size : Arm64.Size)
    (rt rn : Reg) (mode : Address)
    (chosen : STune.Certificate.selected cursor.index = some (.memory load size rt rn mode)) :
    ∃ src base off, STune.Certificate.source cursor.index = .memory load size src base (.offset off) := by
  have checked := STune.Split.Control.checked_access cursor.index cursor.bounds.2.2
  unfold STune.Checker.accessShape at checked
  rw [chosen] at checked
  generalize actual : STune.Certificate.source cursor.index = instruction at checked
  cases instruction <;> (try simp only at checked) <;> first | contradiction | skip
  rename_i other width src base address
  cases address <;> (try simp only at checked) <;> first | contradiction | skip
  rename_i off
  have same : other = load ∧ width = size := of_decide_eq_true (Bool.and_eq_true_iff.mp checked).1
  obtain ⟨rfl,rfl⟩ := same
  exact ⟨src,base,off,rfl⟩

 theorem witness_memory (old : STune.Run) (state : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (witness : TunedWitness old (.memory load size rt rn mode) state) (ordinary : rt.toNat ≠ 30) :
    ∃ src base : Fin 31, ∃ off,
      STune.Certificate.source witness.cursor.index = .memory load size (Recipe.reg src) (Recipe.reg base) (.offset off) ∧
      size ≠ .q ∧ src.val ≠ 30 ∧
      (Arm64.address witness.source.machine (Recipe.reg base) (.offset off)).1 =
        (Arm64.address state.machine rn mode).1 := by
  obtain ⟨src,base,off,actual⟩ := old_memory_pair witness.cursor load size rt rn mode witness.chosen
  have sourceForm := STune.Split.Control.source_memory_form witness.cursor.index witness.cursor.bounds.2.2
  rw [actual] at sourceForm
  obtain ⟨scalar,srcBound,baseBound⟩ := STune.Split.Control.memory_registers load size src base (.offset off) sourceForm
  let sv : Fin 31 := ⟨src.toNat,srcBound⟩
  let bv : Fin 31 := ⟨base.toNat,baseBound⟩
  have srcEq : Recipe.reg sv = src := STune.Split.Control.physical_reg src srcBound
  have baseEq : Recipe.reg bv = base := STune.Split.Control.physical_reg base baseBound
  rw [←srcEq,←baseEq] at actual
  have flow := STune.Split.Control.flow_checked witness.cursor.index witness.cursor.bounds.2.2
  have form : STune.Split.Control.semanticForm (STune.Certificate.source witness.cursor.index)
      (STune.Certificate.selected witness.cursor.index) = true := (Bool.and_eq_true_iff.mp flow).2
  rw [actual,witness.chosen] at form
  have forms := STune.Split.Control.memory_data_forms _ load size (Recipe.reg sv) (Recipe.reg bv) rt rn
    (.offset off) mode rfl form
  have notLink : sv.val ≠ 30 := by
    intro same
    have equal := (STune.Split.Control.reg_thirty sv).mpr same
    have other := forms.2.2.mp equal
    exact ordinary (by rw [other]; rfl)
  obtain ⟨after,checked,_reached,_extra⟩ := witness.cursor.step
  obtain ⟨left,right,sourceAddress,targetAddress,equal,_outcome⟩ :=
    STune.Split.Control.memory_replay witness.cursor.index witness.cursor.before after load size
      (Recipe.reg sv) (Recipe.reg bv) rt rn off mode actual witness.chosen checked
  have first := STune.Split.Control.address_data (Recipe.reg bv) (.offset off) witness.cursor.before.source left
    witness.invariant.meaning.environment witness.source.machine witness.invariant.meaning.sourceData forms.1 sourceAddress
  have second := STune.Split.Control.address_data rn mode witness.cursor.before.target right
    witness.invariant.meaning.environment state.machine witness.invariant.meaning.targetData forms.2.1 targetAddress
  exact ⟨sv,bv,off,actual,scalar,notLink,
    first.symm.trans ((congrArg (fun term : SClean.Expressions.Term => term.eval witness.invariant.meaning.environment) equal).trans second)⟩

 theorem witness_read_domain (old : STune.Run) (state : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (witness : TunedWitness old (.memory true size rt rn mode) state) (ordinary : rt.toNat ≠ 30) :
    ∀ byte, byte < size.bytes → readByte old.a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte) := by
  obtain ⟨src,base,off,actual,scalar,notLink,address⟩ := witness_memory old state true size rt rn mode witness ordinary
  have domain := STune.Split.Control.history_read_domain old witness.cursor.index witness.cursor.bounds.2.2 witness.rest
    witness.source witness.history size src base off scalar notLink actual witness.invariant.heap.sourceBase
  have left : (Arm64.address witness.source.machine (Recipe.reg base) (.offset off)).1 =
      witness.source.machine.x base+off := by simp only [Arm64.address,Recipe.read_reg]
  rw [left] at address
  simpa only [←address] using domain

 theorem witness_store_outside (old : STune.Run) (state : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (witness : TunedWitness old (.memory false size rt rn mode) state) (ordinary : rt.toNat ≠ 30) :
    SPromote.Scope.Outside old.a.frames SPromote.Context.links (Arm64.address state.machine rn mode).1 size.bytes := by
  obtain ⟨src,base,off,actual,scalar,notLink,address⟩ := witness_memory old state false size rt rn mode witness ordinary
  have domain := STune.Split.Control.history_store_outside old witness.cursor.index witness.cursor.bounds.2.2 witness.rest
    witness.source witness.history size src base off scalar notLink actual witness.invariant.heap.sourceBase
  have left : (Arm64.address witness.source.machine (Recipe.reg base) (.offset off)).1 =
      witness.source.machine.x base+off := by simp only [Arm64.address,Recipe.read_reg]
  rw [left] at address
  simpa only [←address] using domain

end SShape.Split.Control
