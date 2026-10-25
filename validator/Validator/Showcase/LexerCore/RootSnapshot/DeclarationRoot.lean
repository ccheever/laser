import Validator.Showcase.LexerCore.RootSnapshot.DeclarationReturn
import Validator.Showcase.LexerCore.RootStructural.Todo
import Validator.Showcase.LexerCore.RootStructural.AttributeChecks

/-! [inferred] The declaration result changes one temporary; root resources stay fixed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual helper return at the declaration snapshot boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Structural
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem root_source (h : RootBuffers a c) : Source a c := by
  refine ⟨h.1,?_⟩
  simp only [Frame.buffer,h.2,entryBuffers,lexerS3,LaserFragment.program,List.find?_append]
  rfl

theorem declaration_call_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (begin finish : Nat) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (arguments : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)]) :
    ∃ t b, Checked lexerS3 a
      (.call ["$callResult123"] "declaration" [.buffer "b",.value (.local "$callArgument121"),
        .value (.local "$callArgument122")] ⟨"lexer.lsr",229,38,[]⟩) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$callResult123",.bool b)] := by
  obtain ⟨target,destination,decl⟩ := CoreRules.binding_of_decl live.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "$callResult123") =
      some ⟨"$callResult123",.bool,"$callResult123"⟩ from rfl)
  have type : target.decl.ty = .bool := congrArg Local.ty decl
  have targetBound := (live.bounds target (CoreRules.binding_member destination)).1
  have currentRank : callRank Declaration.fn.name < callRank c.frame.function := by rw [live.function]; decide
  have callerRanks : ∀ caller ∈ c.callers, callRank Declaration.fn.name < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 4 < callRank caller.frame.function at rank
    change 0 < callRank caller.frame.function
    omega
  obtain ⟨t,b,checked,frame,callers,result,_,mem,init,next,fresh,cells,trace⟩ :=
    Declaration.decl_call_checked a helpers c "$callResult123" "$callArgument121" "$callArgument122"
      ⟨"lexer.lsr",229,38,[]⟩ begin finish destination type targetBound
      (arguments ("$callArgument121",u64 begin) (by simp)) (arguments ("$callArgument122",u64 finish) (by simp)) (root_source buffers) ordered finishBound
      (fun b hb => (live.bounds b hb).1) live.fresh currentRank callerRanks
  have reads : ∀ name, name ≠ "$callResult123" → t.frame.read t.state name = c.frame.read c.state name :=
    fun name ne => read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      destination frame cells ne
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ≠ "$callResult123" := by
    simp [LaserFragment.fn_935,paramNames]
  have effect : Effect LaserFragment.fn_935 c t (fun _ => False) := by
    refine ⟨frame,callers,by omega,fresh,fun x _ => ⟨congrFun mem x,congrFun init x⟩,
      (fun x hx => by simpa only [init] using hx),?_,fun n hn _ => reads n (params n hn),trace⟩
    intro cell bound outside
    exact cells cell bound ((outside target (CoreRules.binding_member destination)).symm)
  refine ⟨t,b,checked,effect,?_,?_⟩
  · intro name member
    apply reads name
    intro eq
    subst name
    simpa [keep] using member
  · intro nv member
    have eq := List.mem_singleton.mp member
    subst nv
    exact result

#print axioms declaration_call_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
