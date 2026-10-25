import Validator.Showcase.LexerCore.EndpointReturn
import Validator.Showcase.LexerCore.LiveFrame

/-!
[observed] Both source endpoint calls below are selected from fn_934 itself.
[inferred] Their local boundaries preserve the scan invariant; branch routing
and the subsequent cursor assignment are separate composition obligations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frozen endpoint call-site admission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

structure EndpointSite where
  destination : Name
  firstArgument : Name
  lastArgument : Name
  site : Site
  deriving Repr,DecidableEq

def endpointSite : EndpointHelper → EndpointSite
  | .ident => ⟨"$callResult71","$callArgument69","$callArgument70",⟨"lexer.lsr",83,9,[]⟩⟩
  | .vendor => ⟨"$callResult40","$callArgument38","$callArgument39",⟨"lexer.lsr",74,7,[]⟩⟩

def endpointStatement (which : EndpointHelper) : Stmt :=
  .call [(endpointSite which).destination] which.fn.name
    [.buffer "b",.value (.local (endpointSite which).firstArgument),
      .value (.local (endpointSite which).lastArgument)] (endpointSite which).site

def endpointSites (which : EndpointHelper) : Stmt → List EndpointSite
  | .seq left right => endpointSites which left ++ endpointSites which right
  | .ite prep _ yes no => endpointSites which prep ++ endpointSites which yes ++ endpointSites which no
  | .while prep _ _ body => endpointSites which prep ++ endpointSites which body
  | .call [dst] name [.buffer "b",.value (.local begin),.value (.local finish)] site =>
      if name = which.fn.name then [⟨dst,begin,finish,site⟩] else []
  | _ => []

 theorem endpoint_sites_frozen (which : EndpointHelper) :
    endpointSites which LaserFragment.fn_934.body = [endpointSite which] := by cases which <;> rfl

 theorem endpoint_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat)
    (which : EndpointHelper) (begin limit : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (arguments : Inputs c [((endpointSite which).firstArgument,u64 begin),
      ((endpointSite which).lastArgument,u64 limit)])
    (ordered : begin ≤ limit) (limitBound : limit ≤ a.n) :
    ∃ t result, Checked lexerS3 a (endpointStatement which) c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state (endpointSite which).destination = .ok (u64 result) ∧
      EndpointGuarantee which a c.state.mem begin limit result ∧
      (∀ name, name ≠ (endpointSite which).destination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : LaserFragment.fn_934.locals.find? (·.name == (endpointSite which).destination) =
      some ⟨(endpointSite which).destination,.int .w64 .unsigned .size,(endpointSite which).destination⟩ := by
    cases which <;> rfl
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape declared
  have rankBound : callRank which.fn.name < 3 := by cases which <;> decide
  have currentRank : callRank which.fn.name < callRank c.frame.function := by
    rw [live.function]; exact rankBound
  have ranks : ∀ caller ∈ c.callers, callRank which.fn.name < callRank caller.frame.function := by
    intro caller hc
    have outer := live.callers caller hc
    change 3 < callRank caller.frame.function at outer
    omega
  obtain ⟨t,result,checked,frame,callers,resultRead,guarantee,mem,init,next,fresh,cells,trace⟩ :=
    endpoint_call_checked which a helpers c (endpointSite which).destination
      (endpointSite which).firstArgument (endpointSite which).lastArgument (endpointSite which).site
      begin limit binding (by rw [decl]) (live.bounds target (binding_member binding)).1
      (arguments ((endpointSite which).firstArgument,u64 begin) (by simp))
      (arguments ((endpointSite which).lastArgument,u64 limit) (by simp)) inv.1 ordered limitBound
      (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have reads : ∀ name, name ≠ (endpointSite which).destination →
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
      cases which <;> simp [LaserFragment.fn_934,paramNames,endpointSite] at param ⊢ <;>
        rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  rcases inv with ⟨src,tokens,pool,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have stateNotDest : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)],
      nv.1 ≠ (endpointSite which).destination := by cases which <;> simp [endpointSite,LexState.values]
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs.congr frame (fun name value hm => reads name (stateNotDest _ hm))
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [reads "bad_col@1360" (by cases which <;> decide)]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨t,result,checked,afterLive,?_,callEffect,resultRead,guarantee,reads⟩
  exact ⟨source_of_same_bytes src frame mem init,tokens_of_same_bytes tokens frame mem init,
    pool_of_same_bytes pool frame mem init,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix mem init,credit,room,tail⟩

#print axioms endpoint_sites_frozen
#print axioms endpoint_preserves_scan
end Validator.Showcase.FragmentV1.Lexer.Scan
