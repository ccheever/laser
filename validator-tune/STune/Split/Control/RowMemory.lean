import STune.Split.Control.LoadRows
import STune.Split.Control.StoreRows
import STune.Split.Control.SavedRows
import STune.Split.Control.MemoryReplay

/-!
[inferred] Exhaustive memory replay interprets checked addresses and ordinary
payloads, while saving and loading LR only through its origin relation.
-- @ref LLP 0002.003#34-producers — lift the exact memory recipe family into actual control execution.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

theorem reg_thirty (register : Fin 31) : Recipe.reg register = (30 : Reg) ↔ register.val = 30 := by
  constructor
  · intro equal
    have numeric := congrArg BitVec.toNat equal
    simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using numeric
  · intro equal
    apply BitVec.eq_of_toNat_eq
    rw [Recipe.reg_toNat,equal]
    rfl

theorem row_memory (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (Certificate.source cursor.index::rest) source)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source cursor.index) source.machine, AccessAllowed source event)
    (form : semanticForm (Certificate.source cursor.index) (selected cursor.index) = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source cursor.index = .memory load size rt rn mode)
    (after : Symbolic.Pair) (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  obtain ⟨off,rfl⟩ := source_offset cursor.index cursor.bounds.2.2 load size rt rn mode actual
  have sourceForm := source_memory_form cursor.index cursor.bounds.2.2
  rw [actual] at sourceForm
  obtain ⟨scalar,rtBound,rnBound⟩ := memory_registers load size rt rn (.offset off) sourceForm
  let rv : Fin 31 := ⟨rt.toNat,rtBound⟩
  let nv : Fin 31 := ⟨rn.toNat,rnBound⟩
  have rtEq : Recipe.reg rv = rt := physical_reg rt rtBound
  have rnEq : Recipe.reg nv = rn := physical_reg rn rnBound
  rw [←rtEq,←rnEq] at actual
  by_cases saved : rv.val = 30
  · have register : rv = (30 : Fin 31) := Fin.ext saved
    rw [register,show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl] at actual
    obtain ⟨rfl,baseEq,alignment,limit,member⟩ := saved_shape cursor.index cursor.bounds.2.2 load size (Recipe.reg nv) off actual
    rw [baseEq] at actual
    have chosen := selected_saved cursor.index cursor.bounds.2.2 load off actual
    obtain ⟨left,right,_left,_right,_common,outcome⟩ := memory_replay cursor.index cursor.before after load .x 30 6 30 6 off (.offset off) actual chosen checked
    rcases outcome with ⟨rfl,result⟩ | ⟨rfl,result,_payload⟩
    · have allowed := safe ⟨true,(Arm64.address source.machine 6 (.offset off)).1,8⟩ (by
        rw [actual]
        simp only [Lower.accesses,Arm64.Size.bytes,List.mem_singleton])
      obtain ⟨_nowrap,_region,_member,_regionNoWrap,_lower,_upper,initialized⟩ := allowed
      have first := initialized 0 (by change (0 : Nat) < 8; decide)
      have address : (Arm64.address source.machine 6 (.offset off)).1+BitVec.ofNat 64 0 = run.a.frames+off := by
        change source.machine.readX 6 true+off+0 = _
        rw [show source.machine.readX 6 true = source.machine.x 6 from rfl,invariant.heap.sourceBase]
        bv_omega
      rw [address] at first
      exact row_saved_load run cursor source target invariant off actual member first after result
    · cases result
      exact row_saved_store run cursor source target invariant off actual alignment limit member
  · cases chosen : selected cursor.index with
    | none =>
      have loaded := removed_load cursor.index cursor.bounds.2.2 load size (Recipe.reg rv) (Recipe.reg nv) off actual chosen
      cases loaded
      have result := removed_memory_replay cursor.index cursor.before after size (Recipe.reg rv) (Recipe.reg nv) off actual chosen checked
      simp only [Recipe.reg_toNat] at result
      exact row_erased_load run cursor source target invariant size rv nv off scalar saved actual chosen after result
    | some instruction =>
      obtain ⟨dst,base,addr,rfl,plain⟩ := selected_memory cursor.index cursor.bounds.2.2 load size (Recipe.reg rv) (Recipe.reg nv) off actual instruction chosen
      have targetForm := target_memory_form cursor.index cursor.bounds.2.2 _ chosen
      obtain ⟨_scalar,dstBound,baseBound⟩ := memory_registers load size dst base addr targetForm
      let dv : Fin 31 := ⟨dst.toNat,dstBound⟩
      let bv : Fin 31 := ⟨base.toNat,baseBound⟩
      have dstEq : Recipe.reg dv = dst := physical_reg dst dstBound
      have baseEq : Recipe.reg bv = base := physical_reg base baseBound
      rw [←dstEq,←baseEq] at chosen
      have forms := form
      rw [actual,chosen] at forms
      have forms := memory_data_forms _ load size (Recipe.reg rv) (Recipe.reg nv) (Recipe.reg dv) (Recipe.reg bv) (.offset off) addr rfl forms
      have targetOrdinary : dv.val ≠ 30 := by
        intro equal
        exact saved ((reg_thirty rv).mp (forms.2.2.mpr ((reg_thirty dv).mpr equal)))
      obtain ⟨left,right,sourceAddress,targetAddress,equal,outcome⟩ := memory_replay cursor.index cursor.before after load size (Recipe.reg rv) (Recipe.reg nv) (Recipe.reg dv) (Recipe.reg bv) off addr actual chosen checked
      have addresses : (Arm64.address source.machine (Recipe.reg nv) (.offset off)).1 =
          (Arm64.address target.machine (Recipe.reg bv) addr).1 := by
        have first := address_data (Recipe.reg nv) (.offset off) cursor.before.source left invariant.meaning.environment source.machine invariant.meaning.sourceData forms.1 sourceAddress
        have second := address_data (Recipe.reg bv) addr cursor.before.target right invariant.meaning.environment target.machine invariant.meaning.targetData forms.2.1 targetAddress
        exact first.symm.trans ((congrArg (fun term : Term => term.eval invariant.meaning.environment) equal).trans second)
      rcases outcome with ⟨rfl,result⟩ | ⟨rfl,result,payload⟩
      · simp only [Recipe.reg_toNat] at result
        exact row_load run cursor source target invariant rest history size rv nv dv bv off addr plain scalar saved targetOrdinary actual chosen addresses after result
      · cases result
        have first := read_data cursor.before.source invariant.meaning.environment source.machine invariant.meaning.sourceData (Recipe.reg rv) false
          (by simpa only [readData,Recipe.reg_toNat] using saved)
        have second := read_data cursor.before.target invariant.meaning.environment target.machine invariant.meaning.targetData (Recipe.reg dv) false
          (by simpa only [readData,Recipe.reg_toNat] using targetOrdinary)
        rw [Recipe.read_reg] at first second
        have values : source.machine.x rv = target.machine.x dv :=
          first.symm.trans ((congrArg (fun term : Term => term.eval invariant.meaning.environment) payload).trans second)
        exact row_store run cursor source target invariant rest history size rv nv dv bv off addr plain scalar saved actual chosen addresses values

end STune.Split.Control
