import Validator.Showcase.LexerCore.TemplateReturn
import Validator.Showcase.LexerCore.TwoResults
import Validator.Showcase.LexerCore.MemoryFacts

/-!
[inferred] At the exact template boundary the existing remaining-byte credit
pays scratch without requiring tail initialization. The committed prefix and
all scan state fields survive both possible helper results.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template scratch is paid from the remaining scan tail.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

structure TemplateSite where
  firstDestination : Name
  lastDestination : Name
  startArgument : Name
  limitArgument : Name
  scratchArgument : Name
  site : Site
  deriving Repr,DecidableEq

def templateSite : TemplateSite :=
  ⟨"$callResult261","$callResult262","$callArgument258","$callArgument259","$callArgument260",⟨"lexer.lsr",141,22,[]⟩⟩

def templateStatement : Stmt := .call [templateSite.firstDestination,templateSite.lastDestination] "template_end"
  [.buffer "b",.value (.local templateSite.startArgument),.value (.local templateSite.limitArgument),
    .value (.local templateSite.scratchArgument),.buffer "toks"] templateSite.site

def templateSites : Stmt → List TemplateSite
  | .seq left right => templateSites left ++ templateSites right
  | .ite prep _ yes no => templateSites prep ++ templateSites yes ++ templateSites no
  | .while prep _ _ body => templateSites prep ++ templateSites body
  | .call [dst0,dst1] "template_end" [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site =>
      [⟨dst0,dst1,arg0,arg1,arg2,site⟩]
  | _ => []

 theorem template_site_frozen : templateSites LaserFragment.fn_934.body = [templateSite] := rfl

 theorem template_preserves_scan (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (inside : cursor < finish)
    (arguments : Inputs c [(templateSite.startArgument,u64 cursor),(templateSite.limitArgument,u64 finish),
      (templateSite.scratchArgument,u64 current.ntok)]) :
    ∃ t tag payload, Checked lexerS3 a templateStatement c .normal [] t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (TokenRange a current.ntok (finish-cursor)) ∧
      t.frame.read t.state templateSite.firstDestination = .ok (.bool tag) ∧
      t.frame.read t.state templateSite.lastDestination = .ok (u64 payload) ∧
      TemplateAnswer cursor finish tag payload ∧
      (∀ name, name ≠ templateSite.firstDestination → name ≠ templateSite.lastDestination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  have declared0 : LaserFragment.fn_934.locals.find? (·.name == templateSite.firstDestination) =
      some ⟨templateSite.firstDestination,.bool,templateSite.firstDestination⟩ := rfl
  have declared1 : LaserFragment.fn_934.locals.find? (·.name == templateSite.lastDestination) =
      some ⟨templateSite.lastDestination,.int .w64 .unsigned .size,templateSite.lastDestination⟩ := rfl
  obtain ⟨target0,binding0,decl0⟩ := binding_of_decl live.shape declared0
  obtain ⟨target1,binding1,decl1⟩ := binding_of_decl live.shape declared1
  have differentCells := binding_cell_ne_of_name_ne live.distinct binding0 binding1 (by decide)
  have currentRank : 1 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 3 < callRank caller.frame.function at rank
    omega
  rcases inv with ⟨src,tokens,pool,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  obtain ⟨t,tag,payload,checked,frame,callers,result0,result1,answer,afterPrefix,next,fresh,bytes,initialized,cells,trace⟩ :=
    template_call_checked a helpers c templateSite.firstDestination templateSite.lastDestination
      templateSite.startArgument templateSite.limitArgument templateSite.scratchArgument templateSite.site
      cursor finish current.ntok current.ntok (finish-cursor) binding0 binding1 (by decide) differentCells
      (by rw [decl0]) (by rw [decl1]) (live.bounds target0 (binding_member binding0)).1
      (live.bounds target1 (binding_member binding1)).1
      (arguments (templateSite.startArgument,u64 cursor) (by simp))
      (arguments (templateSite.limitArgument,u64 finish) (by simp))
      (arguments (templateSite.scratchArgument,u64 current.ntok) (by simp)) src tokens inside finishBound
      (by omega) tail (Nat.le_refl _) tokPrefix (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have reads : ∀ name, name ≠ templateSite.firstDestination → name ≠ templateSite.lastDestination →
      t.frame.read t.state name = c.frame.read c.state name := by
    intro name ne0 ne1
    exact read_preserved_except_two live.distinct (fun b hb => (live.bounds b hb).1)
      binding0 binding1 frame cells ne0 ne1
  have afterLive := live.after frame callers (show c.state.nextCell ≤ t.state.nextCell from by omega) fresh
  have callEffect : Effect LaserFragment.fn_934 c t (TokenRange a current.ntok (finish-cursor)) := by
    refine ⟨frame,callers,by omega,fresh,bytes,initialized,?_,?_,trace⟩
    · intro cell old outside
      exact cells cell old ((outside target0 (binding_member binding0)).symm)
        ((outside target1 (binding_member binding1)).symm)
    · intro name param _
      apply reads name
      all_goals
        simp [LaserFragment.fn_934,paramNames] at param
        rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have stateNot0 : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)], nv.1 ≠ templateSite.firstDestination := by
    simp [templateSite,LexState.values]
  have stateNot1 : ∀ nv ∈ current.values "s@1319" ++ [("i@1393",u64 cursor)], nv.1 ≠ templateSite.lastDestination := by
    simp [templateSite,LexState.values]
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs.congr frame (fun name value hm => reads name (stateNot0 _ hm) (stateNot1 _ hm))
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [reads "bad_col@1360" (by decide) (by decide)]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  refine ⟨t,tag,payload,checked,afterLive,?_,callEffect,result0,result1,answer,reads⟩
  exact ⟨source_of_immutable src frame initialized checked.immutable,
    tokens_of_immutable tokens frame initialized checked.immutable,
    pool_of_immutable pool frame initialized checked.immutable,bounded,startBound,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    afterPrefix,credit,room,tail⟩

#print axioms template_site_frozen
#print axioms template_preserves_scan
end Validator.Showcase.FragmentV1.Lexer.Scan
