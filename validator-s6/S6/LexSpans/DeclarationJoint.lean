import S6.LexSpans.DeclarationYes
import S6.LexSpans.DeclarationPrep
import Validator.Showcase.LexerCore.RootSnapshot.Declaration

/-!
[inferred] Complete source/IR declaration recovery, including the skipped arm,
the depth write, the manual token path, and the actual emit_fields fallback.
-- @ref LLP 0002.003.001#8-the-s6-pilot — declaration recovery composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic S6.Surface S6.Pilot S6.ScanLine
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem declaration_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (c : Config) (s : LexState) (count indent begin finish : Nat)
    (view : RootView a c source s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (depthBound : s.depth ≤ s.base) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentSource : machineRead source.context source.loans "indent" = .ok (Val.nat .size indent))
    (posSource : machineRead source.context source.loans "pos" = .ok (Val.nat .size begin))
    (endSource : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t after final, Checked lexerS3 a declaration c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep c t ∧
      ScanLine.Prefix fullLayouts fullProgram [.branch declarationCondition declarationYesSource []] source .normal final ∧ RootRest source final := by
  have current := view.ir
  let d := {c with todo := .branch declCond declYes .skip :: c.todo}
  obtain ⟨m,b,hp,ep,kp,rp,positive,sourceTest⟩ := declaration_prep_joint a helpers d s count indent begin finish
    (view.with_todo (todo := d.todo)) indentBound ordered finishBound indentSource posSource endSource indentRead coords
  have cm := current_after_scalar current ep hp.immutable (Keeps.state kp)
  have sm := stack_after_pure ep stack
  have test : evalBool m.frame m.state declCond = .ok b := by
    have read := rp ("$shortCircuitResult120",.bool b) (by simp)
    change (m.frame.read m.state "$shortCircuitResult120" >>= Value.asBool) = .ok b
    rw [read]
    rfl
  have viewM := (view.with_todo (todo := d.todo)).scalar_ir hp ep kp
  let next := {m with todo := c.todo}
  have branch : ∃ t after final, Checked lexerS3 a (if b then declYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ RootView a t final after count ∧
      IndentStack a t a.scratch count s.base ∧ Ledger a after count ∧
      after.nref=s.nref ∧ after.line=s.line ∧ after.base=s.base ∧ after.depth≤s.base ∧ Keeps postKeep next t ∧
      ScanLine.Prefix fullLayouts fullProgram [.branch declarationCondition declarationYesSource []] source .normal final ∧ RootRest source final := by
    cases flag : b with
    | false =>
      refine ⟨next,s,source,?_,Split.effect_refl (Split.live_todo cm.2.1 _),viewM.with_todo,sm,ledger,rfl,rfl,rfl,depthBound,Keeps.refl _ _,
        ScanLine.Prefix.branch (by simpa only [flag] using sourceTest) ScanLine.Prefix.nil,RootRest.refl⟩
      simpa only [flag,Bool.false_eq_true,↓reduceIte] using checked_skip lexerS3 a next
    | true =>
      have pos := positive flag
      obtain ⟨t,final,h,e,ct,st,k,sourcePath,roots⟩ := declaration_yes_joint a helpers next s count (viewM.with_todo (todo := next.todo)) sm ledger pos
      exact ⟨t,resetState s,final,by simpa only [flag,↓reduceIte] using h,e,ct,st,
        ledger_reset ledger pos,rfl,rfl,rfl,by simp [resetState],k,
        ScanLine.Prefix.branch (by simpa only [flag] using sourceTest) (by simpa only [ite_true,List.append_nil] using sourcePath),roots⟩
  obtain ⟨t,after,final,hb,eb,ct,st,lt,nref,line,base,depth,keepAfter,sourcePath,roots⟩ := branch
  refine ⟨t,after,final,?_,(ep.weaken (fun _ h => False.elim h)).trans eb,ct,st,lt,nref,line,base,depth,?_,sourcePath,roots⟩
  · rw [declaration_shape]
    exact checked_ite declCond hp test hb
  · intro name member
    exact (keepAfter name member).trans (kp name (List.mem_filter.mp member).1)


#print axioms declaration_joint
end S6.LexSpans
