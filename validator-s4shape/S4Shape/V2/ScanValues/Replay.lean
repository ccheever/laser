import S4Shape.V2.ScanValues.ReturnSites
import S4Shape.V2.ScanValues.LockstepEndpoints
import S4Shape.V2.Scan.Initialization
import S4Shape.V2.Scan.Rows

-- @ref LLP 0002.003#118-s4-the-route — strengthen the literal route replay with exact scalar and return-site endpoints.
namespace S4Shape.V2.ScanValues.Replay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Sync Header BodyPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Finishing a route retains the actual return site and all six mutable
scalar reads. Back edges retain the family's existing synchronized header. -/
def Finished (f v : Config) : Prop :=
  (∃ site, AtReturnSite LaserFragment.fn_934.body f site ∧ AtReturnSite shapeScan.body v site) ∧
  ∀ name ∈ scanMutable, f.frame.read f.state name = v.frame.read v.state name

def BodyResult (o : ScanProgress.Origin) (b : BodyPoint o) : Prop :=
  (∃ f v, Path lexerS3 o.af b.frozen f ∧ Path shapeProgram o.av b.variant v ∧ Finished f v) ∨
  ∃ h : Header o, Path lexerS3 o.af b.frozen h.frozen ∧
    Path shapeProgram o.av b.variant h.variant ∧ b.cursor < h.cursor

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o),
    select (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → BodyResult o b

structure BodyRows : Prop where
  whitespace : Route ScanProgress.White
  comment : Route ScanProgress.Comment
  identifier : EmitRefines → IdentRefines → Route ScanProgress.Identifier
  decimal : EmitRefines → Route ScanProgress.Decimal
  quoted : EmitRefines → Route ScanProgress.Quoted

theorem body_values (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (b : BodyPoint o) : BodyResult o b := by
  let byte := byteAt o.af b.frozen.state.mem b.cursor
  let next := byteAt o.af b.frozen.state.mem (b.cursor+1)
  by_cases white : spaceByte byte = true
  · exact rows.whitespace o b white
  · have nonwhite : spaceByte byte = false := Bool.eq_false_iff.mpr white
    by_cases comment : byte = 47 ∧ next = 47
    · exact rows.comment o b ⟨nonwhite,comment⟩
    · by_cases digit : digitByte byte = true
      · exact rows.decimal emit o b ⟨nonwhite,comment,digit⟩
      · by_cases quoted : ScanSplit.QuotedColor byte
        · exact rows.quoted emit o b ⟨nonwhite,comment,quoted⟩
        · exact rows.identifier emit ident o b ⟨nonwhite,comment,Bool.eq_false_iff.mpr digit,
            fun h => quoted (Or.inl h),fun h => quoted (Or.inr (Or.inl h)),
            fun h => quoted (Or.inr (Or.inr h))⟩

theorem mutable_is_formal (name : Name) (member : name ∈ scanMutable) :
    name ∈ LaserFragment.fn_934.params.flatMap paramNames := by
  simp only [scanMutable,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> decide

/-- The natural return is closed by direct literal evaluation. The synchronized
header already supplies every mutable scalar; no body hypothesis is used. -/
theorem finished_success (sync : Sync o f v current cursor)
    (todoF : f.todo = ScanProgress.frozenTail o)
    (todoV : v.todo = ScanProgress.variantTail o) : Finished f v := by
  refine ⟨⟨.success,⟨o.frozen.todo,?_⟩,⟨o.variant.todo,?_⟩⟩,?_⟩
  · exact todoF
  · exact todoV
  · intro name member
    exact sync.formals name (mutable_is_formal name member)

theorem header_values (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    (∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished f v) ∨
    ∃ next : Header o, Path lexerS3 o.af h.frozen next.frozen ∧
      Path shapeProgram o.av h.variant next.variant ∧ h.cursor < next.cursor := by
  obtain ⟨f,v,prefixF,prefixV,sync,todoF,todoV⟩ :=
    ScanProgress.admission_pair ScanProgress.code_rows o h
  by_cases inside : h.cursor < o.finish
  · have fTodo : f.todo = .stmt Scan.body :: ScanSplit.marker o.finish h.cursor (ScanProgress.frozenTail o) := by
      simpa only [inside,ite_true] using todoF
    have vTodo : v.todo = .stmt ScanProgress.body ::
        ScanProgress.marker o.finish h.cursor (ScanProgress.variantTail o) := by
      simpa only [inside,ite_true] using todoV
    let b : BodyPoint o := ⟨f,v,h.current,h.cursor,sync,inside,fTodo,vTodo⟩
    rcases body_values rows emit ident o b with finished | advanced
    · obtain ⟨t,u,pathF,pathV,result⟩ := finished
      exact Or.inl ⟨t,u,prefixF.trans pathF,prefixV.trans pathV,result⟩
    · obtain ⟨next,pathF,pathV,larger⟩ := advanced
      exact Or.inr ⟨next,prefixF.trans pathF,prefixV.trans pathV,larger⟩
  · exact Or.inl ⟨f,v,prefixF,prefixV,finished_success sync
      (by simpa only [inside,ite_false] using todoF)
      (by simpa only [inside,ite_false] using todoV)⟩

theorem loop_values (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished f v := by
  suffices ∀ rank (h : Header o), o.finish-h.cursor = rank →
      ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished f v by
    exact this _ h rfl
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq
    rcases header_values rows emit ident o h with finished | advanced
    · exact finished
    · obtain ⟨next,pathF,pathV,larger⟩ := advanced
      have nextBound := next.sync.cursor_bound
      have smaller : o.finish-next.cursor < rank := by omega
      obtain ⟨f,v,tailF,tailV,result⟩ := ih (o.finish-next.cursor) smaller next rfl
      exact ⟨f,v,pathF.trans tailF,pathV.trans tailV,result⟩

def ExactReplay : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∃ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      runs.frozenExit.frame = c.frame ∧ runs.variantExit.frame = d.frame ∧
      Finished runs.frozenExit runs.variantExit)

theorem exact_replay_of_routes (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines) :
    ExactReplay := by
  intro af av c d pre entries same contract pools
  obtain ⟨s,start,finish,available,_,ready,inputs⟩ := pre
  let o : ScanProgress.Origin := ⟨af,av,c,d,s,start,finish,available,ready,inputs,entries,same,contract,pools⟩
  obtain ⟨h,initialF,initialV⟩ := ScanProgress.initialization_pair ScanProgress.code_rows o
  obtain ⟨f,v,pathF,pathV,result⟩ := loop_values rows emit ident o h
  have fullF := initialF.trans pathF
  have fullV := initialV.trans pathV
  obtain ⟨site,⟨tailF,pendingF⟩,⟨tailV,pendingV⟩⟩ := result.1
  rw [frozen_return_site] at pendingF
  rw [literal_return_site] at pendingV
  let runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d :=
    ⟨[u32 site.code],[u32 site.code],f,v,fullF.count,fullV.count,
      .returned fullF.steps pendingF fullF.callers rfl,
      .returned fullV.steps pendingV fullV.callers rfl,
      fullF.safe,fullV.safe,fullF.immutable,fullV.immutable⟩
  exact ⟨runs,fullF.frame,fullV.frame,result⟩

/-- Scope uniqueness is a same-program obligation, independent of lexical
routing or value simulation. The empty-caller case is proved in LockstepEndpoints.
The frame premises are supplied by ScanValueEffects, not assumed at entry. -/
def ScopedEndpoints : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun _ _ c d _ =>
    Lockstep.ReturnUnique lexerS3 LaserFragment.fn_934.body c ∧
      Lockstep.ReturnUnique shapeProgram shapeScan.body d)

theorem scalar_rows_of_replay (replay : ExactReplay) (scope : ScopedEndpoints)
    (effects : ScanValueEffects) : ScanReturnValues ∧ ScanMutableValues := by
  have identified : AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
      ∀ actual : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
        ∃ chosen : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
          Finished chosen.frozenExit chosen.variantExit ∧
          actual.frozenExit = chosen.frozenExit ∧ actual.variantExit = chosen.variantExit) := by
    intro af av c d pre entries same contract pools actual
    obtain ⟨chosen,frameF,frameV,result⟩ := replay af av c d pre entries same contract pools
    obtain ⟨uniqueF,uniqueV⟩ := scope af av c d pre entries same contract pools
    obtain ⟨effectF,effectV⟩ := effects af av c d pre entries same contract pools actual
    exact ⟨chosen,result,
      uniqueF _ _ _ _ _ _ actual.frozenRun chosen.frozenRun effectF.1 frameF,
      uniqueV _ _ _ _ _ _ actual.variantRun chosen.variantRun effectV.1 frameV⟩
  constructor
  · apply scan_return_values_of_sites
    intro af av c d pre entries same contract pools actual
    obtain ⟨chosen,result,frameF,frameV⟩ := identified af av c d pre entries same contract pools actual
    simpa only [frameF,frameV] using result.1
  · intro af av c d pre entries same contract pools actual
    obtain ⟨chosen,result,frameF,frameV⟩ := identified af av c d pre entries same contract pools actual
    simpa only [frameF,frameV] using result.2

/-- A concrete assembly over token-route replay and same-scope endpoint rows.
All literal metadata, entry prefixes, header admissions and final scalar/value
assembly are already proved. No optimizer correctness checker is involved. -/
theorem scan_values_of_literal_routes (rows : BodyRows) (scope : ScopedEndpoints)
    (effects : ScanValueEffects) (emit : EmitRefines) (ident : IdentRefines) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre := by
  obtain ⟨returned,mutable⟩ := scalar_rows_of_replay (exact_replay_of_routes rows emit ident) scope effects
  exact scan_values_of_rows returned mutable effects

/-- Forget scalar/site agreement while retaining the same actual safe paths.
This lets the independent progress lane reuse completed value-route proofs. -/
theorem Finished.returned (finished : Finished f v) :
    ScanProgress.Returned f ∧ ScanProgress.Returned v := by
  obtain ⟨site,⟨restF,pendingF⟩,⟨restV,pendingV⟩⟩ := finished.1
  rw [frozen_return_site] at pendingF
  rw [literal_return_site] at pendingV
  exact ⟨⟨[.lit (u32 site.code)],restF,[u32 site.code],pendingF,rfl⟩,
    ⟨[.lit (u32 site.code)],restV,[u32 site.code],pendingV,rfl⟩⟩

theorem BodyResult.progress (result : BodyResult o b) : ScanProgress.BodyResult o b := by
  rcases result with finished | advanced
  · obtain ⟨f,v,pathF,pathV,values⟩ := finished
    exact Or.inl ⟨f,v,pathF,pathV,values.returned.1,values.returned.2⟩
  · exact Or.inr advanced

theorem Route.progress (route : Route select) : ScanProgress.Route select :=
  fun o b selected => (route o b selected).progress

def BodyRows.progress (rows : BodyRows) : ScanProgress.BodyRows where
  whitespace := rows.whitespace.progress
  comment := rows.comment.progress
  identifier := fun emit ident => (rows.identifier emit ident).progress
  decimal := fun emit => (rows.decimal emit).progress
  quoted := fun emit => (rows.quoted emit).progress

#print axioms finished_success
#print axioms exact_replay_of_routes
#print axioms scalar_rows_of_replay
#print axioms scan_values_of_literal_routes
end S4Shape.V2.ScanValues.Replay
