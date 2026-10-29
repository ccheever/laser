import STune.Split.Control.RowFrame
import STune.Split.Control.WriteMeaning
import STune.Split.Control.FlowChecks

/-!
[inferred] Retained ADR instructions denote the unchanged literal-pool
coordinate. Erased ADR instructions use an actual source-only fresh value.
-- @ref LLP 0002.003#34-producers — distinguish literal data addresses from compacted code origins.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem selected_adr (index : Nat) (bound : index < 6027) (rd : Reg) (off : Addr)
    (actual : Certificate.source index = .adr false rd off) (instruction : Instr)
    (chosen : selected index = some instruction) : ∃ dst, instruction = .adr false dst (displacement index off) := by
  have checked := checked_control index bound
  unfold Checker.control at checked
  rw [actual,chosen] at checked
  cases instruction <;> first | contradiction | skip
  rename_i page dst offset
  cases page with
  | true => contradiction
  | false =>
    have equal : offset = displacement index off := of_decide_eq_true checked
    exact ⟨dst,by rw [equal]⟩

theorem pool_term_value (environment : Variable → Addr) (base : Addr) (byte : Nat)
    (known : environment ⟨3,0,0⟩ = base) :
    (Symbolic.norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 byte))).eval environment =
      base+BitVec.ofNat 64 byte := by
  simp only [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
    atom,BitVec.setWidth_eq,known,Lower.add_value,Bool.false_eq_true,↓reduceIte]

theorem row_adr (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target)
    (rd : Reg) (off : Addr) (actual : Certificate.source cursor.index = .adr false rd off)
    (form : semanticForm (Certificate.source cursor.index) (selected cursor.index) = true)
    (after : Symbolic.Pair) (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  have forms := form
  rw [actual] at forms
  simp only [semanticForm,Bool.and_eq_true] at forms
  have sourceBound : rd.toNat < 30 := of_decide_eq_true forms.1
  cases chosen : selected cursor.index with
  | none =>
    have result : after = ⟨update cursor.before.source rd.toNat (atom 4 cursor.index 0),cursor.before.target⟩ := by
      unfold Symbolic.step at checked
      rw [actual,chosen] at checked
      exact (Option.some.inj checked).symm
    cases result
    refine ⟨?_,?_,?_⟩
    · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
      · rw [actual]; rfl
      · intro instruction found; rw [chosen] at found; contradiction
      · rw [actual,chosen]
        change ReturnOrigin run ((Arm64.exec (.adr false rd off) source.machine).x 30) (target.machine.x 30)
        rw [adr_link source.machine rd off sourceBound]
        exact invariant.heap.link
    · rw [actual]
      exact adr_data cursor.before.source invariant.meaning.environment source.machine rd _ off (by omega)
        invariant.meaning.sourceData (invariant.meaning.adr_value rd off actual)
    · rw [chosen]
      exact invariant.meaning.targetData
  | some instruction =>
    obtain ⟨dst,rfl⟩ := selected_adr cursor.index cursor.bounds.2.2 rd off actual instruction chosen
    have targetBound : dst.toNat < 30 := by
      have checked := List.all_eq_true.mp forms.2 (.adr false dst (displacement cursor.index off))
        (by rw [chosen]; exact List.mem_singleton_self _)
      exact of_decide_eq_true checked
    let byte := (BitVec.ofNat 64 (4*cursor.index)+off).toNat
    let value := Symbolic.norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 byte))
    have shape : ¬ byte < 24108 ∧ after = ⟨update cursor.before.source rd.toNat value,update cursor.before.target dst.toNat value⟩ := by
      unfold Symbolic.step at checked
      rw [actual,chosen] at checked
      change (if byte < 24108 then none else some (Symbolic.Pair.mk
        (update cursor.before.source rd.toNat value) (update cursor.before.target dst.toNat value))) = some after at checked
      split at checked
      · contradiction
      · exact ⟨by assumption,(Option.some.inj checked).symm⟩
    have entry := congrArg FragmentV1Machine.State.entry invariant.meaning.prefixRun
    rw [linear_entry] at entry
    have base : invariant.meaning.left.entry.input.imageBase = run.a.imageBase := by
      rw [←entry,invariant.heap.sourceEntry]
      rfl
    have known : invariant.meaning.environment ⟨3,0,0⟩ = run.a.imageBase := base
    have interpreted : value.eval invariant.meaning.environment = run.a.imageBase+BitVec.ofNat 64 byte :=
      pool_term_value invariant.meaning.environment run.a.imageBase byte known
    have sourceValue : value.eval invariant.meaning.environment = source.machine.pc+off := by
      rw [interpreted,invariant.pcs.1]
      dsimp only [byte]
      rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
      bv_omega
    have targetValue : value.eval invariant.meaning.environment = target.machine.pc+displacement cursor.index off := by
      rw [interpreted,invariant.pcs.2,Sound.relative]
      dsimp only [bytePoint]
      rw [if_neg shape.1]
    cases shape.2
    refine ⟨?_,?_,?_⟩
    · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
      · rw [actual]; rfl
      · intro candidate found
        have equal := Option.some.inj (chosen.symm.trans found)
        cases equal
        rfl
      · rw [actual,chosen]
        change ReturnOrigin run ((Arm64.exec (.adr false rd off) source.machine).x 30)
          ((Arm64.exec (.adr false dst (displacement cursor.index off)) target.machine).x 30)
        rw [adr_link source.machine rd off sourceBound,
          adr_link target.machine dst (displacement cursor.index off) targetBound]
        exact invariant.heap.link
    · rw [actual]
      exact adr_data cursor.before.source invariant.meaning.environment source.machine rd value off (by omega) invariant.meaning.sourceData sourceValue
    · rw [chosen]
      exact adr_data cursor.before.target invariant.meaning.environment target.machine dst value (displacement cursor.index off) (by omega) invariant.meaning.targetData targetValue

end STune.Split.Control
