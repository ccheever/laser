import S4Shape.V2.Prep.ScanContinuation
import S4Shape.V2.Prep.ScanCoverage
import S4Shape.V2.Prep.FlowAfterTarget

-- @ref LLP 0002.003#118-s4-the-route — recover all relevant call heads in a fragment before its continuation, using S3's existing checked execution with an empty tail.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {c d t : Config} {start finish : Nat} {accept : Config → Prop}

 theorem live_old (live : LiveFrame LaserFragment.fn_934 c) :
    OldActivation lexerS3 c.frame c.state.nextCell := by
  obtain ⟨b,binding,decl⟩ := CoreRules.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == "end@1289") =
      some ⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩ from rfl)
  refine ⟨LaserFragment.fn_934,?_,b,CoreRules.binding_member binding,?_,(live.bounds b (CoreRules.binding_member binding)).1⟩
  · rw [live.function]; rfl
  · simp only [Lower.FragmentV1.Simulation.Frames.owns,decl]
    decide +kernel

 theorem live_exclude (live : LiveFrame LaserFragment.fn_934 c) :
    ∀ saved ∈ c.callers, saved.frame ≠ c.frame := by
  intro saved member same
  have rank := live.callers saved member
  rw [same,live.function] at rank
  omega

 theorem suffix_callers (exclude : ∀ saved ∈ c.callers, saved.frame ≠ frame) :
    (activationSuffix frame suffix c).callers = c.callers := by
  classical
  change c.callers.map (callerSuffix frame suffix) = c.callers
  calc
    c.callers.map (callerSuffix frame suffix) = c.callers.map id := by
      apply List.map_congr_left
      intro saved member
      simp [callerSuffix,exclude saved member]
    _ = c.callers := List.map_id _

 theorem suffix_self (exclude : ∀ saved ∈ c.callers, saved.frame ≠ c.frame) :
    activationSuffix c.frame suffix {c with todo := []} = {c with todo := suffix} := by
  classical
  have callers := suffix_callers (c := {c with todo := []}) (suffix := suffix) exclude
  simp only [activationSuffix,ite_true,List.nil_append] at callers ⊢
  rw [callers]

 theorem safe_suffix (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (nonvoid : frame.results ≠ []) (path : Steps p n c d)
    (safe : AccessSafe p a n c) : AccessSafe p a n (activationSuffix frame suffix c) := by
  induction path with
  | refl => trivial
  | cons first rest ih =>
    simp only [AccessSafe,first] at safe
    rw [AccessSafe,step_suffix old bound nonvoid first]
    exact ⟨safe.1,ih (Nat.le_trans bound (step_nextCell_mono first)) safe.2⟩

 theorem steps_take (path : Steps p n c t) (k : Nat) (bound : k ≤ n) :
    ∃ point, Steps p k c point ∧ Steps p (n-k) point t := by
  induction k generalizing n c with
  | zero => exact ⟨c,.refl _,by simpa using path⟩
  | succ k ih =>
    cases path with
    | refl => omega
    | cons first rest =>
      obtain ⟨point,prefix_,suffix_⟩ := ih rest (by omega)
      exact ⟨point,.cons first prefix_,by simpa using suffix_⟩

 theorem steps_unique (left : Steps p n c d) (right : Steps p n c t) : d = t := by
  have zero : Steps p 0 d t := by simpa using cancel_prefix left right (Nat.le_refl n)
  cases zero
  rfl

 def notRelevant (signature : CallSignature) : Bool :=
  !(["vendor_end","ident_end","number_overflows","template_end","emit"].contains signature.name)
 def noCall : Stmt → Bool
  | .call .. => false
  | _ => true

 def fragmentMarker : Task := .loopNext .skip (.lit (.bool false)) annotation .skip [0]

 theorem fragment_no_relevant (live : LiveFrame LaserFragment.fn_934 c)
    (calls : flowCalls notRelevant stmt = true) (scopeValid : prepStmtScoped 1 stmt = true)
    (path : Steps lexerS3 n {c with todo := [.stmt stmt]} t)
    (earlier : k < n) (prefix_ : Steps lexerS3 k {c with todo := [.stmt stmt]} point)
    (same : point.frame = c.frame) : ¬ Relevant point := by
  classical
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have lifted := steps_suffix (c := {c with todo := [.stmt stmt]}) (suffix := [fragmentMarker,.stmt (.ret [])]) old (Nat.le_refl _) nonvoid prefix_
  have initial : ScopeInvariant c.frame [] (FlowTasks notRelevant)
      (activationSuffix c.frame [fragmentMarker,.stmt (.ret [])] {c with todo := [.stmt stmt]}) := by
    refine ⟨fun _ => ⟨[.stmt stmt,fragmentMarker,.stmt (.ret [])],?_,?_⟩,?_⟩
    · simp [activationSuffix]
    · simp [FlowTasks,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,
        prepStmtScoped,loopReturns,loopDepth,fragmentMarker,calls,scopeValid]
    · intro saved member equal
      change saved ∈ c.callers.map (callerSuffix c.frame [fragmentMarker,.stmt (.ret [])]) at member
      have mapEq : c.callers.map (callerSuffix c.frame [fragmentMarker,.stmt (.ret [])]) = c.callers :=
        suffix_callers (c := c) (suffix := [fragmentMarker,.stmt (.ret [])]) (live_exclude live)
      rw [mapEq] at member
      exact False.elim (live_exclude live saved member equal)
  have final := (ScopeInvariant.steps (c := activationSuffix c.frame [fragmentMarker,.stmt (.ret [])] {c with todo := [.stmt stmt]}) old (Nat.le_refl _) initial
    (fun _ => flowTasks_nonempty) (fun _ _ _ _ _ h => (flowTasks_call_tail h).1)
    (fun _ _ _ h todo transfer next => flowTasks_perform h todo transfer next) lifted).current same
  rintro ⟨dst,name,args,site,rest,pending,member⟩
  have head : (activationSuffix c.frame [fragmentMarker,.stmt (.ret [])] point).todo =
      .stmt (.call dst name args site) :: (rest ++ [fragmentMarker,.stmt (.ret [])]) := by
    simp [activationSuffix,same,pending]
  obtain ⟨active,todo,valid⟩ := final
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task tail =>
    have heads := List.cons.inj (todo.symm.trans head)
    rw [heads.1] at valid
    have accepted := (flowTasks_call_tail valid).2
    have absent : name ∉ ["vendor_end","ident_end","number_overflows","template_end","emit"] := by
      simpa [notRelevant,List.contains_eq_mem] using accepted
    exact absent member

 theorem fragment_call_after (live : LiveFrame LaserFragment.fn_934 c)
    (path : Steps lexerS3 n {c with todo := [.stmt (.call dst name args site)]} t)
    (positive : 0 < k) (prefix_ : Steps lexerS3 k {c with todo := [.stmt (.call dst name args site)]} point)
    (same : point.frame = c.frame) : ¬ Relevant point := by
  classical
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have lifted := steps_suffix (c := {c with todo := [.stmt (.call dst name args site)]}) (suffix := [.stmt (.ret [])]) old (Nat.le_refl _) nonvoid prefix_
  let first := activationSuffix c.frame [.stmt (.ret [])] {c with todo := [.stmt (.call dst name args site)]}
  have initial : ScopeInvariant c.frame [] (TailTasks (fun _ => true) noCall) first := by
    refine ⟨fun _ => ⟨[.stmt (.call dst name args site),.stmt (.ret [])],?_,?_⟩,?_⟩
    · simp [first,activationSuffix]
    · simp [TailTasks,HeadTasks,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,tasksTails,taskTails,stmtTails,noCall]
    · intro saved member equal
      change saved ∈ c.callers.map (callerSuffix c.frame [.stmt (.ret [])]) at member
      have mapEq : c.callers.map (callerSuffix c.frame [.stmt (.ret [])]) = c.callers :=
        suffix_callers (c := c) (suffix := [.stmt (.ret [])]) (live_exclude live)
      rw [mapEq] at member
      exact False.elim (live_exclude live saved member equal)
  rintro ⟨dst',name',args',site',rest',pending,member⟩
  have pending0 : first.todo = .stmt (.call dst name args site) :: [.stmt (.ret [])] := by
    simp [first,activationSuffix]
  have head : (activationSuffix c.frame [.stmt (.ret [])] point).todo =
      .stmt (.call dst' name' args' site') :: (rest' ++ [.stmt (.ret [])]) := by
    simp [activationSuffix,same,pending]
  have exclude : ∀ saved ∈ first.callers, saved.frame ≠ c.frame := by
    intro saved member equal
    change saved ∈ c.callers.map (callerSuffix c.frame [.stmt (.ret [])]) at member
    have mapEq : c.callers.map (callerSuffix c.frame [.stmt (.ret [])]) = c.callers :=
      suffix_callers (c := c) (suffix := [.stmt (.ret [])]) (live_exclude live)
    rw [mapEq] at member
    exact live_exclude live saved member equal
  have denied := afterTarget_heads (c := first) old (Nat.le_refl _) initial rfl exclude pending0 rfl
    positive lifted same head
  cases denied

 theorem fragment_covers_suffix (live : LiveFrame LaserFragment.fn_934 c)
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (path : Steps lexerS3 n {c with todo := [.stmt stmt]} t)
    (heads : ∀ k, k < n → ∀ point, Steps lexerS3 k {c with todo := [.stmt stmt]} point →
      point.frame = c.frame → k = 0 ∨ ¬ Relevant point)
    (initial : accept {c with todo := .stmt stmt :: rest}) :
    Covers accept n {c with todo := .stmt stmt :: rest} := by
  classical
  intro k earlier point prefix_ same callers
  obtain ⟨raw,rawPrefix,rawSuffix⟩ := steps_take path k (by omega)
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have lifted := steps_suffix (c := {c with todo := [.stmt stmt]}) (suffix := rest) old (Nat.le_refl _) nonvoid rawPrefix
  have startEq : activationSuffix c.frame rest {c with todo := [.stmt stmt]} = {c with todo := .stmt stmt :: rest} := by
    simpa only [activationSuffix_cons] using congrArg (fun base => {base with todo := .stmt stmt :: base.todo})
      (suffix_self (suffix := rest) (live_exclude live))
  rw [startEq] at lifted
  have equal : activationSuffix c.frame rest raw = point := steps_unique lifted prefix_
  subst point
  have rawSame : raw.frame = c.frame := same
  rcases heads k earlier raw rawPrefix rawSame with zero | absent
  · subst k
    cases rawPrefix
    simpa only [startEq] using initial
  · apply ordinary
    intro relevant
    apply absent
    obtain ⟨dst,name,args,site,tail,pending,member⟩ := relevant
    have nonempty : raw.todo ≠ [] := by
      intro empty
      obtain ⟨next,nextStep⟩ := next_of_steps_positive (by omega) rawSuffix
      have actual := perform_of_next nextStep
      have result : raw.frame.results.isEmpty = false := by rw [rawSame,live.results]; rfl
      simp [perform,empty,result] at actual
    cases todo : raw.todo with
    | nil => exact False.elim (nonempty todo)
    | cons task tail' =>
      have hd : task = .stmt (.call dst name args site) := by
        have pending' := pending
        simp only [activationSuffix,rawSame,ite_true,todo,List.cons_append] at pending'
        exact (List.cons.inj pending').1
      exact ⟨dst,name,args,site,tail',by rw [todo,hd],member⟩

#print axioms fragment_no_relevant
#print axioms fragment_call_after
#print axioms fragment_covers_suffix
end S4Shape.Callee.ScanCoverage
