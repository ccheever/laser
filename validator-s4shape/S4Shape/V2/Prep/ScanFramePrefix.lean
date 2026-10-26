import S4Shape.V2.Prep.ScanFrameSource

-- @ref LLP 0002.003#118-s4-the-route — a pending frozen frame guard lies before its parent's local return; replay only the four sequence steps and first scalar assignment.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem nested_before_return {writes : Addr → Prop} (ready : FrameReady fn entry)
    (old : OldActivation lexerS3 entry.frame entry.state.nextCell)
    (run : FrozenRun fn a entry writes mutable)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (suspended : ∃ saved ∈ c.callers, saved.frame = entry.frame) : count < run.count := by
  apply Nat.lt_of_not_ge
  intro bound
  have suffix_ := cancel_prefix run.segment.path reached bound
  have exclude : ∀ saved ∈ run.exit.callers, saved.frame ≠ entry.frame := by
    rw [run.effect.2.1]
    exact ready_callers_exclude ready
  obtain ⟨saved,member,same⟩ := suspended
  generalize remainingEq : count-run.count = remaining at suffix_
  cases suffix_ with
  | refl => exact exclude saved member same
  | cons first later =>
    have returned : ∃ es rest, run.exit.todo = .stmt (.ret es) :: rest := by
      cases run.segment with
      | returned _ pending _ _ => exact ⟨_,_,pending⟩
    obtain ⟨es,rest,pending⟩ := returned
    have absent := frameAbsent_steps old (Nat.le_trans run.effect.2.2.1 (step_nextCell_mono first))
      (return_next_frameAbsent pending run.effect.1 exclude first) later
    exact absent.2 saved member same

 def seqLeft : Stmt → Stmt | .seq left _ => left | _ => .skip
 def seqRight : Stmt → Stmt | .seq _ right => right | _ => .skip
 def guardCode : Stmt := .guard (.binary .lt .unsigned (.local "$index0") (.len "toks"))
    ⟨"scan.lsr",51,3,[]⟩ "E_INDEX_OUT_OF_RANGE"
 def firstRest : Stmt := seqRight (seqLeft (seqLeft LaserFragment.fn_946.body))
 def secondStore : Stmt := seqRight (seqLeft LaserFragment.fn_946.body)
 def laterStores : Stmt := seqRight LaserFragment.fn_946.body
 def guardTasks : List Task := [.stmt guardCode,.stmt firstRest,.stmt secondStore,.stmt laterStores]
 def guardPoint (a : EntryInput) (c : Config) (index : BitVec 64) (depth : BitVec 32) : Config :=
   let base := frameCallee a c index.toNat depth
   {base with state := base.state.setCell (c.state.nextCell+2) (.bits .w64 index), todo := guardTasks}

 theorem guard_prefix (a : EntryInput) (c : Config) (index : BitVec 64) (depth : BitVec 32) :
    Steps lexerS3 5 {frameCallee a c index.toNat depth with todo := [.stmt LaserFragment.fn_946.body]}
      (guardPoint a c index depth) := by
  let base := frameCallee a c index.toNat depth
  have shape : LaserFragment.fn_946.body = .seq (.seq (.seq (.seq
      (.assign "$index0" (.local "at@1288")) guardCode) firstRest) secondStore) laterStores := rfl
  have sequences : Steps lexerS3 4 {base with todo := [.stmt LaserFragment.fn_946.body]}
      {base with todo := .stmt (.assign "$index0" (.local "at@1288")) :: guardTasks} := by
    rw [shape]
    exact .cons (by rfl) (.cons (by rfl) (.cons (by rfl) (.single (by rfl))))
  apply sequences.trans (.single ?_)
  simp [guardPoint,base,frameCallee,frameFrame,guardTasks,step,perform,performStmt,
    Frame.write,Frame.read,Frame.binding,List.find?,State.setCell,Showcase.FragmentV1.eval,
    Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,u64,BitVec.ofNat_toNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem guard_bound (capacity : a.tokenCapacity < 2^53)
    (next : step lexerS3 (guardPoint a c index depth) = .next t) : index.toNat < a.tokenCapacity := by
  apply Nat.lt_of_not_ge
  intro invalid
  have cap64 : a.tokenCapacity < 18446744073709551616 := by omega
  have capValue : (BitVec.ofNat 64 a.tokenCapacity).toNat = a.tokenCapacity := Nat.mod_eq_of_lt cap64
  have notLt : ¬ index.toNat < a.tokenCapacity := by omega
  simp [guardPoint,guardTasks,guardCode,frameCallee,frameFrame,step,perform,performStmt,
    evalBool,Showcase.FragmentV1.eval,Frame.read,Frame.binding,Frame.buffer,List.find?,State.setCell,
    tokenBuffer,cap64,capValue,unsigned_lt,u64,BitVec.toNat_ofNat,Nat.mod_eq_of_lt cap64,notLt,
    Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] at next

#print axioms guard_prefix
#print axioms guard_bound
end S4Shape.Callee.ScanTemplateSites
