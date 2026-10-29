import SShape.Split.Safety.Source

/-!
[inferred] Export real tuned read domains and protection of saved links.
The monitor follows the already closed tuned traversal; it does not assume
any shaped execution property.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain source provenance for the next actual image step.
-/
namespace SShape.Split.Safety.Monitor
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control STune.Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] STune.Certificate.proposal STune.Split.Control.controlLive STune.bundle SClean.bundle
  SPromote.Context.proposal

def Primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory load size rt rn mode =>
    if rt = 30 then True else
      (load = true → ∀ byte, byte < size.bytes →
        readByte a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte)) ∧
      (load = false → SPromote.Scope.Outside a.frames SPromote.Context.links
        (Arm64.address state.machine rn mode).1 size.bytes)
  | _ => True

def Path (a : EntryInput) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => Primitive a instruction state ∧ Path a rest (Word.exec instruction state)

theorem path_append (a : EntryInput) (left right : List Instr) (state : FragmentV1Machine.State) :
    Path a (left++right) state ↔ Path a left state ∧ Path a right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction rest ih => simp [Path,Word.execute,ih,and_assoc]

theorem row_memory (run : STune.Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (STune.Certificate.source cursor.index::rest) source)
    (form : semanticForm (STune.Certificate.source cursor.index) (selected cursor.index) = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : STune.Certificate.source cursor.index = .memory load size rt rn mode)
    (after : STune.Symbolic.Pair) (checked : STune.Symbolic.step cursor.index cursor.before = some after) :
    ∀ instruction, selected cursor.index = some instruction → Primitive run.a instruction target := by
  intro instruction chosen
  obtain ⟨off,rfl⟩ := source_offset cursor.index cursor.bounds.2.2 load size rt rn mode actual
  obtain ⟨dst,base,addr,rfl,plain⟩ := selected_memory cursor.index cursor.bounds.2.2 load size rt rn off actual instruction chosen
  by_cases saved : dst = 30
  · simp only [Primitive,saved,↓reduceIte]
  · have sourceForm := source_memory_form cursor.index cursor.bounds.2.2
    rw [actual] at sourceForm
    obtain ⟨scalar,rtBound,rnBound⟩ := memory_registers load size rt rn (.offset off) sourceForm
    have targetForm := target_memory_form cursor.index cursor.bounds.2.2 _ chosen
    obtain ⟨_scalar,dstBound,baseBound⟩ := memory_registers load size dst base addr targetForm
    let rv : Fin 31 := ⟨rt.toNat,rtBound⟩
    let nv : Fin 31 := ⟨rn.toNat,rnBound⟩
    let dv : Fin 31 := ⟨dst.toNat,dstBound⟩
    let bv : Fin 31 := ⟨base.toNat,baseBound⟩
    have rtEq : Recipe.reg rv = rt := physical_reg rt rtBound
    have rnEq : Recipe.reg nv = rn := physical_reg rn rnBound
    have dstEq : Recipe.reg dv = dst := physical_reg dst dstBound
    have baseEq : Recipe.reg bv = base := physical_reg base baseBound
    rw [←rtEq,←rnEq] at actual
    rw [←dstEq,←baseEq] at chosen
    have forms := form
    rw [actual,chosen] at forms
    have forms := memory_data_forms _ load size (Recipe.reg rv) (Recipe.reg nv) (Recipe.reg dv) (Recipe.reg bv) (.offset off) addr rfl forms
    have ordinary : rv.val ≠ 30 := by
      intro equal
      apply saved
      rw [←dstEq]
      exact forms.2.2.mp ((reg_thirty rv).mpr equal)
    obtain ⟨left,right,sourceAddress,targetAddress,equal,_outcome⟩ := memory_replay cursor.index cursor.before after load size (Recipe.reg rv) (Recipe.reg nv) (Recipe.reg dv) (Recipe.reg bv) off addr actual chosen checked
    have addresses : source.machine.x nv+off = (Arm64.address target.machine base addr).1 := by
      have first := address_data (Recipe.reg nv) (.offset off) cursor.before.source left invariant.meaning.environment source.machine invariant.meaning.sourceData forms.1 sourceAddress
      have second := address_data (Recipe.reg bv) addr cursor.before.target right invariant.meaning.environment target.machine invariant.meaning.targetData forms.2.1 targetAddress
      rw [baseEq] at second
      have address : (Arm64.address source.machine (Recipe.reg nv) (.offset off)).1 = source.machine.x nv+off := by
        simp only [Arm64.address,Recipe.read_reg]
      rw [address] at first
      exact first.symm.trans ((congrArg (fun term : SClean.Expressions.Term => term.eval invariant.meaning.environment) equal).trans second)
    simp only [Primitive,if_neg saved]
    constructor
    · intro loaded
      subst load
      rw [←addresses]
      exact history_read_domain run cursor.index cursor.bounds.2.2 rest source history size rv nv off scalar ordinary actual invariant.heap.sourceBase
    · intro stored
      subst load
      rw [←addresses]
      exact history_store_outside run cursor.index cursor.bounds.2.2 rest source history size rv nv off scalar ordinary actual invariant.heap.sourceBase

theorem row (run : STune.Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (STune.Certificate.source cursor.index::rest) source)
    (after : STune.Symbolic.Pair) (checked : STune.Symbolic.step cursor.index cursor.before = some after) :
    Path run.a (selected cursor.index).toList target := by
  cases chosen : selected cursor.index with
  | none => trivial
  | some instruction =>
    refine ⟨?_,trivial⟩
    have flow := flow_checked cursor.index cursor.bounds.2.2
    have form := (Bool.and_eq_true_iff.mp flow).2
    have access := checked_access cursor.index cursor.bounds.2.2
    generalize actual : STune.Certificate.source cursor.index = candidate at form
    cases candidate with
    | memory load size rt rn mode =>
      apply row_memory run cursor source target invariant rest history _ load size rt rn mode actual after checked instruction chosen
      rw [actual]
      exact form
    | _ =>
      all_goals
        cases instruction <;> first | trivial | (simp [STune.Checker.accessShape,actual,chosen] at access)


theorem trace (run : STune.Run) (instructions : List Instr) (source target : FragmentV1Machine.State)
    (history : History run instructions source) (heap : Heap run source target)
    (state : Active run source target ∨ Finished run source target)
    (located : Word.Located SClean.cleanImage instructions source) (safe : Word.Safe instructions source)
    (returned : (Word.execute instructions source).machine.pc = host run) :
    Path run.a (STune.project instructions source) target := by
  induction instructions generalizing source target with
  | nil => trivial
  | cons instruction rest ih =>
    rcases state with ⟨cursor,⟨invariant⟩⟩ | finished
    · have current := source_current run source target heap cursor.index cursor.bounds.2.2 invariant.pcs.1 instruction located.1
      subst instruction
      obtain ⟨after,checked,reached,extra⟩ := cursor.step
      have first := row run cursor source target invariant rest history after checked
      have result := row_step call_member run cursor source target invariant rest history safe.1
        (flow_checked cursor.index cursor.bounds.2.2) extra after checked
      have next := graph_advance replay_checked run cursor source target invariant after reached result.1 result.2
      have tail := ih (Word.exec (STune.Certificate.source cursor.index) source) (optional (selected cursor.index) target)
        history.next result.1.heap next located.2 safe.2 returned
      rw [project_head run cursor source target invariant rest,path_append]
      refine ⟨first,?_⟩
      rw [optional_execute]
      exact tail
    · exact False.elim (host_unlocated run source target heap finished.1 instruction located.1)

theorem tuned (run : STune.Run) : Path run.a run.tuned run.target := by
  obtain ⟨history⟩ := initial_history run
  have returned := run.returned
  rw [reference_host run] at returned
  exact trace run run.instructions (STune.Reference.state run.a run.target) run.target history
    (initial_heap run) (Or.inl (initial_active replay_checked run)) run.located run.safe returned

theorem source (run : SShape.Run) : Path run.a run.instructions (SShape.Reference.state run.a run.target) := by
  obtain ⟨old,input,state,instructions⟩ := source_antecedent run
  have result := tuned old
  rw [input,state,instructions] at result
  exact result

#print axioms source
end SShape.Split.Safety.Monitor
