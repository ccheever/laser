import S4Shape.V2.ScanMemory.Assembly
import S4Shape.V2.Scan.Initialization
import S4Shape.V2.Scan.Rows
import S4Shape.V2.Scan.Progress

-- @ref LLP 0002.003#118-s4-the-route — consume per-instance token-route replay and retain memory at early returns as well as back edges.
namespace S4Shape.V2.ScanMemory.RouteReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Header BodyPoint Path Returned Sync)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Advancing routes already carry these facts in Sync. Early-return routes
need to retain exactly these three memory facts when constructing their paths.
The frozen effect and the target frame/fresh/external-cell clauses are derived. -/
def Finished (o : ScanProgress.Origin) (f v : Config) : Prop :=
  Returned f ∧ Returned v ∧ PublicEqual (Public o.af) f v ∧
  ByteEffect (scanWritesFor o.af o.frozen) o.variant.state v.state ∧
  ∀ name ∈ shapeScan.params.flatMap paramNames, name ∉ scanMutable →
    v.frame.read v.state name = o.variant.frame.read o.variant.state name

def BodyResult (o : ScanProgress.Origin) (b : BodyPoint o) : Prop :=
  (∃ f v, Path lexerS3 o.af b.frozen f ∧ Path shapeProgram o.av b.variant v ∧ Finished o f v) ∨
  ∃ h : Header o, Path lexerS3 o.af b.frozen h.frozen ∧
    Path shapeProgram o.av b.variant h.variant ∧ b.cursor < h.cursor

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o),
    select (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → BodyResult o b

structure Rows : Prop where
  whitespace : Route ScanProgress.White
  comment : Route ScanProgress.Comment
  identifier : EmitRefines → IdentRefines → Route ScanProgress.Identifier
  decimal : EmitRefines → Route ScanProgress.Decimal
  quoted : EmitRefines → Route ScanProgress.Quoted

theorem body_memory (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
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

theorem natural_finish (sync : Sync o f v current cursor)
    (todoF : f.todo = ScanProgress.frozenTail o)
    (todoV : v.todo = ScanProgress.variantTail o) : Finished o f v := by
  refine ⟨⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todoF,rfl⟩,
    ⟨[.lit (u32 0)],o.variant.todo,[u32 0],todoV,rfl⟩,sync.memory,?_,?_⟩
  · have effect := sync.variantEffect
    rw [←scan_writes_eq o.ready o.inputs] at effect
    obtain ⟨_,_,_,_,outside,initialized,_,_,logged⟩ := effect
    exact ⟨outside,initialized,logged⟩
  · exact sync.variantEffect.2.2.2.2.2.2.2.1

/-- Comment/whitespace exits need only the read-only effects already exposed
by their literal prefix proofs. Local scalar temporaries may have changed. -/
theorem finish_of_read_effects (sync : Sync o f v current cursor)
    (returnedF : Returned t) (returnedV : Returned u)
    (readF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (readV : Effect shapeScan v u (fun _ => False)) : Finished o t u := by
  have complete : Effect shapeScan o.variant u (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    sync.variantEffect.trans ((readV.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp))
  refine ⟨returnedF,returnedV,?_,?_,complete.2.2.2.2.2.2.2.1⟩
  · intro addr visible
    obtain ⟨beforeMem,beforeInit⟩ := sync.memory addr visible
    obtain ⟨frozenMem,frozenInit⟩ := readF.2.2.2.2.1 addr (by simp)
    obtain ⟨variantMem,variantInit⟩ := readV.2.2.2.2.1 addr (by simp)
    exact ⟨frozenMem.trans (beforeMem.trans variantMem.symm),
      frozenInit.trans (beforeInit.trans variantInit.symm)⟩
  · rw [←scan_writes_eq o.ready o.inputs] at complete
    obtain ⟨_,_,_,_,outside,initialized,_,_,logged⟩ := complete
    exact ⟨outside,initialized,logged⟩

theorem header_memory (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    (∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v) ∨
    ∃ next : Header o, Path lexerS3 o.af h.frozen next.frozen ∧
      Path shapeProgram o.av h.variant next.variant ∧ h.cursor < next.cursor := by
  obtain ⟨f,v,pathF,pathV,sync,todoF,todoV⟩ := ScanProgress.admission_pair ScanProgress.code_rows o h
  by_cases inside : h.cursor < o.finish
  · let b : BodyPoint o := ⟨f,v,h.current,h.cursor,sync,inside,
      by simpa only [inside,ite_true] using todoF,
      by simpa only [inside,ite_true] using todoV⟩
    rcases body_memory rows emit ident o b with finished | advanced
    · obtain ⟨t,u,tailF,tailV,facts⟩ := finished
      exact Or.inl ⟨t,u,pathF.trans tailF,pathV.trans tailV,facts⟩
    · obtain ⟨next,tailF,tailV,larger⟩ := advanced
      exact Or.inr ⟨next,pathF.trans tailF,pathV.trans tailV,larger⟩
  · exact Or.inl ⟨f,v,pathF,pathV,natural_finish sync
      (by simpa only [inside,ite_false] using todoF)
      (by simpa only [inside,ite_false] using todoV)⟩

theorem loop_memory (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v := by
  suffices ∀ rank (h : Header o), o.finish-h.cursor = rank →
      ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v by
    exact this _ h rfl
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq
    rcases header_memory rows emit ident o h with finished | advanced
    · exact finished
    · obtain ⟨next,pathF,pathV,larger⟩ := advanced
      have bounded := next.sync.cursor_bound
      obtain ⟨f,v,tailF,tailV,facts⟩ := ih (o.finish-next.cursor) (by omega) next rfl
      exact ⟨f,v,pathF.trans tailF,pathV.trans tailV,facts⟩

theorem memory_of_routes (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := by
  intro af av c d pre entries same contract pools actual
  obtain ⟨initial,start,finish,available,entry,ready,inputs⟩ := pre
  let o : ScanProgress.Origin := ⟨af,av,c,d,initial,start,finish,available,ready,inputs,entries,same,contract,pools⟩
  obtain ⟨h,initialF,initialV⟩ := ScanProgress.initialization_pair ScanProgress.code_rows o
  obtain ⟨f,v,pathF,pathV,facts⟩ := loop_memory rows emit ident o h
  have fullF := initialF.trans pathF
  have fullV := initialV.trans pathV
  obtain ⟨esF,tailF,valuesF,pendingF,evaluatedF⟩ := facts.1
  obtain ⟨esV,tailV,valuesV,pendingV,evaluatedV⟩ := facts.2.1
  have runF : Segment lexerS3 LaserFragment.fn_934.body c .returned valuesF f fullF.count :=
    .returned fullF.steps pendingF fullF.callers evaluatedF
  have runV : Segment shapeProgram shapeScan.body d .returned valuesV v fullV.count :=
    .returned fullV.steps pendingV fullV.callers evaluatedV
  have endpointF := ControlOrder.returned_segment_unique actual.frozenRun runF
  have endpointV := ControlOrder.returned_segment_unique actual.variantRun runV
  obtain ⟨frozen,endpoint⟩ := frozen_return_matches af av c d
    ⟨initial,start,finish,available,entry,ready,inputs⟩ entries same contract pools actual
  have effectF : Effect LaserFragment.fn_934 c actual.frozenExit (scanWritesFor af c) scanMutable :=
    endpoint ▸ frozen.effect
  obtain ⟨fresh,outside⟩ := variant_cells entries actual
  have cells : CellEffect shapeScan d actual.variantExit scanMutable :=
    ⟨variant_frame entries actual,fresh,outside,by simpa only [endpointV] using facts.2.2.2.2⟩
  have bytes : ByteEffect (scanWritesFor af c) d.state actual.variantExit.state := by
    simpa only [endpointV] using facts.2.2.2.1
  have callers : actual.variantExit.callers = d.callers := by cases actual.variantRun <;> assumption
  refine ⟨?_,effectF,cells.with_bytes callers (segment_nextCell actual.variantRun) bytes⟩
  simpa only [endpointF,endpointV] using facts.2.2.1

theorem Route.progress (route : Route select) : ScanProgress.Route select := by
  intro o b selected
  rcases route o b selected with returned | advanced
  · obtain ⟨f,v,pathF,pathV,facts⟩ := returned
    exact Or.inl ⟨f,v,pathF,pathV,facts.1,facts.2.1⟩
  · exact Or.inr advanced

theorem Rows.progress (rows : Rows) : ScanProgress.BodyRows where
  whitespace := rows.whitespace.progress
  comment := rows.comment.progress
  identifier := fun emit ident => (rows.identifier emit ident).progress
  decimal := fun emit => (rows.decimal emit).progress
  quoted := fun emit => (rows.quoted emit).progress

theorem progress_of_routes (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scan_progress_of_rows rows.progress emit ident

#print axioms natural_finish
#print axioms memory_of_routes
#print axioms progress_of_routes
end S4Shape.V2.ScanMemory.RouteReplay
