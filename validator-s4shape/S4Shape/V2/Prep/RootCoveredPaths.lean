import S4Shape.V2.Prep.RootEofDedentClosed

-- @ref LLP 0002.003#118-s4-the-route — compose source-resource coverage over the same finite paths as S3, preserving the original root continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

structure RootCallAdmissions (a : EntryInput) (entry c : Config) : Prop where
  trimmed : ∀ dst args site rest, c.todo = .stmt (.call dst "trimmed_end" args site) :: rest →
    SizeSiteFacts .trim LaserFragment.fn_935 [] a entry c
  declaration : ∀ dst args site rest, c.todo = .stmt (.call dst "declaration" args site) :: rest →
    SizeSiteFacts .declaration LaserFragment.fn_935 [] a entry c
  scan : ∀ dst args site rest, c.todo = .stmt (.call dst "scan_line" args site) :: rest → ScanSiteFacts a entry c
  emit : ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest →
    EmitSiteFacts .root a entry c (rootWrites a)

def RootPathCovered (a : EntryInput) (entry initial : Config) (total : Nat) : Prop :=
  ∀ c k, Steps lexerS3 k (outerSuffix entry.todo initial) c → k < total →
    c.frame = entry.frame → c.callers = entry.callers → RootCallAdmissions a entry c

structure RootCoveredPath (a : EntryInput) (entry c t : Config) : Prop where
  path : Path a c t
  coverage : ∃ n, Steps lexerS3 n c t ∧ RootPathCovered a entry c n

def RootSourceAt (entry c : Config) : Prop :=
  ∃ n, Steps lexerS3 n entry c ∧ c.frame = entry.frame

theorem RootCoveredPath.trans (first : RootCoveredPath a entry c m) (second : RootCoveredPath a entry m t) :
    RootCoveredPath a entry c t := by
  obtain ⟨n,firstPath,firstCover⟩ := first.coverage
  obtain ⟨k,secondPath,secondCover⟩ := second.coverage
  refine ⟨first.path.trans second.path,n+k,firstPath.trans secondPath,?_⟩
  intro current count reached before frame callers
  by_cases early : count < n
  · exact firstCover current count reached early frame callers
  · exact secondCover current (count-n)
      (cancel_prefix (steps_outerSuffix firstPath) reached (by omega)) (by omega) frame callers

theorem RootSourceAt.after (source : RootSourceAt entry c) (path : RootCoveredPath a entry c t) : RootSourceAt entry t := by
  obtain ⟨n,prefix_,frame⟩ := source
  obtain ⟨k,steps,_⟩ := path.coverage
  exact ⟨n+k,prefix_.trans steps,path.path.effect.1.trans frame⟩

theorem RootSourceAt.extended (pre : RootPre a entry) (source : RootSourceAt entry c)
    (prefix_ : Steps lexerS3 k (outerSuffix entry.todo c) t) :
    ∃ n, Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} t := by
  obtain ⟨n,path,frame⟩ := source
  have whole := (steps_outerSuffix (suffix := entry.todo) path).trans prefix_
  rw [root_source_initial_eq pre] at whole
  exact ⟨n+k,whole⟩

theorem root_covered_of_no_allocation (path : Path a c t) (epoch : t.state.nextCell = c.state.nextCell) :
    RootCoveredPath a entry c t := by
  refine ⟨path,path.count,path.steps,?_⟩
  intro current k reached before same callers
  have extended := steps_outerSuffix (suffix := entry.todo) path.steps
  have unchanged : (outerSuffix entry.todo t).state.nextCell = (outerSuffix entry.todo c).state.nextCell := epoch
  constructor
  · intro dst args site rest pending
    exact False.elim (no_call_inside_no_allocation extended unchanged reached before pending
      (show lexerS3.function "trimmed_end" = .ok LaserFragment.fn_950 from rfl) (by decide))
  · intro dst args site rest pending
    exact False.elim (no_call_inside_no_allocation extended unchanged reached before pending
      (show lexerS3.function "declaration" = .ok LaserFragment.fn_948 from rfl) (by decide))
  · intro dst args site rest pending
    exact False.elim (no_call_inside_no_allocation extended unchanged reached before pending
      (show lexerS3.function "scan_line" = .ok LaserFragment.fn_934 from rfl) (by decide))
  · intro dst args site rest pending
    exact False.elim (no_emit_inside_no_allocation extended unchanged reached before pending)

theorem root_covered_call_bound (pre : RootPre a entry) (path : RootCoveredPath a entry entry t)
    (ready : EofReady a t) (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (steps : Steps lexerS3 total entry t) : count < total := by
  apply Nat.lt_of_not_ge
  intro after_
  have initial := root_source_initial_eq pre
  have actual : Steps lexerS3 count (outerSuffix entry.todo entry) c := by rwa [initial]
  have tail := cancel_prefix (steps_outerSuffix (suffix := entry.todo) steps) actual after_
  obtain ⟨s,count',consumed,live,callers,resources,bounded,full,reads,todo⟩ := ready
  have old := root_oldActivation (root_pre_ready pre)
  have initialScope : ScopeInvariant entry.frame entry.todo (HeadTasks rootNoCalls) (outerSuffix entry.todo t) := by
    refine ⟨fun _ => ⟨[.stmt returnSetup],?_,root_return_no_calls⟩,?_⟩
    · simp only [outerSuffix,callers,List.isEmpty_nil,ite_true,todo,List.cons_append,List.nil_append]
    · intro saved member _
      simp only [outerSuffix,callers,outerCallers,List.not_mem_nil] at member
  have bound : entry.state.nextCell ≤ (outerSuffix entry.todo t).state.nextCell := by
    have counter := steps_nextCell_mono steps
    exact counter
  have scope := headSyntax_steps old bound initialScope tail
  have heads := source_scope_head scope same pending
  cases heads

theorem root_resources_of_covered_path (prePath : ∀ a entry, RootPre a entry →
    ∃ t, RootCoveredPath a entry entry t ∧ EofReady a t) : RootSourceResources := by
  have admissions : ∀ a entry c count, RootPre a entry →
      Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
      c.frame = entry.frame → c.callers = entry.callers → CallHead c → RootCallAdmissions a entry c := by
    intro a entry c count pre reached frame callers call
    obtain ⟨t,path,ready⟩ := prePath a entry pre
    obtain ⟨n,steps,covered⟩ := path.coverage
    obtain ⟨dst,name,args,site,rest,pending⟩ := call
    have bound := root_covered_call_bound pre path ready reached frame pending steps
    exact covered c count (by rwa [root_source_initial_eq pre]) bound frame callers
  constructor
  · intro a entry c count pre reached frame callers dst args site rest pending
    exact (admissions a entry c count pre reached frame callers ⟨dst,_,args,site,rest,pending⟩).trimmed _ _ _ _ pending
  · intro a entry c count pre reached frame callers dst args site rest pending
    exact (admissions a entry c count pre reached frame callers ⟨dst,_,args,site,rest,pending⟩).declaration _ _ _ _ pending
  · intro a entry c count pre reached frame callers dst args site rest pending
    exact (admissions a entry c count pre reached frame callers ⟨dst,_,args,site,rest,pending⟩).scan _ _ _ _ pending
  · intro a entry c count pre reached frame callers dst args site rest pending
    exact (admissions a entry c count pre reached frame callers ⟨dst,_,args,site,rest,pending⟩).emit _ _ _ _ pending

#print axioms root_resources_of_covered_path
end S4Shape.Callee
