import Validator.Showcase.LexerCore.NumberReturn
import Validator.Showcase.LexerCore.ScanEndpointSites

/-!
[observed] The overflow call is exactly the frozen exponent-acceptance site.
[inferred] NumberSlice is supplied by the numeric-loop proof, not assumed at
scan entry. The local call boundary preserves the scan state.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exponent helper summary composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def numberSite : EndpointSite :=
  ⟨"$callResult206","$callArgument204","$callArgument205",⟨"lexer.lsr",110,22,[]⟩⟩

def numberStatement : Stmt := .call [numberSite.destination] "number_overflows"
  [.buffer "b",.value (.local numberSite.firstArgument),.value (.local numberSite.lastArgument)] numberSite.site

def numberSites : Stmt → List EndpointSite
  | .seq left right => numberSites left ++ numberSites right
  | .ite prep _ yes no => numberSites prep ++ numberSites yes ++ numberSites no
  | .while prep _ _ body => numberSites prep ++ numberSites body
  | .call [dst] "number_overflows" [.buffer "b",.value (.local begin),.value (.local finish)] site => [⟨dst,begin,finish,site⟩]
  | _ => []

 theorem number_site_frozen : numberSites LaserFragment.fn_934.body = [numberSite] := rfl

 theorem number_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat)
    (begin limit : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (arguments : Inputs c [(numberSite.firstArgument,u64 begin),
      (numberSite.lastArgument,u64 limit)])
    (number : NumberSlice a c.state.mem begin limit) :
    ∃ t result, Checked lexerS3 a (numberStatement) c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state numberSite.destination = .ok (.bool result) ∧
      (∀ name, name ≠ numberSite.destination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : LaserFragment.fn_934.locals.find? (·.name == numberSite.destination) =
      some ⟨numberSite.destination,.bool,numberSite.destination⟩ := rfl
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape declared
  have rankBound : callRank LaserFragment.fn_938.name < 3 := by decide
  have currentRank : callRank LaserFragment.fn_938.name < callRank c.frame.function := by
    rw [live.function]; exact rankBound
  have ranks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_938.name < callRank caller.frame.function := by
    intro caller hc
    have outer := live.callers caller hc
    change 3 < callRank caller.frame.function at outer
    omega
  obtain ⟨t,result,checked,frame,callers,resultRead,mem,init,next,fresh,cells,trace⟩ :=
    number_call_checked a helpers c numberSite.destination
      numberSite.firstArgument numberSite.lastArgument numberSite.site
      begin limit binding (by rw [decl]) (live.bounds target (binding_member binding)).1
      (arguments (numberSite.firstArgument,u64 begin) (by simp))
      (arguments (numberSite.lastArgument,u64 limit) (by simp)) inv.1 inv.2.2.1 number
      (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have reads : ∀ name, name ≠ numberSite.destination →
      t.frame.read t.state name = c.frame.read c.state name := by
    intro name different
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      binding frame cells different
  have afterLive := live.after frame callers (show c.state.nextCell ≤ t.state.nextCell from by omega) fresh
  have callEffect : Effect LaserFragment.fn_934 c t (fun _ => False) := by
    refine ⟨frame,callers,by omega,fresh,?_,?_,?_,?_,trace⟩
    · intro addr _; exact ⟨congrFun mem addr,congrFun init addr⟩
    · intro addr wasInitialized; simpa only [init] using wasInitialized
    · intro cell old outside
      exact cells cell old ((outside target (binding_member binding)).symm)
    · intro name param _
      apply reads name
      simp [LaserFragment.fn_934,paramNames,numberSite] at param ⊢ <;>
        rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  rcases inv with ⟨src,tokens,pool,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have stateNotDest : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)],
      nv.1 ≠ numberSite.destination := by simp [numberSite,LexState.values]
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs.congr frame (fun name value hm => reads name (stateNotDest _ hm))
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [reads "bad_col@1360" (by decide)]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨t,result,checked,afterLive,?_,callEffect,resultRead,reads⟩
  exact ⟨source_of_same_bytes src frame mem init,tokens_of_same_bytes tokens frame mem init,
    pool_of_same_bytes pool frame mem init,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix mem init,credit,room,tail⟩


#print axioms number_site_frozen
#print axioms number_preserves_scan
end Validator.Showcase.FragmentV1.Lexer.Scan
