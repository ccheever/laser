import S4Shape.V2.Prep.RootDeclarationPrepCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover both actual declaration branches with S3's frozen short-circuit execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_declaration_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt declaration :: c.todo}) (count indent begin finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (depthBound : s.depth ≤ s.base) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t after, Checked lexerS3 a declaration c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep c t ∧ RootCoveredPath a entry {c with todo := .stmt declaration :: c.todo} t := by
  let d := {c with todo := .branch declCond declYes .skip :: c.todo}
  obtain ⟨m,b,hp,ep,kp,rp,positive,covp⟩ := root_declaration_prep_covered a helpers d s pre
    (source.after (root_covered_todo_step (a := a) (entry := entry) (Split.live_todo current.2.1 _) (by rw [declaration_shape]; rfl))) count indent begin finish
    (current_todo current _) indentBound ordered finishBound indentRead coords
  have cm := current_after_scalar current ep hp.immutable (Keeps.state kp)
  have sm := stack_after_pure ep stack
  have test : evalBool m.frame m.state declCond = .ok b := by
    have read := rp ("$shortCircuitResult120",.bool b) (by simp)
    change (m.frame.read m.state "$shortCircuitResult120" >>= Value.asBool) = .ok b
    rw [read]
    rfl
  let next := {m with todo := c.todo}
  have prefix_ := root_covered_ite_prefix current.2.1 covp (normal_todo hp) test
  change RootCoveredPath a entry {c with todo := .stmt declaration :: c.todo} _ at prefix_
  have branch : ∃ t after, Checked lexerS3 a (if b then declYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep next t ∧
      RootCoveredPath a entry {next with todo := .stmt (if b then declYes else .skip) :: next.todo} t := by
    cases flag : b with
    | false =>
      refine ⟨next,s,?_,Split.effect_refl (Split.live_todo cm.2.1 _),current_todo cm _,sm,ledger,rfl,rfl,rfl,depthBound,Keeps.refl _ _,?_⟩
      · simpa only [flag,Bool.false_eq_true,↓reduceIte] using checked_skip lexerS3 a next
      · simpa only [flag,Bool.false_eq_true,ite_false] using
          (root_covered_todo_step (a := a) (entry := entry) (Split.live_todo cm.2.1 _)
            (Validator.Showcase.FragmentV1.step_skip lexerS3 next))
    | true =>
      have pos := positive flag
      obtain ⟨t,h,e,ct,st,k,cov⟩ := root_declaration_yes_covered a helpers next s pre
        (by simpa only [flag,ite_true] using source.after prefix_) count (current_todo cm _) sm ledger pos
      exact ⟨t,resetState s,by simpa only [flag,↓reduceIte] using h,e,ct,st,
        ledger_reset ledger pos,rfl,rfl,rfl,by simp [resetState],k,by simpa only [flag,ite_true] using cov⟩
  obtain ⟨t,after,hb,eb,ct,st,lt,nref,line,base,depth,keepAfter,covb⟩ := branch
  refine ⟨t,after,?_,(ep.weaken (fun _ h => False.elim h)).trans eb,ct,st,lt,nref,line,base,depth,?_,prefix_.trans covb⟩
  · rw [declaration_shape]
    exact checked_ite declCond hp test hb
  · intro name member
    exact (keepAfter name member).trans (kp name (List.mem_filter.mp member).1)


#print axioms root_declaration_covered
end S4Shape.Callee
