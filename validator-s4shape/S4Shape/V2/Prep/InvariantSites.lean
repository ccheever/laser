import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.ResourceRows

-- @ref LLP 0002.003#118-s4-the-route — recover helper admissions and write containment from S3's existing scan invariant at the source site.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry origin c : Config} {initial current : LexState}
  {start finish cursor available : Nat}

 theorem scan_range_site_facts (helper : SizeHelper) (notNumber : helper ≠ .number)
    (policy : SourceCallPolicy LaserFragment.fn_934 scanMutable scanCallNames entry c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (pending : c.todo = .stmt (.call [dst] helper.row.frozen.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] site) :: rest)
    (read0 : c.frame.read c.state arg0 = .ok (u64 cursor))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) :
    SizeSiteFacts helper LaserFragment.fn_934 scanMutable a entry c := by
  have lower : cursor ≤ finish := inv.2.2.2.2.2.1
  have upper : finish ≤ a.n := inv.2.2.2.2.2.2.1
  apply sizeSiteFacts_of_arguments helper policy
  refine ⟨arg0,arg1,dst,site,rest,cursor,finish,pending,read0,read1,?_⟩
  cases helper <;> try exact ⟨lower,upper⟩
  exact False.elim (notNumber rfl)

 theorem scan_template_write_inclusion
    (entryReady : ScanReady a entry initial start finish available)
    (entryInputs : Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (inv : ScanInvariant a c initial current start finish cursor available) :
    ∀ addr, TokenRange a current.ntok (finish-cursor) addr → scanWritesFor a entry addr := by
  rw [V2.ScanMemory.scan_writes_eq entryReady entryInputs]
  obtain ⟨src,tokens,pool,bounded,startBound,cursorBound,finishBound,nref,line,base,seen,depthCharge,count,rest⟩ := inv
  intro addr wrote
  exact scan_tail_subrange a initial.ntok start cursor finish current.ntok startBound cursorBound
    (by split at count <;> omega) (by split at count <;> omega) addr wrote

 theorem scan_template_site_facts
    (policy : SourceCallPolicy LaserFragment.fn_934 scanMutable scanCallNames entry c)
    (entryReady : ScanReady a entry initial start finish available)
    (entryInputs : Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (pending : c.todo = .stmt (.call [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site) :: rest)
    (read0 : c.frame.read c.state arg0 = .ok (u64 cursor))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish))
    (read2 : c.frame.read c.state arg2 = .ok (u64 current.ntok)) :
    TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry) := by
  obtain ⟨declared0,declared1⟩ := pair_destination_decl_of_policy (policy _ _ _ _ _ pending).1
    (show lexerS3.function "template_end" = .ok LaserFragment.fn_947 from rfl)
    (show LaserFragment.fn_947.results = [.bool,.int .w64 .unsigned .size] from rfl)
  have different : dst0 ≠ dst1 := by
    intro equal
    subst dst1
    have types := congrArg (fun d => d.map Local.ty) (declared0.symm.trans declared1)
    cases types
  have upper : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have included := scan_template_write_inclusion entryReady entryInputs inv
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,credit,room,tail⟩ := inv
  refine ⟨arg0,arg1,arg2,dst0,dst1,cursor,finish,current.ntok,current.ntok,finish-cursor,
    siteSyntax_of_policy policy pending,declared0,declared1,different,read0,read1,read2,inside,upper,by omega,tail,
    Nat.le_refl _,prefix_,?_⟩
  exact included

end S4Shape.Callee
