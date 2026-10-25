import Validator.Showcase.LexerCore.AtCall
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] The same checked preparation/return rule discharges all three frozen
lookahead boundaries. Call arguments are reads established by their preceding
assignments; no index bound is required by `at`.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual frozen call-site admission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

inductive AtSite where
  | comment | colorWord | colorDash
  deriving Repr,DecidableEq

structure LookaheadSite where
  destination : Name
  argument : Name
  site : Site
  deriving Repr,DecidableEq

def lookaheadSite : AtSite → LookaheadSite
  | .comment => ⟨"$callResult22","$callArgument21",⟨"lexer.lsr",68,19,[]⟩⟩
  | .colorWord => ⟨"$callResult329","$callArgument328",⟨"lexer.lsr",153,76,[]⟩⟩
  | .colorDash => ⟨"$callResult362","$callArgument361",⟨"lexer.lsr",153,89,[]⟩⟩

def lookaheadStatement (which : AtSite) : Stmt :=
  .call [(lookaheadSite which).destination] "at"
    [.buffer "b",.value (.local (lookaheadSite which).argument)] (lookaheadSite which).site

/-- Select exactly this one-buffer, one-index call form from any statement. -/
def lookaheadSites : Stmt → List LookaheadSite
  | .seq left right => lookaheadSites left ++ lookaheadSites right
  | .ite prep _ yes no => lookaheadSites prep ++ lookaheadSites yes ++ lookaheadSites no
  | .while prep _ _ body => lookaheadSites prep ++ lookaheadSites body
  | .call [dst] "at" [.buffer "b",.value (.local arg)] site => [⟨dst,arg,site⟩]
  | _ => []

 theorem lookahead_sites_frozen : lookaheadSites LaserFragment.fn_934.body =
    [lookaheadSite .comment,lookaheadSite .colorWord,lookaheadSite .colorDash] := rfl

 theorem lookahead_destination_declared (which : AtSite) :
    LaserFragment.fn_934.locals.find? (·.name == (lookaheadSite which).destination) =
      some ⟨(lookaheadSite which).destination,.int .w8 .unsigned .machine,
        (lookaheadSite which).destination⟩ := by cases which <;> rfl

 theorem lookahead_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat)
    (which : AtSite) (index : BitVec 64)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (argument : Inputs c [((lookaheadSite which).argument,.bits .w64 index)]) :
    ∃ t, Checked lexerS3 a (lookaheadStatement which) c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state (lookaheadSite which).destination =
        .ok (u8 (if index.toNat < a.n+64 then byteAt a c.state.mem index.toNat else 0)) ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      (∀ name, name ≠ (lookaheadSite which).destination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape (lookahead_destination_declared which)
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller hc
    have := live.callers caller hc
    change 3 < callRank caller.frame.function at this
    omega
  obtain ⟨t,checked,frame,callers,result,mem,init,next,fresh,cells,trace⟩ :=
    at_call_checked a helpers.at c (lookaheadSite which).destination (lookaheadSite which).argument
      (lookaheadSite which).site index binding (by rw [decl]) (live.bounds target (binding_member binding)).1
      (argument ((lookaheadSite which).argument,.bits .w64 index) (by simp)) inv.1 live.fresh currentRank ranks
  have reads : ∀ name, name ≠ (lookaheadSite which).destination →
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
      cases which <;> simp [LaserFragment.fn_934,paramNames,lookaheadSite] at param ⊢ <;>
        rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have stateNotDest : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)],
      nv.1 ≠ (lookaheadSite which).destination := by
    cases which <;> simp [lookaheadSite,LexState.values]
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs.congr frame (fun name value hm => reads name (stateNotDest _ hm))
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [reads "bad_col@1360" (by cases which <;> decide)]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨t,checked,afterLive,?_,callEffect,result,mem,init,reads⟩
  exact ⟨source_of_same_bytes src frame mem init,tokens_of_same_bytes tokens frame mem init,
    pool_of_same_bytes pool frame mem init,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix mem init,credit,room,tail⟩

#print axioms lookahead_sites_frozen
#print axioms lookahead_preserves_scan
end Validator.Showcase.FragmentV1.Lexer.Scan
