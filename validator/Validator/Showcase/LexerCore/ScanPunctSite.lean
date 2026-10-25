import Validator.Showcase.LexerCore.PunctCall
import Validator.Showcase.LexerCore.LiveFrame
import Validator.Showcase.LexerCore.Rules.Arithmetic

/-!
[inferred] The exact punctuation boundary and its one/two-byte cursor charge.
A two-byte code's nonzero lookahead discharges the caller's endpoint bound.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict progress before emission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

structure PunctSite where
  destination : Name
  leftArgument : Name
  rightArgument : Name
  site : Site
  deriving Repr,DecidableEq

def punctuationSite : PunctSite :=
  ⟨"$callResult377","$callArgument366","$callArgument376",⟨"lexer.lsr",158,14,[]⟩⟩

def punctuationStatement : Stmt := .call [punctuationSite.destination] "punct"
  [.value (.local punctuationSite.leftArgument),.value (.local punctuationSite.rightArgument)] punctuationSite.site

def punctuationSites : Stmt → List PunctSite
  | .seq left right => punctuationSites left ++ punctuationSites right
  | .ite prep _ yes no => punctuationSites prep ++ punctuationSites yes ++ punctuationSites no
  | .while prep _ _ body => punctuationSites prep ++ punctuationSites body
  | .call [dst] "punct" [.value (.local left),.value (.local right)] site => [⟨dst,left,right,site⟩]
  | _ => []

 theorem punctuation_site_frozen : punctuationSites LaserFragment.fn_934.body = [punctuationSite] := rfl

 theorem punctuation_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat) (left right : BitVec 8)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (arguments : Inputs c [(punctuationSite.leftArgument,.bits .w8 left),
      (punctuationSite.rightArgument,.bits .w8 right)]) :
    let code := punctCode left.toNat right.toNat
    ∃ t, Checked lexerS3 a punctuationStatement c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.frame.read t.state punctuationSite.destination = .ok (u32 code) ∧
      code ≤ 41 ∧ (0 < code → code ≤ 22 → right ≠ 0) ∧
      (∀ name, name ≠ punctuationSite.destination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : LaserFragment.fn_934.locals.find? (·.name == punctuationSite.destination) =
      some ⟨punctuationSite.destination,.int .w32 .unsigned .machine,punctuationSite.destination⟩ := rfl
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape declared
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller hc
    have := live.callers caller hc
    change 3 < callRank caller.frame.function at this
    omega
  obtain ⟨t,checked,frame,callers,result,mem,init,next,fresh,cells,access,bound,twoByte⟩ :=
    punct_call_checked a helpers.punct c punctuationSite.destination punctuationSite.leftArgument
      punctuationSite.rightArgument punctuationSite.site left right binding (by rw [decl])
      (live.bounds target (binding_member binding)).1
      (arguments (punctuationSite.leftArgument,.bits .w8 left) (by simp))
      (arguments (punctuationSite.rightArgument,.bits .w8 right) (by simp))
      (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have reads : ∀ name, name ≠ punctuationSite.destination →
      t.frame.read t.state name = c.frame.read c.state name := by
    intro name different
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      binding frame cells different
  have afterLive := live.after frame callers (show c.state.nextCell ≤ t.state.nextCell from by omega) fresh
  have callEffect : Effect LaserFragment.fn_934 c t (fun _ => False) := by
    refine ⟨frame,callers,by omega,fresh,?_,?_,?_,?_,[],by simpa using access,by simp⟩
    · intro addr _; exact ⟨congrFun mem addr,congrFun init addr⟩
    · intro addr wasInitialized; simpa only [init] using wasInitialized
    · intro cell old outside
      exact cells cell old ((outside target (binding_member binding)).symm)
    · intro name param _
      apply reads name
      simp [LaserFragment.fn_934,paramNames] at param
      rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have stateNotDest : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)],
      nv.1 ≠ punctuationSite.destination := by simp [punctuationSite,LexState.values]
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs.congr frame (fun name value hm => reads name (stateNotDest _ hm))
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [reads "bad_col@1360" (by decide)]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨t,checked,afterLive,?_,callEffect,result,bound,twoByte,reads⟩
  exact ⟨source_of_same_bytes src frame mem init,tokens_of_same_bytes tokens frame mem init,
    pool_of_same_bytes pool frame mem init,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix mem init,credit,room,tail⟩

 theorem punctuation_cursor_progress (a : EntryInput) (m : Mem) (cursor finish : Nat)
    (left right : BitVec 8) (inside : cursor < finish) (finishBound : finish ≤ a.n)
    (maxInput : a.n ≤ 16777214)
    (lookahead : right = if cursor+1 < finish then m (a.source+BitVec.ofNat 64 (cursor+1)) else 0)
    (nonzero : punctCode left.toNat right.toNat ≠ 0)
    (twoByte : 0 < punctCode left.toNat right.toNat → punctCode left.toNat right.toNat ≤ 22 → right ≠ 0) :
    let step := if punctCode left.toNat right.toNat ≤ 22 then 2 else 1
    cursor < cursor+step ∧ cursor+step ≤ finish ∧
      safeResult .add .unsigned (u64 cursor) (u64 step) 0 9007199254740991 = .ok true := by
  dsimp
  by_cases pair : punctCode left.toNat right.toNat ≤ 22
  · have next : cursor+1 < finish := by
      by_cases next : cursor+1 < finish
      · exact next
      · have zero : right = 0 := by simpa only [next,↓reduceIte] using lookahead
        exact False.elim (twoByte (by omega) pair zero)
    simp only [pair,↓reduceIte]
    exact ⟨by omega,by omega,safe_size_add cursor 2 (by omega)⟩
  · simp only [pair,↓reduceIte]
    exact ⟨by omega,by omega,safe_size_add cursor 1 (by omega)⟩

#print axioms punctuation_site_frozen
#print axioms punctuation_preserves_scan
#print axioms punctuation_cursor_progress
end Validator.Showcase.FragmentV1.Lexer.Scan
