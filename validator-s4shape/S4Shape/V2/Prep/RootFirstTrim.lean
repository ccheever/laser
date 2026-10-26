import S4Shape.V2.Prep.RootTrimCheckpoint
import S4Shape.V2.Prep.OuterSteps
import Validator.Showcase.LexerCore.RootInit.Step

-- @ref LLP 0002.003#118-s4-the-route — the first nonempty-input root trim checkpoint and its original admission follow from RootPre alone, including real initialization and physical-line search.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootPhysical
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 theorem root_first_trim_checkpoint (pre : RootPre a entry) (nonempty : 0 < a.n) :
    ∃ p n, Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} p ∧ Source a p ∧ LiveFrame LaserFragment.fn_935 p ∧
      SizeSiteFacts .trim LaserFragment.fn_935 [] a entry p := by
  obtain ⟨head,initialized,inv,base,count0,previous⟩ := root_initialization a entry pre
  have inside : head.s.base < a.n := by omega
  obtain ⟨p,admitted,pRoot,pConst,pTodo⟩ := header_admission a head inv
  have admittedPath := path_of_read inv.2.2.1 admitted
  have pLive := Split.live_after inv.2.2.1 admittedPath.effect
  let q := {p with todo := .stmt (left body) :: .stmt lineTail :: marker head.s.base a.n}
  have pTodo' : p.todo = .stmt (.seq (left body) lineTail) :: marker head.s.base a.n := by
    have shape : body = .seq (left body) lineTail := rfl
    rw [←shape]
    simpa only [inside,ite_true] using pTodo
  have first : step lexerS3 p = .next q := source_seq_step pTodo'
  have current : Current a q head.s head.count := by
    rcases pRoot with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
    refine ⟨buf,Split.live_todo pLive _,admittedPath.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
    intro nv member
    rcases List.mem_append.mp member with state | member
    · exact reads nv (List.mem_append_left _ state)
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact reads _ (by simp)
      · exact pConst _ (by simp)
      · exact pConst _ (by simp)
  have ready : RootPhysical.Ready a head.s head.count [] q := by
    refine ⟨current,?_⟩
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact pConst _ (by simp)
  have rawPrefix := initialized.steps.trans (admittedPath.steps.trans (Steps.single first))
  have qFrame : q.frame = entry.frame := admittedPath.effect.1.trans initialized.effect.1
  have entryTodo : entry.todo = [.stmt LaserFragment.fn_935.body] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have entryCallers : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have initial : outerSuffix entry.todo entry = {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
    simp only [outerSuffix,entryCallers,outerCallers,List.isEmpty_nil,ite_true,entryTodo,List.cons_append,List.nil_append]
  let point := outerSuffix entry.todo q
  have pointEq : point = {q with todo := q.todo ++ entry.todo} := by
    simp only [point,outerSuffix,current.2.2.1,outerCallers,List.isEmpty_nil,ite_true]
  have path : Steps lexerS3 (initialized.count+(admittedPath.count+1))
      {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} point := by
    rw [←initial]
    exact steps_outerSuffix rawPrefix
  have frame : point.frame = entry.frame := by rw [pointEq]; exact qFrame
  have pointReady : RootPhysical.Ready a head.s head.count [] point := by
    rw [pointEq]
    exact ready_stable q _ ready
  have pointTodo : point.todo = .stmt (left body) :: ((.stmt lineTail :: marker head.s.base a.n) ++ entry.todo) := by
    simp only [pointEq,q,List.cons_append]
  obtain ⟨checkpoint,n,rest,_,source,live,facts⟩ := root_trim_checkpoint pre path frame pointReady inv.1.2.2.2.1 inside pointTodo
  exact ⟨checkpoint,_,path.trans rest,source,live,facts⟩

 theorem root_trim_original_prepared
    (source : Source a c) (live : LiveFrame LaserFragment.fn_935 c)
    (facts : SizeSiteFacts .trim LaserFragment.fn_935 [] a entry c) :
    ∃ dst args site rest entered, c.todo = .stmt (.call [dst] "trimmed_end" args site) :: rest ∧
      prepareCall lexerS3 {c with todo := rest} [dst] "trimmed_end" args = .ok entered ∧ TrimmedPre a entered := by
  obtain ⟨arg0,arg1,dst,site,rest,tail,begin,finish,pending,restEq,nonempty,declared,read0,read1,admission,privateDst⟩ := facts.arguments
  obtain ⟨binding,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  have small : callRank TrimHelper.trim.fn.name < callRank LaserFragment.fn_935.name := by decide
  have rank : callRank TrimHelper.trim.fn.name < callRank c.frame.function := by rw [live.function]; exact small
  have ranks : ∀ saved ∈ c.callers, callRank TrimHelper.trim.fn.name < callRank saved.frame.function := by
    intro saved member
    exact Nat.lt_trans small (live.callers saved member)
  let parent := {c with todo := rest}
  let entered := trimmedCallee .trim a parent dst begin finish
  have prepared := trimmed_call_prepared .trim a parent dst arg0 arg1 begin finish destination (congrArg Local.ty decl)
    read0 read1 source (fun b member => (live.bounds b member).1) rank ranks
  have ready : FrameReady LaserFragment.fn_950 entered := trimmed_ready .trim a parent dst begin finish live.fresh rank ranks
  have pre : TrimmedPre a entered :=
    ⟨begin,finish,⟨rfl,ready⟩,trimmed_source (h := .trim) (c := parent) source,admission.1,admission.2,
      trimmed_inputs .trim a parent dst begin finish⟩
  exact ⟨dst,[.buffer "b",.value (.local arg0),.value (.local arg1)],site,rest,entered,pending,prepared,pre⟩

 theorem root_first_trim_original_prepared (pre : RootPre a entry) (nonempty : 0 < a.n) :
    ∃ point entered n dst args site rest,
      Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} point ∧
      point.todo = .stmt (.call [dst] "trimmed_end" args site) :: rest ∧
      prepareCall lexerS3 {point with todo := rest} [dst] "trimmed_end" args = .ok entered ∧ TrimmedPre a entered := by
  obtain ⟨point,n,path,source,live,facts⟩ := root_first_trim_checkpoint pre nonempty
  obtain ⟨dst,args,site,rest,entered,pending,prepared,admitted⟩ := root_trim_original_prepared source live facts
  exact ⟨point,entered,n,dst,args,site,rest,path,pending,prepared,admitted⟩

 theorem root_first_trim_callee_reachable (pre : RootPre a entry) (nonempty : 0 < a.n) :
    ∃ entered n, Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} entered ∧
      TrimmedPre a entered := by
  obtain ⟨point,entered,n,dst,args,site,rest,path,pending,prepared,admitted⟩ := root_first_trim_original_prepared pre nonempty
  have next := step_call lexerS3 {point with todo := rest} entered [dst] "trimmed_end" args site prepared
  rw [Split.restore_todo pending] at next
  exact ⟨entered,_,path.trans (Steps.single next),admitted⟩

 theorem root_first_trim_prepared_site
    (interface : SameInterface q) (lookup : q.function "trimmed_end" = .ok LaserFragment.fn_950)
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre) (nonempty : 0 < i.af.n) :
    ∃ c count, Steps lexerS3 count {i.frozen with todo := .stmt LaserFragment.fn_935.body :: i.frozen.todo} c ∧
      ∀ d, Sync (fun a _ => rootWrites a) [] i c d →
        PreparedSiteData i trimmedRow (fun a _ => rootWrites a) [] c d := by
  obtain ⟨c,count,path,source,live,facts⟩ := root_first_trim_checkpoint i.pre nonempty
  refine ⟨c,count,path,?_⟩
  intro d paired
  have pool := (sync_root_resources i paired).2.2.2
  exact size_site_data .trim interface lookup i paired source pool (by decide) (by decide)
    (root_variant_footprint interface i) facts

#print axioms root_first_trim_checkpoint
#print axioms root_first_trim_original_prepared
#print axioms root_first_trim_prepared_site
#print axioms root_first_trim_callee_reachable
end S4Shape.Callee
