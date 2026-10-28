import S6.LexSpans.CopyLoopJoint
import S6.LexSpans.ReadEffects
import Validator.Showcase.LexerCore.RootSnapshot.CopyTail

/-!
[inferred] Complete snapshot copying and fresh refusal initialization, retaining
the saved resources, actual source Scope, and physical-line coordinate roots.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired snapshot copy tail.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic S6.Surface S6.Pilot S6.ScanLine
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyTailSource : List Surface.Stmt :=
  [.forRange "j" (.num .size 0) (.var "count") copyBodySource,
   .binding true "refusal" (some (.int .u32)) (.num .u32 0)]

theorem copy_tail_joint (a : EntryInput) (c : Config) (s : LexState) (count depth : Nat)
    (view : RootView a c source s count) (stack : IndentStack a c a.scratch count s.base)
    (depthBound : depth ≤ s.base)
    (savedCountSource : machineRead source.context source.loans "saved_count" = .ok (Val.nat .size count))
    (savedDepthSource : machineRead source.context source.loans "saved_depth" = .ok (Val.nat .size depth))
    (savedReads : Inputs c [("saved_count@6571",u64 count),("saved_depth@6599",u64 depth)]) :
    ∃ t final, Checked lexerS3 a (right snapshot) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final s count ∧
      IndentStack a t a.scratch count s.base ∧ SavedSnapshot a t count depth s.base ∧
      Keeps refusalKeep c t ∧ Inputs t [("refusal@6753",u32 0)] ∧
      ScanLine.Prefix fullLayouts fullProgram copyTailSource source .normal final ∧ RootRest source final ∧
      machineRead final.context final.loans "refusal" = .ok (Val.nat .u32 0) ∧
      ((final.readonly.contains "refusal" || final.loans.contains "refusal") = false) ∧
      machineRead final.context final.loans "saved_count" = .ok (Val.nat .size count) ∧
      machineRead final.context final.loans "saved_depth" = .ok (Val.nat .size depth) := by
  have current := view.ir
  have start : Inputs c (rangeEnv count) := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp)
  let d1 := {c with todo := .stmt (right (right snapshot)) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a copySetup d1 keep (Split.live_todo current.2.1 _)
    keep_params start (copy_setup_exec count)
  have i1 := snapshot_inputs a1 (xs := rangeAfter count) (by simp [rangeAfter,rangeEnv,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt copyLoop :: .stmt refusalSetup :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := pure_checked a cursorSetup d2 keep (Split.live_todo l1 _)
    keep_params i1 (cursor_setup_exec count)
  have i2 := snapshot_inputs a2 (xs := copyHeaderEnv 0 count)
    (by simp [rangeAfter,rangeEnv,copyHeaderEnv,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m2 (fun _ => False) := e1.trans e2
  have kpure : Keeps keep c m2 := k1.trans k2
  have cm2 := current_after_scalar current epure (immutable_trans h1.immutable h2.immutable) (Keeps.state kpure)
  have sm2 := stack_after_pure epure stack
  let d3 := {m2 with todo := .stmt refusalSetup :: c.todo}
  have view2 := view.scalar_effect (immutable_trans h1.immutable h2.immutable) epure kpure
  obtain ⟨m3,copiedScope,h3,path3,view3,s3,saved3,copySource,copyRoots,copyLocals,k3⟩ :=
    copy_loop_joint (view2.with_todo (todo := d3.todo)) sm2 i2
  have e3 := path3.effect
  have cm3 := view3.ir
  have l3 := cm3.2.1
  let d4 := {m3 with todo := c.todo}
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ refusalKeep := by
    simp [LaserFragment.fn_935,paramNames,refusalKeep,keep]
  obtain ⟨t,h4,l4,e4,a4,k4⟩ := pure_checked a refusalSetup d4 refusalKeep (Split.live_todo l3 _)
    subset (by intro nv hm; contradiction) refusal_exec
  have stateSubset : ∀ name ∈ stateKeep, name ∈ refusalKeep := by
    simp [stateKeep,LexState.names,refusalKeep,keep]
  have cm4 := current_after_scalar cm3 e4 h4.immutable (fun name hm => k4 name (stateSubset name hm))
  have kept : Keeps refusalKeep c t := by
    intro name hm
    have inside : name ∈ keep := (List.mem_filter.mp hm).1
    exact (k4 name hm).trans ((k3 name inside).trans (kpure name inside))
  have consumed4 : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [kept "consumed@5293" (by simp [refusalKeep,keep])]
    exact view.irConsumed ("consumed@5293",u64 a.n) (by simp)
  have heap4 : Joint.Entry.heap t copiedScope :=
    ⟨(funext fun addr => (e4.2.2.2.2.1 addr (by simp)).1).trans view3.heap.1,
      (funext fun addr => (e4.2.2.2.2.1 addr (by simp)).2).trans view3.heap.2⟩
  let final := bind copiedScope "refusal" true (Val.nat .u32 0)
  have beforeBind := view3.at_ir cm4 consumed4 heap4
  have viewFinal : RootView a t final s count := beforeBind.bind_aux (by decide) (by decide)
  have bindingPath : ScanLine.Prefix fullLayouts fullProgram
      [.binding true "refusal" (some (.int .u32)) (.num .u32 0)] copiedScope .normal final :=
    ScanLine.Prefix.binding (ExprPath.num (k := .u32) (n := 0) (by decide)) ScanLine.Prefix.nil
  have roots : RootRest source final := copyRoots.trans
    (RootRest.local (S6.ScanLine.LocalEffect.bind (writes := ["refusal"]) (by simp)) (by simp [rootWorkingNames]))
  refine ⟨t,final,?_,(epure.weaken (fun _ h => False.elim h)).trans
      (e3.trans (e4.weaken (fun _ h => False.elim h))),
    viewFinal,stack_after_pure e4 s3,?_,kept,?_,copySource.append bindingPath,roots,
    read_bind_scalar (view3.params.locals "refusal" (by decide)),
    writable_bind_mutable (view3.params.locals "refusal" (by decide)),
    (read_bind_other (s := copiedScope) (name := "refusal") (other := "saved_count") (mutable_ := true) (value := Val.nat .u32 0) (by decide)).trans ((copyLocals "saved_count" (by decide)).trans savedCountSource),
    (read_bind_other (s := copiedScope) (name := "refusal") (other := "saved_depth") (mutable_ := true) (value := Val.nat .u32 0) (by decide)).trans ((copyLocals "saved_depth" (by decide)).trans savedDepthSource)⟩
  · change Checked lexerS3 a (.seq copySetup (.seq (.seq cursorSetup copyLoop) refusalSetup)) c .normal [] t
    exact checked_seq h1 (checked_seq (checked_seq h2 h3) h4)
  · refine ⟨stack_after_pure e4 saved3,depthBound,?_⟩
    intro nv hm
    rw [kept nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl <;> simp [refusalKeep,keep])]
    exact savedReads nv hm
  · apply snapshot_inputs a4
    simp [Symbolic.read,Option.toExcept]


#print axioms copy_tail_joint
end S6.LexSpans
