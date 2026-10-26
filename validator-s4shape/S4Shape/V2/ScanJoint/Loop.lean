import S4Shape.V2.ScanJoint.Routes
import S4Shape.V2.ScanJoint.Initialization
import S4Shape.V2.ScanJoint.Admission

-- @ref LLP 0002.003#118-s4-the-route — one decreasing-cursor induction carries the same value, memory, cell and store witnesses.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Sync Header BodyPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem body_result (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (b : BodyPoint o) : BodyResult o b := by
  let byte := byteAt o.af b.frozen.state.mem b.cursor
  let next := byteAt o.af b.frozen.state.mem (b.cursor+1)
  by_cases white : spaceByte byte = true
  · exact whitespace o b white
  · have nonwhite : spaceByte byte = false := Bool.eq_false_iff.mpr white
    by_cases comment_ : byte = 47 ∧ next = 47
    · exact comment o b ⟨nonwhite,comment_⟩
    · by_cases digit : digitByte byte = true
      · exact rows.decimal emit o b ⟨nonwhite,comment_,digit⟩
      · by_cases quoted : ScanSplit.QuotedColor byte
        · exact rows.quoted emit o b ⟨nonwhite,comment_,quoted⟩
        · exact rows.identifier emit ident o b ⟨nonwhite,comment_,Bool.eq_false_iff.mpr digit,
            fun h => quoted (Or.inl h),fun h => quoted (Or.inr (Or.inl h)),
            fun h => quoted (Or.inr (Or.inr h))⟩

theorem header_result (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    (∃ f v, PairedPath o h.frozen h.variant f v ∧ Finished o f v) ∨
    ∃ next : Header o, PairedPath o h.frozen h.variant next.frozen next.variant ∧ h.cursor < next.cursor := by
  obtain ⟨f,v,prefix_,sync,todoF,todoV⟩ := admission_pair o h
  by_cases inside : h.cursor < o.finish
  · let b : BodyPoint o := ⟨f,v,h.current,h.cursor,sync,inside,
      by simpa only [inside,ite_true] using todoF,
      by simpa only [inside,ite_true] using todoV⟩
    rcases body_result rows emit ident o b with ⟨t,u,path,finish⟩ | ⟨next,path,larger⟩
    · exact Or.inl ⟨t,u,prefix_.trans path,finish⟩
    · exact Or.inr ⟨next,prefix_.trans path,larger⟩
  · exact Or.inl ⟨f,v,prefix_,natural_finish sync
      (by simpa only [inside,ite_false] using todoF)
      (by simpa only [inside,ite_false] using todoV)⟩

theorem loop_result (rows : Rows) (emit : EmitRefines) (ident : IdentRefines)
    (o : ScanProgress.Origin) (h : Header o) :
    ∃ f v, PairedPath o h.frozen h.variant f v ∧ Finished o f v := by
  suffices ∀ rank (h : Header o), o.finish-h.cursor = rank →
      ∃ f v, PairedPath o h.frozen h.variant f v ∧ Finished o f v by
    exact this _ h rfl
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq
    rcases header_result rows emit ident o h with finish | ⟨next,path,larger⟩
    · exact finish
    · have bounded := next.sync.cursor_bound
      obtain ⟨f,v,tail_,finish⟩ := ih (o.finish-next.cursor) (by omega) next rfl
      exact ⟨f,v,path.trans tail_,finish⟩

structure Result (af : EntryInput) (c d : Config)
    (runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d) : Prop where
  values : ScanValues.Replay.Finished runs.frozenExit runs.variantExit
  memory : PublicEqual (Public af) runs.frozenExit runs.variantExit
  bytes : ByteEffect (scanWritesFor af c) d.state runs.variantExit.state
  cells : ScanMemory.CellEffect shapeScan d runs.variantExit scanMutable
  stores : ∃ ws, ScanMemory.Trace c.state runs.frozenExit.state ws ∧
    ScanMemory.Trace d.state runs.variantExit.state ws

def ExactReplay : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∃ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d, Result af c d runs)

theorem replay_of_routes (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) : ExactReplay := by
  intro af av c d pre entries same contract pools
  obtain ⟨initial,start,finish,available,_,ready,inputs⟩ := pre
  let o : ScanProgress.Origin := ⟨af,av,c,d,initial,start,finish,available,ready,inputs,entries,same,contract,pools⟩
  obtain ⟨h,prefix_⟩ := initialization_pair o
  obtain ⟨f,v,tail_,finish⟩ := loop_result rows emit ident o h
  have path := prefix_.trans tail_
  obtain ⟨site,⟨restF,pendingF⟩,⟨restV,pendingV⟩⟩ := finish.values.1
  rw [ScanValues.frozen_return_site] at pendingF
  rw [ScanValues.literal_return_site] at pendingV
  let runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d :=
    ⟨[u32 site.code],[u32 site.code],f,v,path.frozen.count,path.variant.count,
      .returned path.frozen.steps pendingF path.frozen.callers rfl,
      .returned path.variant.steps pendingV path.variant.callers rfl,
      path.frozen.safe,path.variant.safe,path.frozen.immutable,path.variant.immutable⟩
  exact ⟨runs,finish.values,finish.memory.2.2.1,finish.memory.2.2.2.1,finish.cells,path.stores⟩

#print axioms loop_result
#print axioms replay_of_routes
end S4Shape.V2.ScanJoint
